# T-0009 — une seule liste de demandes d'API

**État** : fini
**Base** : `8faac05f24e4` · **SDK mesuré** : build `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (game 26.3, 22/11/2026), `surface.json` hash `2569252f537f461ff976bcb1882a82e4`
**Livrable** : la liste dédupliquée, classée par nombre de modules bloqués, avec pour chaque entrée
le **nom exact** du type ou de la méthode voulue, la **signature souhaitée**, et les **modules** qui en dépendent.

---

## 0. Méthode, et ce qui change le résultat

`.bureau/CARTE.md` a été lu **avant** de chercher : il donne les types les plus partagés (`Refusal`,
`What`, `Debug`) et les dossiers où regarder. Il n'oriente pas les demandes d'API elles-mêmes, qui
se lisent dans les `MANQUANT.md` / `RAPPORT.md` et se vérifient contre le SDK épinglé.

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
| familles distinctes examinées (voir le passage ci-dessous) | **68** |
| **demandes encore ouvertes** | **33 familles** (32 entrées, dont **31 bloquantes** ; le n° 24 est hors liste) |
| **demandes retirées** — l'API existe déjà | **24** (25 lignes) |
| demandes **reclassées** — ce n'est pas une demande à Horizon | **11** (13 lignes) |

La même demande revient en moyenne **3 fois** (une par module qui l'écrit). La liste qui sert à
ouvrir une PR amont n'est donc ni 200 lignes ni 48 : c'est **31 entrées bloquantes** (32 avec le
n° 24, hors liste), dont **une seule débloque
≥ 7 modules** (le palier 1 ci-dessous). Le second chiffre compte autant : **11 familles ne sont pas
des demandes à Horizon du tout** — elles demandent au moteur de connaître les colonies, les bâtiments
ou les requêtes de MineColonies, ce qu'un moteur ne peut pas faire sans devenir MineColonies.

### 1.1 Les 48 familles ouvertes de l'agrégat, et ce qu'elles sont devenues

Une famille, une sortie. `src/api_impl/API_MANQUANT.md:41` en compte 48 ouvertes ; le total est
vérifiable à la main, et le §6 le recalcule.

| Surface | familles | restent ouvertes (§2) | retirées (§3) | reclassées (§4) |
| --- | ---: | --- | --- | --- |
| Hooks | 11 | H1, H3, H5, H6, H8 (5, dont H3 hors liste) | H4, H9, H10 (3) | H2, H7, H11 (3) |
| Opérations d'hôte | 14 | O1, O2, O4, O6, O7, O8, O9, O11, O14 (9) | O3, O12 (2) | O5, O10, O13 (3) |
| Types de wire | 5 | W1, W2 (2) | W3, W5 (2) | W4 (1) |
| Écrans et modèles client | 5 | S1, S3, S4, S5 (4) | — | S2 (1) |
| Contenu et données | 5 | C1, C2, C5, C6 (4) | C3 (1) | — |
| Attachements et sauvegarde | 2 | — | — | A1, A2 (2) |
| Pathfinding | 4 | P1, P2, P3 (3) | P4 (1) | — |
| Registres et dispatch | 2 | — | R1 (1) | R2 (1) |
| **total** | **48** | **27** | **10** | **11** |

27 + 10 + 11 = **48** ✓

### 1.2 Ce que l'agrégat n'avait pas, et le total qui somme

| | nombre |
| --- | ---: |
| familles ouvertes de l'agrégat du 23/11 | 48 |
| familles déjà réfutées par cet agrégat, **confirmées** ici (§3, D1-D11) | 11 |
| demandes trouvées **hors** agrégat : `leftOwner` (ouverte, n° 26), `level_heightmap` (ouverte, n° 28), `spawnMob`, arrêt du son, `DimensionKey::OVERWORLD` (retirées), plus les quatre primitives des faits vivants (T-0293, §9 : n° 30 à 33) | 9 |
| **total examiné** | **68** |

| sortie | familles | lignes du document |
| --- | ---: | --- |
| ouvertes | 33 (27 familles + `leftOwner` + `level_heightmap` + 4 de T-0293) → **32 entrées** (W2 et O8 se confondent en n° 3 ; le n° 24 est hors liste, donc **31 bloquantes**) | §2 |
| retirées | 24 (10 de cette passe + 11 déjà réfutées + 3 hors agrégat) | §3, 25 lignes : D18 (partie de O9) et D21 (partie de C2) réfutent une *partie* d'une famille comptée ouverte |
| reclassées | 11 | §4, 13 lignes : R-7 en couvre deux, R-3 est la *partie* non demandable de O8, R-12 la *partie* de H9 qui passe par la route native, et R-13 la *partie* « identité d'un stack » de O11 |
| **total** | **68** | |

33 + 24 + 11 = **68** ✓ · et 48 = 27 + 10 + 11 ✓ (§1.1 ne compte que l'agrégat du 23/11)

Les lignes « partie » sont dites séparément parce qu'elles ne comptent pas comme familles :
O8 (destinataires), O9 (statistiques, disque), C2 (butin, exp) et O11 (identité d'un stack) ont une
part vivante — l'envoi par suivi pour O8, l'horloge murale pour O9, la boîte et la catégorie pour
C2, la nutrition et le palier pour O11 — et une part qui n'est pas une demande à Horizon. H3 est
une famille ouverte mais **hors liste** : non bloquante, elle ne compte pas dans les 31 entrées
bloquantes. H9 est retirée comme famille (D15) ; sa part `block_render_layer` n'est pas une
primitive d'API et passe par la route native (R-12).

---

## 2. Les demandes ouvertes, classées par modules bloqués

`n` = nombre de dossiers modules (voir §0). La liste des modules est donnée en clair : c'est elle
qui fait le compte. Les signatures sont des **propositions** au format du SDK (traits `*Host`,
handles `*Ref`). Les numéros d'entrée sont **stables** depuis la première édition : une entrée
reclassée ou retirée garde son numéro. Le classement suit `n` **à l'échelle des paliers** ; à
l'intérieur d'un palier l'ordre n'est pas garanti : le n° 8 (`n = 5`) précède le n° 10 (`n = 4`).

### Palier 1 — ≥ 7 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 2 | **Liste défilante.** `Widgets` ne connaît que `add_button` et `add_text_field` (`client/widgets.rs:316`, `:322`) : ni lignes, ni sélection, ni pouce, ni focus. Signature : `fn add_list(&mut self, spec: ListSpec) -> WidgetId` avec `ListSpec { bounds: Rect, rows: Vec<ListRow>, selected: Option<usize>, scroll: f32 }`. | absent | `ui:9`, `client_gui:25`, `ui_window_05:9`, `ui_window_11:55`, `ui_window_12:101`, `ui_window_13:9`, `ui_window_14:10`, `ui_window_15:115`, `widgets:127`, `workorders_view:6` | 10 |

### Palier 2 — 3 à 6 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 8 | **Bus d'événements du mod** : identité par événement, priorité, veto, abonnement pendant publication. Signature : `fn post(&mut self, event: ModEvent) -> Outcome`, `fn subscribe(&mut self, id: &str, priority: i32) -> SubscriptionId`, `Outcome { cancelled: bool }`. | absent (aucun `hook:*bus*` dans `surface.json`) | `events:13`, `:34`, `:143`, `building_events_api:114`, `manager:177`, `manager_04:167`, `graves:26` | 5 |
| 9 | **Identifiant d'écran.** `ClientHost::mod_screen_open(mod_id)` ouvre **l'**écran du mod, par identifiant de mod : un écran ne peut pas en ouvrir un autre. Signature : `fn mod_screen_open_with(&mut self, mod_id: &str, screen: &str, data: &[u8]) -> Result<(), ScreenRefusal>`, avec un refus **nommé** (aujourd'hui un `bool` pour sept causes, `host/screens.rs:73`). | partiel | `ui:31`, `ui_window_05:61`, `ui_window_11:124`, `ui_window_17:7`, `network_messages:134` | 5 |
| 10 | **Surface de modèle client — le résidu.** `register_entity_renderers`, `register_entity_layers`, `register_layer_definitions`, `render_living_pre/post` et `item_model_property` **existent** (§3 D15) ; il reste : `LivingRenderState { riding: bool, attack_time: f32 }` (`render:63-69` : `model.riding = citizen.getVehicle() != null`, `model.attackTime = citizen.attackAnim`), `LivingRenderState::appearance` ou `ClientHost::entity_attachment(entity, key)` (`model_registry:53`), une visibilité de couche — `LayerDefinition` n'a pas de `visible`, il faut cuire puis cacher la partie (`client_models:98`, `raider_models:34`) — et `fn humanoid_setup_anim(part: &mut ModelPart, state: &LivingRenderState)` (`raider_models:68`). | partiel | `client_models:98`, `raider_models:34`, `:68`, `render:63-69`, `model_registry:53` | 4 |
| 13 | **Horloge murale.** `Host` ne donne que le temps **du jeu** (`host/levels.rs:425` `game_time`, `:432` `day_time`, `:439` `clock_time`, tous en ticks) ; le seul milliseconde est `ClientInputHost::millis` (`host/client_input.rs:80`), côté client et depuis le démarrage du jeu. Signature : `fn wall_clock_millis(&self) -> i64` (serveur **et** client). **Un cinquième module la refuse** (`game_events:111` : elle casserait la reproductibilité d'un tick rejoué), c'est pourquoi il ne figure pas dans la liste : 4 modules, pas 5. | absent | `wire_tick:120`, `combat_threat:60`, `registries:75`, `commands_general:152` | 4 |
| 7 | **Aspect d'une entité : écrire sa pose, la convertir, sa hauteur de marche.** `entity_pose` **lit** (`host/entities.rs:550`) ; rien n'écrit. Signatures : `fn set_pose(self, host, pose: Pose) -> bool`, `fn convert_to(self, host, kind: &str, keep_equipment: bool) -> Option<EntityRef>`, `fn set_max_up_step(self, host, step: f32) -> bool`. | absent | `cavalry:38`, `:65`, `entity_ai:45`, `navigation:23`, `:70` | 3 |
| 32 | **Un scan d'entités et d'items dans un rayon.** Champs : `sick_nearby`/`patients` (`src/ai_work_12/facts.rs:371`, `:373`), lecteurs `src/ai_work_12/healer.rs:130`, `:133` ; `animals` (`src/ai_work_10/facts.rs:267`) lu `src/ai_work_10/stablemaster.rs:373`, `nearby_horses` (`src/ai_work_10/facts.rs:280`) lu `src/ai_work_10/stablemaster.rs:281`, `ground_items` (`src/ai_work_10/facts.rs:282`) ; `pickup_has_entity`/`pickup_items_present` (`src/ai/facts.rs:433`, `:436`) lus `src/ai/worker.rs:2844`, `:2848`. Java : `WorldUtil.getEntitiesWithinBuilding(world, AbstractEntityCitizen.class, building, pred)` (`EntityAIWorkHealer.java:112-115`), `getEntitiesOfClass(AbstractHorse.class, searchBox, pred)` (`EntityAIWorkStablemaster.java:746-754`), `searchForItemsInArea()` (doc `src/ai_work_10/facts.rs:281`). Signature : `fn entities_within_radius(&self, level: LevelRef, centre: [f64; 3], radius: f64) -> Option<Vec<EntityRef>>` (items au sol inclus comme entités ; leur stack se lit par `ItemEntityRef::stack` existant). **Plus proche** : `LevelRef::entities_in(host, min, max) -> Option<Vec<EntityRef>>` rend une boîte AABB sans rayon ni filtre de classe ou prédicat — l'appelant énumère le cube et filtre distance, classe et occupation ; `all_entities` rend le monde entier. Jetons `surface.json` : `entities` (1), `items` (2), `stack` (4) ; aucun `nearby`. | partiel | `ai_work_12:130`, `:133`, `ai_work_10:373`, `:281`, `ai:2844`, `:2848` | 3 |

### Palier 3 — 1 ou 2 modules

| # | Besoin, nom exact et signature proposée | Verdict | Modules | n |
| --- | --- | --- | --- | ---: |
| 5 | **Événement « on attache une capacité ».** Le porteur existe déjà (`Holder::Chunk`, `Holder::Level`, `horizon-mod-runtime/src/attachments.rs:139-140` ; `AttachmentHolder::Chunk`, `attachment_queries.rs:87`) ; ce qui manque est le **moment** où une capacité est construite sur un porteur neuf. Signature : `Hooks::attach_capabilities(&mut self, event: &mut AttachCapabilitiesEvent)` avec `holder: AttachmentHolder` et `add(name, capability)`. | absent | `game_events:13` | 1 |
| 6 | **Poser un document de structure.** `edit_blocks` écrit des blocs en lot (`host/world_edit.rs:17`), `structure_template` rend un **instantané en lecture** (`:97`), `BlockEntityRef::merge_data` et `EntityRef::merge_nbt` écrivent les deux autres moitiés — mais **rien ne prend un document** (blocs + block entities + entités + orientation) et ne le pose d'un coup. Signature : `fn place_structure(&mut self, dimension: &str, doc: &StructureDocument, origin: [i32; 3], rotation: Rotation, mirror: Mirror) -> Result<PlaceReport, PlaceStructureError>`, `PlaceReport { placed: u32, refused: Vec<([i32; 3], PlaceRefusal)> }`. | partiel | `colony_world:6`, `blueprint:41` | 2 |
| 12 | **Tags d'un type de dégât.** `block_in_tag`, `entity_type_in_tag`, `fluid_in_tag` et `Tags::is_in_tag(ItemKey, TagKey)` existent ; aucun équivalent pour un type de dégât. Signature : `fn damage_type_in_tag(&self, damage_type: &str, tag: &str) -> Option<bool>` (à côté de `world/tags.rs:21`). | absent | `cavalry:138`, `misc_behaviour:11` | 2 |
| 11 | **Un job de chemin calculé par le moteur.** `mob_move_to`/`mob_move_to_path` **existent** (`host/mobs.rs:312`, `:338`) : le citoyen reçoit un ordre. Ce qui manque est de *calculer* : `fn find_path(&mut self, from: [i32; 3], to: [i32; 3]) -> Option<Path>`, `Path { nodes: Vec<PathNode>, cost: f32 }`, plus `recalc` et l'état de blocage. Le coût par appel manque aussi ; les prix **par type de nœud**, eux, existent (voir n° 29). | absent | `entity_pathfinding:13`, `manager_04:33` | 2 |
| 14 | **L'état d'un bloc arbitraire d'après ses six voisins.** Le hook `update_shape` **existe** (`hooks/command.rs:27`, `HookId::UpdateShape` `generated/mod_api_generated.rs:798`) et reçoit direction, position et état du voisin ; `hook:state_for_placement` existe aussi (`hooks/state_for_placement.rs:35`). Mais les deux ne répondent **que pour les blocs du mod** (part par bloc, « Answer only for your blocks ») : ce qui manque n'est pas le hook, c'est de **re-dériver** l'état d'un bloc **arbitraire** (celui d'un blueprint, d'un autre mod) à partir de ses 6 voisins. Signature : `fn state_for_neighbours(&self, block: BlockKey, at: [i32; 3], neighbours: [Option<BlockState>; 6]) -> Option<BlockState>`. | partiel | `placement:8` | 1 |
| 4 | **La nutrition d'un item et l'ordre des paliers d'outil.** Les composants et les dégâts **existent** (`ItemStack { damage, components }`, `item/item_stack.rs:62-67` ; `item_resource_*`, `host/items.rs:172-233`) ; il manque : `fn item_nutrition(&self, item: ItemKey) -> Option<FoodProperties>` (« le SDK n'expose aucune propriété alimentaire », `visitors:82`) et `fn item_tier(&self, item: ItemKey) -> Option<u32>` (l'ordre total des paliers de Forge, `util:68`). L'identité d'un stack (`building_utils:46`, `ai_build:108` : composants et NBT) est une **autre** demande, et n'est pas ici. | partiel | `visitors:82`, `util:58` | 2 |
| 15 | **Tourner / mirroir un état avant de le poser.** `BlockState::with(...)` change une propriété, pas d'appliquer la règle de rotation d'un état. Signature : `fn transform_state(&self, state: BlockState, rotation: Rotation, mirror: Mirror) -> Option<BlockState>`. | absent | `blueprint:106` | 1 |
| 18 | **Boîte et catégorie d'un type de mob déclaré.** La voie générale porte `width`/`height` mais sa catégorie n'a qu'un variant, `Misc` (`parts/entity_types.rs:38-45`, refus « after the registry froze » `:148`) ; la voie contenu n'a **ni** boîte **ni** catégorie (`content/entity_type.rs:10-41`, `deny_unknown_fields`). Signature : `enum GeneralEntityCategory { Monster, Creature, Ambient, WaterCreature, Misc }` et `EntityType { width: f32, height: f32, category: GeneralEntityCategory }`. Le butin et l'exp des mêmes sections sont servis (D21). | absent | `entity_mobs_api:11`, `:40` | 1 |
| 19 | **Franchissement de chunk par une entité** (`onEnteringChunkEntity`). `chunk_load`/`chunk_unload` sont par chunk, et `entity_entering_section` parle de section 16³. Signature : `Hooks::entity_changed_chunk(&mut self, event: &mut EntityChangedChunkEvent)` avec `entity`, `from: [i32; 2]`, `to: [i32; 2]`. | absent | `game_events:97` | 1 |
| 16 | **Deux templates d'entité de plus** : `minecraft:skeleton`, `minecraft:drowned`. Format de contenu, **mesuré sur l'arbre du jeu** : `ENTITY_TEMPLATES` en a 7 (`horizon-mod-package/src/content.rs:728-736`) et le refus est à `:1358`. Signature : `const ENTITY_TEMPLATES: [&str; 9]` (+ les deux dans `LIVING_TEMPLATES`, `:745`), le champ restant `EntityType { template: String }` (`content/entity_type.rs:16`). | absent | `entity_mobs:197`, `:202` | 1 |
| 17 | **Déclarer un enchantement.** `host/mod_enchantments.rs:13` ne porte que `enchantment_level_for` ; aucun `Registrar` n'enregistre un enchantement de mod. Signature : `fn declare_enchantment(&mut self, path: &str, spec: EnchantmentSpec) -> Result<(), EnchantmentError>` avec `EnchantmentSpec { max_level: u32, supported_items: Vec<String>, … }`. | absent | `items:120` | 1 |
| 1 | **Le nom affiché d'un item, côté serveur.** Java rend `getItemStack().getHoverName().getString()` (`BuildingBuilderResource.java:89-93`) et, à état égal, trie par **ce nom** (`:231`) ; le port n'a que l'identifiant de registre (`BuilderResource::named` laisse l'appelant fournir le nom). Signature : `fn item_name(&self, stack: &ItemStack) -> Text` (rend `Text::translate` de la clé, jamais une chaîne déjà traduite). Aucun module ne demande `lang_key_exists` : `commands:128`, `rs_management:38`, `requestable_api:53-58` et `research_api:120` demandent les clés de `assets/minecolonies/lang/`, que le port ne possède pas — du contenu, pas une primitive d'hôte. | absent (`text_from_json`, `text_from_legacy`, `text_to_nbt` existent, `host/text.rs:17-32` ; `ConfigClientHost::translate` est côté client, `host/config.rs:199-204`) | `building_utils:43` | 1 |
| 3 | **Envoi ciblé par suivi.** `ServerHost` ne sait envoyer qu'à **un joueur nommé** ; un client qui suit une entité, un chunk ou une dimension n'est pas joignable. Signature : `fn send_payload_to_tracking_entity(&mut self, entity: EntityRef, payload: &PayloadBytes) -> Result<u32, PayloadSendError>` et les trois frères `…_to_tracking_chunk(chunk: [i32; 2], …)`, `…_to_dimension(dimension: &str, …)`, `…_to_all(…)`. | absent | `channel:57` | 1 |
| 21 | **`edit_blocks` avec drapeaux et résultat par position.** La signature actuelle est `fn edit_blocks(&mut self, dimension: &str, edit: &BlockEdit) -> Result<u64, String>` (`host/world_edit.rs:17`) : ni `BlockUpdateFlags`, ni liste des positions refusées. Signature : `fn edit_blocks_with(&mut self, dimension: &str, edits: &[BlockEdit], flags: BlockUpdateFlags) -> EditReport`, `EditReport { written: u64, refused: Vec<([i32; 3], EditRefusal)> }`. | partiel | `colony_world:30`, `:57` | 1 |
| 22 | **Une propriété d'état entière** (`IntegerProperty`). `StateProperty` n'a que `Boolean` et `Enum` (arbre du jeu, `content.rs:358-371`). Signature : `StateProperty::Integer { name: String, min: i32, max: i32 }`. | absent | `blocks:58` | 1 |
| 23 | **Un contexte de hook qui donne le monde et l'entité** : `farmland_trample` est déclaré `context = "loop"` et ne reçoit ni l'un ni l'autre (`hooks/farmland_trample.rs:7-19`) — alors que le pont natif, lui, reçoit déjà `native_trample(dimension, entity, kind, pos, fall_distance, cancel)` (même fichier, `UpstreamNotes`). Signature : `context = "entity"` avec `FarmlandTrampleEvent { level: LevelRef, entity: EntityRef, pos: [i32; 3], fall_distance: f64, cancel: bool }`. | absent (sur la route mod ; la route native l'a) | `game_events:35` | 1 |
| 24 | **Un tick de colonie et le tick lent** : `server_tick` est global et sans niveau ni colonie (`hooks/server_tick.rs:6-18`). Signature : `fn colony_tick(&mut self, id: u64, level: LevelRef, slow: bool)`. **Hors liste : non bloquant** — une cadence par colonie se construit sur `server_tick` + une horloge (n° 13), donc cette entrée ne compte pas dans les 31 demandes bloquantes. | absent — **hors liste** | `wire_tick:62`, `:111` | 1 |
| 25 | **Le codec `Compound → PayloadBytes`.** `PayloadBytes(Vec<u8>)` est nu (`payload.rs:18`) et `horizon_core::nbt` **sait** écrire et relire les octets (`write_named`, `nbt.rs:1070` ; `read_named`, `:787`), mais la surface du mod ne ré-exporte que `Compound`, `Tag`, `NbtError` et `NETWORK_NBT_QUOTA` (`exports/horizon_core.rs`). Signature : `pub use horizon_core::nbt::{read_named, write_named};` ou, côté hôte, `fn payload_from_nbt(&self, compound: &Compound) -> Result<PayloadBytes, NbtError>` / `fn nbt_from_payload(&self, bytes: &PayloadBytes) -> Result<Compound, NbtError>`. | partiel (un ré-export) | `channel:16` | 1 |
| 26 | **`leftOwner` d'une flèche** : `projectile_set_owner` dit « Does not touch `leftOwner` » (`host/projectiles.rs:96-105`), et rien ne lit ni n'écrit le drapeau, donc le moteur peut livrer le lanceur comme cible (`entity_other:85`). Signatures : `fn projectile_left_owner(&self, projectile: ProjectileRef) -> Option<bool>` et `fn projectile_set_left_owner(&mut self, projectile: ProjectileRef, value: bool) -> bool`. | absent | `entity_other:85` | 1 |
| 27 | **Lire le monde en vrac pour un A\*** (instantané de chunks, cache de blocs). Chaque lecture est un aller-retour : `level_block_state` par position (`host/levels.rs:330`), `ChunkRef` ne porte que `pos`/`level` (`world/types.rs:450-465`), et `structure_template` lit un **template nommé**, pas une région du monde (`host/world_edit.rs:97`). Signature : `fn level_block_states(&self, level: LevelRef, min: [i32; 3], max: [i32; 3]) -> Option<Vec<BlockState>>`. | absent | `entity_pathfinding:121` | 1 |
| 28 | **La heightmap d'une colonne, variantes `_WG` incluses.** `surface_heights` rend bien une hauteur par colonne (`host/world_edit.rs:51`), mais son `Heightmap` n'a que `WorldSurface`, `MotionBlocking`, `MotionBlockingNoLeaves` et `OceanFloor` (`game.rs:8-13`) : pas de `WORLD_SURFACE_WG`, la surface d'avant les features, que lit `EmptyColonyStructure.isFeatureChunk` (`src/worldgen/MANQUANT.md:39-57`, le module). `level_block_floor_height` (`host/levels.rs:76-134`) est une hauteur de collision, pas une heightmap. Signature : `fn level_heightmap(&self, level: LevelRef, pos: [i32; 2], kind: Heightmap) -> Option<i32>`, avec une variante `Heightmap::WorldSurfaceWg` ajoutée à `game.rs:8-13` (ou la même variante acceptée par `surface_heights`). | absent | `worldgen:39` | 1 |
| 29 | **Les options de chemin d'un mob** (`PathingOptions`) — rouvert de D22. `mob_set_pathfinding_malus(mob, PathType, f32)` règle **un** malus par type de nœud et se nomme lui-même `Mob.setPathfindingMalus` (`host/mobs.rs:391`) : ce n'est pas le profil. Les drapeaux `mob_set_can_open_doors`, `mob_set_can_pass_doors` et `mob_set_can_float` (`:365`, `:374`, `:383`) ne servent que deux des dix champs (`can_open_doors`, `can_float`) et une des cinq permissions de la recherche (`canOpenDoors`) ; `enter_gates`, `enter_doors` (le drapeau de navigation `can_pass_doors` n'est pas ce champ), `drop_cost`, `jump_cost`, `pass_danger`, `can_swim`, `can_climb_advanced` et `turn_penalty` n'ont aucun écrivain (`src/cavalry/MANQUANT.md:240-269`). `entity_pathfinding` porte les 24 champs et les cinq permissions, et son `Costs::step` ne les dépense pas (`src/entity_pathfinding/MANQUANT.md:36-52`). Signature : `fn pathing_options(&mut self) -> Option<&mut PathingOptions>` dans `GoalContext`, le profil complet et non un malus par nœud. | partiel | `cavalry:240` | 1 |
| 30 | **L'inventaire d'une entité.** Le port lit `InventoryFacts` (`src/ai/facts.rs:313` ; `full` `:315`, `compostable` `:331`) mais rien ne le remplit : lecteurs `src/ai/worker.rs:2606` (`inventory.full`, `inventoryNeedsDump`) et `src/ai/composter.rs:316` (`compostable == 0`). Java : `worker.getInventoryCitizen()` (`AbstractEntityAIBasic.java:412` ; `getSlots()` `:1240`, doc `src/ai/facts.rs:309-311`). Signature : `fn entity_inventory(&self, entity: EntityRef) -> Option<Vec<Option<ItemStack>>>` (un élément par slot du handler citoyen, `None` = vide ; `full`, slots ouverts et comptes se dérivent dans le port). **Plus proche** : `LivingRef::equipment(host, EquipmentSlot) -> Option<ItemStack>` et `hand_item` lisent les slots d'équipement et la main, pas les slots du handler citoyen ; `BlockEntityRef::item_slot` lit un slot de block entity, pas d'entité. Jetons `surface.json` : `slot` (7), `stack` (4) ; aucun `invent`. | partiel | `ai:2606`, `:316` | 1 |
| 31 | **Les slots d'un conteneur de hutte.** `container_has_tool` (`src/ai/facts.rs:424`) lu `src/ai/worker.rs:2439` (`retrieveToolInHut`) ; `open_tool_requests`/`completed_tool_requests` (`src/ai/facts.rs:426`, `:428`) lus `src/ai/worker.rs:2443-2444`. Les clés du compound de hutte (`src/hut.rs:107-121` : `style`, `mirror`, `blueprint`, `level`, `hired`, `colony`, `main`) ne portent aucun inventaire. Java : `retrieveToolInHut` (`AbstractEntityAIBasic.java:1104-1140` via `building.getContainers()` `:1109`) ; requêtes d'outils : `building.getOpenRequestsOfTypeFiltered(...)` (`:982`, doc `src/ai/facts.rs:425-428`). Signature : `fn block_entity_slots(&self, block_entity: BlockEntityRef) -> Option<Vec<Option<ItemStack>>>` (tous les slots dans l'ordre, `None` = vide). Les compteurs de requêtes ne sont pas du contenu de conteneur : c'est l'état de bâtiment, qui relève du n° 24. **Plus proche** : `BlockEntityRef::item_slot(host, index)` lit un slot à indice connu, sans nombre de slots ni énumération, et `data()` rend le compound, pas les stacks. Jetons : `container` (2), `slot` (7), `items` (2). | partiel | `ai:2439`, `:2443` | 1 |
| 33 | **Saturation d'une entité vivante (les effets actifs se lisent déjà).** Champ `saturation` (`src/ai_work_07/facts.rs:425`), lecteur `src/ai_work_07/nether.rs:683` (`check_heal`). Java : `citizenData.getSaturation()` (`CitizenData.java:1193-1195`, champ `double` `:196` ; doc `src/ai_work_07/facts.rs:423`). Signature : `fn entity_saturation(&self, living: LivingRef) -> Option<f64>`. **Plus proche** : `LivingRef::health(host) -> Option<f32>` existe et le port le lit déjà (`src/wire_tick/citizen.rs:1345-1347` dans `host_facts`, recopié dans `Saved.health` `src/wire_tick/citizen.rs:549`, relu en production `:675`) — une lecture d'état d'entité existe donc, mais pas pour la saturation : côté SDK seuls `PlayerRef::food`, `set_food_level` et `set_saturation` touchent la nourriture, joueur uniquement. Les effets actifs se lisent (`LivingRef::effects(host) -> Option<Vec<ActiveEffect>>`) : cette entrée ne demande que la saturation. Jetons : aucun `saturation`, `effect` (2). | partiel | `ai_work_07:683` | 1 |

---

## 3. Les demandes retirées — l'API existe déjà sous un autre nom

**25 lignes, 24 familles.** Aucune ne doit entrer dans une issue amont : elle demanderait une
seconde fois ce que le build épinglé donne déjà. D1-D11 sont les réfutations de l'agrégat du 23/11,
**confirmées** une par une ; D12-D26 sont celles de cette passe, **sauf D22** (rouverte en §2,
n° 29) — et deux d'entre elles ne sont pas des familles entières : D18 réfute une partie de O9 (les
statistiques), D21 réfute C3 **et** la part « expérience » de C2. Le compte de modules de D1-D11 est
celui de l'agrégat (même convention) ; il ne sert à aucun classement ici.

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
| **D15** | **des hooks client de rendu : overlay monde, renderer de block entity, couche, renderer d'entité** (H9) | `render_level_stage`, `block_entity_submit`, `register_entity_layers`, `register_entity_renderers`, `register_layer_definitions`, `render_living_pre/post`, `debug_renderer_draw` — les cinq manques nommés sont servis ; la bordure de colonie et les renderers de block entity se posent, et le `cutout` des cultures passe par la route native (R-12), pas par un hook d'API. | 7 : game_events, manager_01, render, client_model, model_registry, compat_journeymap, misc_behaviour |
| **D16** | **un curseur de tampon typé (`FriendlyByteBuf`)** (W5) | `PayloadWriter`/`PayloadReader` sont des handles publics : `bool`, `string`/`str_within`, `var_int`, `var_long`, `finite_f32/64`, `option`, `list`, `nested`, `raw`, `bytes`, `finish`. `writeUUID` = 2 × `var_long`, `writeBlockPos` = 3 × `var_int` : convention, pas primitive. | 9 : graves, job_views, moduleviews, workorders_view, requestsystem_location, rs_factory, manager_07, settings_factories, network |
| **D17** | **un identifiant `Level.OVERWORLD`** (hors agrégat) | `handle:DimensionKey::OVERWORLD` / `::NETHER` / `::END` et `handle:LevelKey::OVERWORLD` dans `surface.json` | 2 : requestsystem_location (`:107`), wire_persistence (`:103`) |
| **D18** | **remettre une statistique de joueur à zéro** (partie de O9) | `player_stat` (`host/players.rs:512`), `player_reset_stat` (`:1110`), `player_set_statistics` (`:1394`) : `/resetsupplies` a sa primitive | 2 : commands_general, colony_commands |
| **D19** | **un tick d'entité de bloc qui porte position et type** (H4) | `block_entity_tick` (`hooks/block_entity_tick.rs`) : il tique **l'entité de bloc à `pos`**, quand son `id` est celui du mod, et donne `nbt`, `items` et `data` (`scope = "block_entity"`, `key = "entity"`). Ce qui manquait est le câblage du **port** (`src/loops/hut_tick.rs:15-24` ne garde qu'un compteur), pas une primitive. | 3 : blocks, wire_tick, loops |
| **D20** | **l'attribut d'un type de mob déclaré** (O12) | `Registrar::declare_attribute` (`parts/attributes.rs:82`, attribut neuf, bornes, sync), `declare_entity_attributes` (`parts/entity_attributes.rs:63`, jeu d'attributs d'un type) et `modify_entity_attributes` (`:90`, ajout à un type existant) : `minecolonies:mc_mob_damage` se déclare, et se pose sur le type. | 2 : entity_mobs, camps |
| **D21** | **une table de butin déclarable** (C3), et **une récompense d'expérience par type** (partie de C2) | Un paquet peut livrer `data/<ns>/loot_table/*.json` : `server_only_refusal` nomme explicitement « recipes, loot, tags » comme données que vanilla synchronise elle-même et **autorise** (`horizon-mod-package/src/content.rs:1105-1107`) ; les 18 tables se copient telles quelles, et `hooks/living_drops.rs` tranche le cas dynamique. L'exp a son hook : `living_experience_drop` (`hooks/living_experience_drop.rs:15`, « about to drop `original` points… change `amount`, or set `cancel` »). | 5 : entity_mobs_api, manager_09, crafting_api, generation, research_unlocks |
| **D23** | **les témoins de débogage d'un chemin** (P4) | `register_debug_renderers` (`hooks/register_debug_renderers.rs:39`) + `debug_renderer_draw` (`hooks/debug_renderer_draw.rs:15`) : un renderer de mod actif est appelé pour chaque vue d'un monde. Le chemin à dessiner vient de P1 (n° 11), pas d'une API de dessin. | 4 : path_results, navigation, commands_citizen, manager_09 |
| **D24** | **un registre vivant : chercher par id, lister, distinguer un id inconnu** (R1) | `KeysHost::registry_entry(registry, id) -> Option<RegistryEntry>` (`host/keys.rs:33`), `registry_entries(registry) -> Option<Vec<Identifier>>` (`:38`), `registry_entry_in_tag` (`:43`), `registry_protocol_id` (`:88`), plus les `Registrar` d'items, blocs, entités et attributs et `declare_datapack_registry` (`parts/datapack_registries.rs:57`) avec `level_datapack_entries`/`_read`/`_handle` (`host/levels.rs:117`, `:125`, `:137`). Les quatre sont `wasm: true` dans `surface.json`. Ce qui reste — « figer » — est le refus de déclarer après la phase d'enregistrement (`parts/entity_types.rs:148`). | 10 : api_impl, data_listeners, quests, research_api, ui_window_15, colony, colony_modules, buildings_api, interaction_registry, research_unlocks |
| **D25** | **l'encodage d'un id de registre sur le fil** (W3) | `RegistryEntry { registry: Identifier, id: Identifier }` est un type **`Wire`** (`content/registry_entry.rs:4-20`), construit par `handle:RegistryEntry::new` ; le test `named_entries_roundtrip_without_live_registries` (`:28`) encode deux noms sans registre vivant. C'est exactement « un id nommé, jamais un indice ». Et si un paquet doit rester compatible avec un indice, `registry_protocol_id` le donne **avec son avertissement** : l'indice ne vaut que pour une connexion et un reload (`host/keys.rs:78-86`) — donc jamais pour un id gardé. | 3 : manager_02, network, items_scrolls |
| **D26** | **mettre en file un tick de bloc ou de fluide** (`scheduleTick`, n° 20) | Le trait `LevelTicksHost` **déclare** `schedule_block_tick(pos, block, delay) -> bool` (`horizon-mod-vocab/src/world/types.rs:1450`) et son frère `schedule_fluid_tick(pos, fluid, delay) -> bool` (`:1454`) ; l'import wire existe (`horizon-mod-api/generated/wire_guest_generated.rs:111`, `:112`) et est cité par `hooks/notes.rs:17`. `block_tick` (`host/levels.rs:1051`) reste l'exécution immédiate, mais programmer se fait par ce trait. | 1 : placement |

---

## 4. Ce qui n'est pas une demande à Horizon (et ne doit pas entrer dans une issue)

**13 lignes, 11 familles (R-7 en couvre deux) + 3 parties.** Elles étaient comptées comme des manques d'API dans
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
| R-12 | **la couche de rendu d'un bloc** (`ItemBlockRenderTypes`, `client_model:90`) | Le SDK ne l'expose pas **et n'a pas à l'exposer pour ce port** : `hook:block_render_visibility` (`hooks/block_render_visibility.rs`) ne fait que **cacher** un état au mesher, et `BlockStates::is_solid_render` (`block/block_states.rs:190`) ne fait que **lire** s'il rend solide. La déclaration de couche appartient à l'hôte (`src/client_model/MANQUANT.md:82-88`), et le port est un **mod natif** : elle se pose par la route native (`[[native.mixin]]`, `docs/modding/src/llms.txt:5`, `reference/manifest.md:59-71`), comme les buts d'entité (R-10), pas par une primitive `mod_api`. | 1 : client_model |
| R-13 | **l'identité d'un stack** (item + dégâts + NBT + capability ; `building_utils:46`, `ai_build:108`) — *partie* de O11, appelée « une autre demande » sans verdict dans les passes précédentes | Le SDK donne `ItemStack { damage, components }` (`item/item_stack.rs:62-67`) et les composants ; `ItemStorage.equals` (item + NBT + capability) est une **règle du port**, comme le `NeedKey { description_id, tag_hash }` déjà écrit (`src/ai_build/MANQUANT.md` §6). Il manque un **type d'identité du port** (dans `crate::inventory`), pas une primitive d'hôte : la composer est de la dette interne, pas une issue amont. | 2 : building_utils, ai_build |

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
   `horizon-mod-vocab`. Les lignes citées (`content.rs:728`, `:1358`, `:358-371`, `:767-830`)
   viennent du clone du jeu (`horizon-se/crates/horizon-mod-package/`), pas de l'API. Une PR amont
   doit les re-mesurer.
2. **L'horloge murale** : quatre modules la demandent, un la refuse explicitement (`game_events:111`
   : « aucune n'est souhaitable », une date de machine casse un tick rejoué). La décision revient à
   Simon, comme le module l'écrit : soit la primitive, soit un réglage serveur `holiday_mode`.
3. **Le registre vivant (R1 de l'agrégat, 10 modules)** : il est maintenant **classé** — réfuté en
   D24, preuve à l'appui (`registry_entry`/`registry_entries` sont `wasm: true`). La passe
   précédente l'avait laissé hors classement ; c'était le trou le plus gros, il est fermé.
4. **Les comptes `n`** sont des **dossiers**, jamais des sections (`§0`), et le script du §6 les
   recalcule depuis la colonne « modules ». Un module qui cite la même demande dans deux sections
   compte une fois ; un module qui cite deux demandes différentes compte dans les deux.
5. Les 90 `RAPPORT.md` n'ajoutent **aucune famille nouvelle** : ils corroborent les 48
   (`combat_threat` sur les destinataires, `workorders_view` et `graves` sur la liste et le tampon,
   `entity_other` sur `leftOwner`, `network` sur le codec compound↔texte, `misc_behaviour` et
   `compat_journeymap` sur le rendu monde). Les seuls ajouts nets sont le n° 26 (`leftOwner`) et le
   n° 28 (`level_heightmap`, absent de l'agrégat — voir §8.13).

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

# contrôle PAR IDENTIFIANT : le nom demandé existe-t-il dans le SDK épinglé ?
# une ligne par entrée BLOQUANTE de §2 (le n° 24, hors liste, n'y entre pas) ;
# TROUVE = le nom y est déjà, l'entrée est à reclasser.
# (Un mot du corps ne prouve rien : « tick », « bloc » ou « liste » se trouvent partout ;
#  c'est ce contrôle-là qui aurait vu que `schedule_block_tick` existe.)
sdk=.horizon/sdk/api/crates
while IFS='|' read -r num pat; do
  [ -z "$num" ] && continue
  hit=$(grep -rnE "$pat" "$sdk" 2>/dev/null | head -1)
  if [ -n "$hit" ]; then
    echo "entree $num : TROUVE ${hit#$sdk/} -> reclasser"
  else
    echo "entree $num : absent confirme"
  fi
done <<'EOF'
1|fn item_name
2|add_list([^a-z_]|$)
3|send_payload_to_tracking_entity
4|item_nutrition|item_tier
5|attach_capabilities
6|place_structure
7|set_max_up_step
8|SubscriptionId
9|mod_screen_open_with
10|humanoid_setup_anim
11|find_path
12|damage_type_in_tag
13|wall_clock_millis
14|state_for_neighbours
15|transform_state
16|ENTITY_TEMPLATES
17|declare_enchantment
18|GeneralEntityCategory::Monster
19|entity_changed_chunk
21|edit_blocks_with
22|IntegerProperty
23|fn farmland_trample\(&mut self, event
25|payload_from_nbt
26|projectile_left_owner
27|level_block_states
28|level_heightmap
29|pathing_options|struct PathingOptions
30|entity_inventory
31|block_entity_slots
32|entities_within_radius
33|entity_saturation
EOF
```

Sortie, **31 lignes, une par entrée bloquante de §2** (le n° 24 est hors liste) :

```
entree 1 : absent confirme
entree 2 : absent confirme
entree 3 : absent confirme
entree 4 : absent confirme
entree 5 : absent confirme
entree 6 : absent confirme
entree 7 : absent confirme
entree 8 : absent confirme
entree 9 : absent confirme
entree 10 : absent confirme
entree 11 : absent confirme
entree 12 : absent confirme
entree 13 : absent confirme
entree 14 : absent confirme
entree 15 : absent confirme
entree 16 : absent confirme
entree 17 : absent confirme
entree 18 : absent confirme
entree 19 : absent confirme
entree 21 : absent confirme
entree 22 : absent confirme
entree 23 : absent confirme
entree 25 : absent confirme
entree 26 : absent confirme
entree 27 : absent confirme
entree 28 : absent confirme
entree 29 : absent confirme
entree 30 : absent confirme
entree 31 : absent confirme
entree 32 : absent confirme
entree 33 : absent confirme
```

L'entrée 16 est la seule dont la preuve ne peut pas venir de la release SDK (§5.1) : `ENTITY_TEMPLATES`
vit dans `horizon-mod-package`, hors de `.horizon/sdk/api/crates/`. **Contre-épreuve** : la même
commande sur l'ancienne entrée 20 rend `horizon-mod-vocab/src/world/types.rs:1450`
(`fn schedule_block_tick`) — un `TROUVE` qui la sort de §2 ; c'est le déplacement fait en §3 (D26).
Le n° 24 (`colony_tick`) est **hors liste** : non bloquant, il n'entre pas dans ce contrôle. Le n° 29
est la réouverture de D22 ; son motif `pathing_options` ne trouve rien, et c'est bien `PathingOptions`
qui manque, pas `mob_set_pathfinding_malus` (qui, lui, existe en `host/mobs.rs:391`).

```sh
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

Le diff de la branche contre la base `8faac05` ne touche **que** `src/_audit/**` : **douze commits**
— les dix de la passe précédente (`44492d1`, `e4e0932`, `9282ad2`, `4244510`, `b56dbec`, `eacccd4`,
`b0ef4d8`, `b51de3b`, `aed20c2`, `fd07000`), le correctif de la relecture (`861214c`), plus le
présent correctif. Le premier porte la liste, les suivants la corrigent
(recompte des `n` par dossier, retrait des familles réfutables, passage 48 → 64 qui somme, citations
vérifiées, puis les deux relectures). Le `AGENTS.md` du worktree, entré par accident dans un commit
intermédiaire, a été **remis à sa version de base** : il ne fait plus partie du diff.

Ce ticket ne livre pas de code Rust : la porte n'a donc aucun test `audit_api` à lancer et rend
VERT sur `true` (`.bureau/gate.log`). Le diff se contrôle à la main, et les deux scripts du §6 le
font : 27 entrées bloquantes dont le `n` égale le nombre de dossiers, et le contrôle **par
identifiant** (27 lignes, aucune entrée bloquante de §2 dont le nom demandé existe déjà dans le SDK).

---

## 8. Corrections de cette passe

La relecture du tour précédent a porté sur dix points (1-10), celle du tour suivant sur cinq (11-15),
l'arbitrage sur sept (16-22), la relecture suivante sur neuf (23-31), puis sur quatre (32-35) et la
présente sur sept (36-42). Les points 1 à 5 de l'arbitrage étaient **déjà** appliqués aux points 11-15 —
entrée 20 en §3 (D26), phrase de l'entrée 14, entrée 28 `worldgen`, contrôle par identifiant du §6,
`ui_window_15:115` — et n'ont donc rien changé ici. Voici ce que chaque défaut a changé. Les
corrections des passes antérieures (D24 sur le registre vivant, signatures des n° 16/18/21/23/24/25/26)
restent acquises ; pour le n° 14, c'est le point 12 qui fait foi ; pour P2/D22, c'est le point 32 qui
fait foi — la réfutation D22 est **annulée** ; pour le n° 5 c'est le point 37, pour le n° 15 le
point 39 et pour le n° 29 le point 40.

1. **Entrée 5, « on attache une capacité » : 5 citations sur 7 étaient hors sujet.** `manager:90`
   (sauvegarde), `util:58` (palier d'outil), `network_messages:47` (Spawn), `entity_mobs:483`
   (claim map, R-2) et `colony_world:79` (claims) ne demandent pas le moment d'attache. Restent
   `game_events:13` (le hook `AttachCapabilitiesEvent`) et `colony_commands:10` (la capability de
   chunk) : `n` passe de 7 à **2**, l'entrée descend au palier 3.
2. **Entrée 3, « envoi ciblé par suivi » : une seule citation portait la demande.** `channel:57`
   décrit les neuf distributeurs de Java contre deux côté SDK ; `network_messages:197` dit
   explicitement que ce ne sont pas des manques du SDK, `game_events:163` est H11 réfuté en R-5,
   `combat_threat:67` est R-3, `citizen_handlers:145` parle de lignes de chat, `manager_07:48`
   d'abonnés du port et `network:127` de six messages. `n` passe de 7 à **1**, palier 3.
3. **Entrée 6, « poser un document de structure » : quatre citations ne demandaient pas la pose.**
   `manager_05:62` (paquets), `workorders_core:9` (charger un blueprint), `ui_window_02:9`
   (navigateur de packs) et `misc_behaviour:163` (modèle de blueprint de navire) sortent ;
   `ui_window_07:79` est un aperçu client, pas une pose. Restent `colony_world:6`
   (`place_template`) et `blueprint:41` (le convertisseur qui ne peut pas poser) : `n` = **2**,
   palier 3.
4. **Entrée 4, nutrition et palier d'outil : citations corrigées.** `crafting_api:18`/`:39`,
   `recipe_utils:159`, `research_api:189` et `tile_entities:179` ne parlent ni de nutrition ni de
   palier et sortent. La nutrition de `visitors` est en `:82`, pas `:30` ; le palier d'outil est
   `util:58` ; `building_utils` est cité à `:46`/`:63` (identité, pas au nom d'item `:30`). `n`
   passe de 7 à **4** (`building_utils`, `ai_build`, `visitors`, `util`), palier 2.
5. **Entrée 1, langue : la demande est bornée au serveur.** « Aucune existence de clé » était faux :
   `ConfigClientHost::translate` rend `Option<String>`
   (`.../horizon-mod-vocab/src/host/config.rs:199-204`) et `ui_window_04:31-34` dit qu'il suffit à
   `I18n.exists`. Les fenêtres client (`ui_window_04`, `09`, `10`, `17`) ne dépendent donc pas
   d'une table serveur et sortent ; `misc_behaviour:195` dit lui-même que rien ne manque pour sa
   boîte, et `recipe_utils:182` est « Ce qui n'est PAS manquant ». `requestable_api` est cité à
   `:51` (M-4, les clés `lang`) et non `:72` (M-6, le demandable). Restent `building_utils:30`,
   `requestable_api:51`, `research_api:114`, `commands:128`, `rs_management:25` : `n` passe de 11
   à **5**. Pour `ui_window_17`, `:130` est « Ce qui n'est pas un manque » ; `:118` nomme une
   composition de texte que `Text::translate` et `ConfigClientHost::translate` servent déjà côté
   client, donc le module n'entre pas dans la demande serveur.
6. **Le contrôle des citations ne validait qu'un titre.** Le script du §6 lisait alors le **corps**
   de la section citée et le comparait aux mots du besoin de l'entrée (`need`), entrée par entrée :
   96 citations, 0 hors titre, 0 hors besoin. C'est ce contrôle qui a aussi fait tomber les
   citations fausses des entrées 2, 7, 8, 9, 11, 12, 15, 21 et 27 (voir §8.7). **Ce contrôle par
   mots-clés est remplacé depuis par le contrôle par identifiant du point 14** : il validait un mot
   du corps, pas la demande, et c'est ce qui a laissé passer le faux `absent` de l'entrée 20.
7. **Citations fausses hors des cinq entrées signalées.** Correction vers la section qui nomme
   réellement la demande : `ui_window_11:55` et `ui_window_12:101` (listes), `entity_ai:45` et
   `navigation:23`/`:70` (pose et hauteur de marche), `graves:26` (bus), `manager_04:33`
   (pathfinder), `misc_behaviour:11` (tag de dégât, déplacé de l'entrée 5 vers l'entrée 12),
   `workorders_view:34` (rotation du blueprint), `colony_world:30`/`:57` (drapeaux et résultat de
   `edit_blocks`), `entity_pathfinding:121` (lecture en vrac). Les modules qui n'avaient aucune
   section correspondante sortent : `ui_window_06` (identifiant d'écran), `colony_modules` (bus),
   `compat_mods` (égalité d'un type, pas un tag), `ai_work_05`, `ai_work_06`, `entity_other`,
   `citizens`, `entity_ai:125` (tag de dégât). L'entrée 12 passe ainsi de 5 à **2** modules
   (`cavalry`, `misc_behaviour`) et rejoint le palier 3.
8. **`README.md` annonçait 29 demandes ouvertes** contre 27 entrées / 28 demandes : ramené à **27
   demandes bloquantes** (voir le point 35 pour les 28 entrées, n° 24 hors liste).
9. **« Trois commits » était faux** : `8faac05..HEAD` en portait six avant ce correctif, et sept
   avec lui (§7).
10. **`host/tags.rs:21` était le mauvais chemin** : les tags sont dans `world/tags.rs:21` (D4 le
    citait déjà correctement, `:172`).
11. **Entrée 20, « mettre en file un tick » : un faux `absent`, le défaut le plus coûteux.** Le trait
    `LevelTicksHost` déclare `fn schedule_block_tick(&mut self, pos, block, delay) -> bool`
    (`horizon-mod-vocab/src/world/types.rs:1450`) et `schedule_fluid_tick` (`:1454`) ; l'import wire
    est là (`horizon-mod-api/generated/wire_guest_generated.rs:111`). L'entrée **sort de §2** et va en
    §3 (D26) avec ces preuves ; O3 passe de « ouverte » à « retirée » — à cette passe, 26 ouvertes,
    11 retirées, 11 reclassées = 48 (le recompte courant est au point 32).
12. **Entrée 14 : le hook `update_shape` existe.** `horizon-mod-vocab/src/hooks/command.rs:27`, avec
    `HookId::UpdateShape` (`horizon-mod-vocab/generated/mod_api_generated.rs:798`) : il reçoit
    direction, position et état du voisin, pour les blocs du mod. La phrase dit maintenant que ce qui
    manque n'est pas le hook mais la **re-dérivation pour un bloc arbitraire avec ses 6 voisins**.
    `ai_build:191` et `blueprint_iterators:124` sortent (ils demandent si le monde porte **déjà**
    l'état du blueprint — un saut de position) ; `n` passe de 4 à **2** (`placement:8`,
    `plantation_specific:7`).
13. **Famille `worldgen` ajoutée, elle n'était pas absente en silence.** `src/worldgen/MANQUANT.md:38-57`
    nomme `level_heightmap(level, pos, kind) -> Option<i32>` pour `WORLD_SURFACE_WG` ; `surface_heights`
    (`horizon-mod-vocab/src/host/world_edit.rs:51`) ne couvre que `Heightmap`, dont l'enum n'a pas de
    variante `Wg` (`horizon-mod-vocab/src/game.rs:8-13`). Nouvelle **entrée 28**, `n = 1`
    (`worldgen:39`), hors agrégat : le total examiné passe de 63 à **64** et §1.1/§1.2 suivent.
14. **Le contrôle par mots-clés (`need`) est remplacé par un contrôle par identifiant.** Il validait un
    mot du corps (« liste », « bloc », « tick ») — d'où le faux « 0 hors besoin » et l'entrée 20 qui
    passait. Le §6 fait maintenant, pour chaque entrée, `grep -rn "<nom demandé>"` dans
    `.horizon/sdk/api/crates/` et rend une ligne par entrée : **27 lignes**, toutes `absent confirme` ;
    la contre-épreuve sur `schedule_block_tick` rend `TROUVE` et l'aurait fait sortir de §2.
15. **`ui_window_15:131` était « Deux défauts gardés » :** le widget de liste est en `:115`. La citation
    de l'entrée 2 est corrigée ; `n` valait 11 à cette passe, il passe à 10 au point 16.
16. **Entrée 2, liste : `ui_window_09` ne demande aucune liste.** `src/ui_window_09/MANQUANT.md:31-48`
    veut une icône d'objet, un texte en lecture seule, une image et une grille — aucun `list`/`scroll` :
    le module sort. `widgets:46` pointait `ButtonSprites` (§2 du fichier) ; la liste est en
    `widgets:127` (« La barre de défilement n'est pas modélisée »). `n` passe de 11 à **10**.
17. **Entrée 1, langue : un seul module demande une primitive.** `commands:128`, `rs_management:38`,
    `requestable_api:53-58` et `research_api:120` demandent les **clés de `assets/minecolonies/lang/`**
    (du contenu que le port ne possède pas) ou une traduction côté client, pas `lang_key_exists` :
    aucun module ne demande cette méthode, et le ticket interdit de proposer une API sans demandeur —
    elle sort. Seul `building_utils:43` demande `item_name` (« une lecture de `lang` par item côté
    hôte »). L'entrée se réduit à `item_name`, `n` passe de 5 à **1**, palier 3.
18. **Entrée 10, modèle client : le mauvais module, et des citations qui ne portaient rien.**
    `client_model` demande `block_render_layer` (`src/client_model/MANQUANT.md:90`) — pas le résidu —
    et part en **R-12** (§4) : la route native, pas une primitive d'API. `model_registry:93` est
    « Les 82 `createBodyLayer()` sont la tranche suivante, pas un trou » ; sa demande est
    `LivingRenderState { appearance }` en `:53`. Les citations sont ramenées à
    ce qui porte les éléments : `client_models:98` (visibilité de couche), `raider_models:34` (idem),
    `raider_models:68` (`humanoid_setup_anim`), `render:66`/`:69` (`attack_time`). `fn model_part(&self,
    name)` n'a **aucun** demandeur (`client_models:140-165` conclut « Rien a demander a l'API ») et sort.
    `n` passe de 5 à **4** — le relecteur annonçait 3, mais `render:66-69` demande bien `attack_time`,
    l'un des éléments : la source en compte 4 (`client_models`, `raider_models`, `render`,
    `model_registry`), pas 3.
19. **Entrée 4, nutrition et palier : deux citations demandaient l'identité d'un stack.**
    `building_utils:46` (§ « L'identité d'item complète » : item + dégâts + NBT) et `ai_build:108`
    (§ « L'identité d'un stack ») ne demandent ni `item_nutrition` ni `item_tier` ; le point 4
    lui-même le disait (« identité »). Ils sortent. Restent `visitors:82` (aucune propriété
    alimentaire exposée) et `util:58` (l'ordre total des paliers, `:68`) : `n` passe de 4 à **2**,
    palier 3.
20. **Entrée 16, templates : deux citations hors sujet.** `entity_mobs_api:11` est M-1
    `width`/`height`, déjà cité par l'entrée 18 ; `camps:55` est « une décision, pas un manque »
    (`src/camps/MANQUANT.md:5` : « aucune primitive du SDK ne manque »). Les deux sortent, et la
    citation restante est ramenée de `:158` (la liste des 36 JSON) à `:197`/`:202`, où le module
    demande `skeleton` et `drowned` en amont. `n` passe de 3 à **1**, palier 3.
21. **Entrée 8, bus : `events:83` est l'entrée R-11.** « Tenir les objets que Java passe » est
    reclassé en R-11 (§4) ; le bus est en `events:34` (s'abonner depuis un handler) et `events:143`
    (l'ordre `EventPriority`). `:83` sort, `:143` entre. `n` reste **5** (`events` compté une fois).
22. **Entrée 23, `farmland_trample` : `game_events:52` est l'arrêt d'un son.** C'est le manque D14,
    pas le contexte du hook ; il sort, `game_events:35` (§2, « Un hook qui remet le mauvais contexte »)
    reste seul. `n` reste **1**.
23. **`block_render_layer` n'était classé nulle part.** `src/client_model/MANQUANT.md:90-91` demande
    `fn block_render_layer(&self, block: BlockKey) -> RenderLayer` ; le §8.18 le citait sans verdict.
    Il part en **R-12** (§4) : `hook:block_render_visibility` (`hooks/block_render_visibility.rs`) ne
    fait que **cacher** un état au mesher et `BlockStates::is_solid_render` (`block/block_states.rs:190`)
    ne fait que **lire** s'il rend solide ; la source dit elle-même que la couche appartient à l'hôte
    (`:82-88`), et la limite qu'elle écrit est « un mod **wasm** n'a pas de point d'entrée » (`:84`).
    Le port est natif : la route native (`[[native.mixin]]`, `docs/modding/src/llms.txt:5`) la pose,
    comme les buts d'entité (R-10). `n = 1` (`client_model`), **27 entrées bloquantes inchangées** ;
    §1 et §4 passent alors à 12 lignes reclassées (13 avec R-13, point 33), R-12 étant une *partie*
    de H9 comme R-3 l'est de O8.
24. **Entrée 10 : `riding` manquait.** La source demande
    `LivingRenderState { riding: bool, attack_time: f32 }` (`src/render/MANQUANT.md:63-69` :
    `model.riding = citizen.getVehicle() != null` en `:63-64`, `model.attackTime = citizen.attackAnim`
    en `:66-69`) ; l'entrée ne portait que `attack_time`. Le champ est ajouté à la signature
    (`render:63-69`), `n` reste **4** (`render` déjà compté).
25. **Entrée 16 : palier faux.** `n = 1` mais la ligne était au palier 2 (« 3 à 6 modules »). Elle
    rejoint le **palier 3**, comme le disait déjà §8.20.
26. **Entrée 15 : `structures` ne demande pas `transform_state`.** `src/structures/MANQUANT.md:170-183`
    demande `RotationMirror.calcDifferenceTowards` (la composition inverse), pas la rotation d'un état ;
    `structures:170` sort. Restent `blueprint:106` et `workorders_view:34` : `n` passe de 3 à **2**,
    palier 3.
27. **Entrée 17 : deux citations demandaient autre chose.** `compatibility:145` demande `getMinLevel`
    en lecture (`src/compatibility/MANQUANT.md:145-160`) et `generation:8` les cinq tables de
    l'enchanter (`src/generation/MANQUANT.md:8-27`), pas `declare_enchantment` ; les deux sortent.
    Reste `items:120` : `n` passe de 3 à **1**, palier 3.
28. **Entrée 18 : `camps:55` est M-C2.** `src/camps/MANQUANT.md:5` dit « aucune primitive du SDK ne
    manque » et `:55` est « une décision, pas un manque » : il sort. Restent `entity_mobs_api:11`/`:40` :
    `n` passe de 2 à **1**, palier 3.
29. **Entrée 19 : `entity_mobs:483` est M-15.** `src/entity_mobs/MANQUANT.md:483-492` demande la claim
    map (R-2), pas le franchissement de chunk ; il sort. Reste `game_events:97` : `n` passe de 2 à
    **1**, palier 3.
30. **Entrée 13 : deux citations d'horloge murale étaient décalées.** `wire_tick` est en `:120` (pas
    `:111`) et `combat_threat` en `:60` (pas `:46`) ; `registries:75` et `commands_general:152`
    restent. `n = 4` inchangé.
31. **§6 : le motif de l'entrée 10 cherchait `set_layer_visible`.** L'entrée ne propose plus ce nom :
    elle demande `LivingRenderState { riding, attack_time }`, `appearance`/`entity_attachment`, une
    visibilité de `LayerDefinition` et `humanoid_setup_anim`. Le contrôle par identifiant cherche
    maintenant `humanoid_setup_anim` ; la sortie reste 27 lignes (n° 24 exclu), toutes `absent confirme`.
32. **D22 rouverte : `mob_set_pathfinding_malus` n'est pas `PathingOptions`.** Le SDK dit lui-même
    `Mob.setPathfindingMalus` (`host/mobs.rs:391`) : un **malus par type de nœud** sur le mob, pas le
    profil de chemin. `mob_set_can_open_doors` (`:365`), `mob_set_can_pass_doors` (`:374`) et
    `mob_set_can_float` (`:383`) ne servent que deux des dix champs (`can_open_doors`, `can_float`) et
    une des cinq permissions de la recherche (`canOpenDoors`) ; `enter_gates`, `enter_doors`,
    `drop_cost`, `jump_cost`, `pass_danger`, `can_swim`, `can_climb_advanced` et `turn_penalty` n'ont
    aucun écrivain (`src/cavalry/MANQUANT.md:240-269`). `entity_pathfinding` porte les 24 champs et les
    cinq permissions, et son `Costs::step` ne les dépense pas (`src/entity_pathfinding/MANQUANT.md:36-52`).
    Nouvelle **entrée 29**, `partiel`, `n = 2` (`entity_pathfinding:42`, `cavalry:240`) ; D22 sort de
    §3. §1.1 : Pathfinding passe à 3 ouvertes (P1, P2, P3) et 1 retirée (P4). §1.2 : 29 familles
    ouvertes → **28 entrées** (W2/O8 fusionnées, n° 24 hors liste), 24 retirées, 11 reclassées ;
    `29 + 24 + 11 = 64` et `48 = 27 + 10 + 11`. Le relecteur annonçait `25 + 12 + 11` : le recompte
    exact ne déplace pas H3 (hors liste mais toujours famille ouverte) et ne fait pas de R-13 une
    famille de plus (c'est la *partie* « identité » de O11).
33. **L'identité d'un stack reçoit son verdict : R-13.** `building_utils:46` et `ai_build:108`
    demandent `ItemStorage.equals` (item + NBT + capability), pas une primitive d'hôte : c'est la
    *partie* de O11 à écrire dans `crate::inventory`, comme le `NeedKey` de `ai_build` §6. R-13 entre
    en §4 avec ses deux modules ; §4 passe à **13 lignes**, 11 familles + 3 parties.
34. **Le palier 2 n'était pas classé par `n`.** Le §2 dit maintenant que seuls les **paliers** suivent
    `n` et que, dans un palier, l'ordre n'est pas garanti : le n° 10 (`n = 4`) précède le n° 11
    (`n = 5`). Aucun `n` ne change. *(L'exemple vaut pour l'état d'alors ; le n° 11 est depuis passé au
    palier 3, point 36.)*
35. **Le n° 24 (`colony_tick`) est hors liste.** Il est déclaré « non bloquant : se construit sur
    `server_tick` + une horloge ». Le ticket n'admettant que les demandes qui bloquent, la ligne garde
    son numéro mais passe en verdict `absent — hors liste` ; elle ne compte pas dans les 27 demandes
    bloquantes et n'entre pas dans le contrôle par identifiant du §6. `README.md` reste à **27
    demandes bloquantes** (28 entrées, n° 24 hors liste).
36. **Entrée 11, job de chemin : trois des cinq modules ne demandaient pas de calculer un chemin.**
    `pathfinding_proxy:168` est le §7 du module : « Rien n'est inventé », le proxy ne cherche jamais
    de route et un appelant qui en veut une appelle `crate::pathfinding::plan` (`:176-178`).
    `pathfinding_api:45` demande un **but interrogeable** dans `pathfinding::Request` et conclut
    « **Hors de ce module** : `pathfinding` n'est pas à moi » (`:63`). `path_results:22` demande
    l'`ExecutorService`/`Future` de `PathResult.startJob`, et le § le dit **structurellement
    impossible** sur wasm (« aucune déclaration `thread`, `spawn`, `async`, `executor` ou
    `future` », `:32-35`). Restent `entity_pathfinding:13` (le `recalc` du navigateur, seconde
    moitié de la signature) et `manager_04:33` (`createSignPath` démarre un `PathJobSignConnection`) :
    `n` passe de 5 à **2**, l'entrée descend au palier 3. L'exemple d'ordre du §2 suit le
    déplacement (`n° 8`, `n = 5`, précède `n° 10`, `n = 4`).
37. **Entrée 5, `colony_commands:10` ne demande pas `attach_capabilities`.** Son §1
    (`src/colony_commands/MANQUANT.md:10-29`) demande une `PendingClaims` **dans `crate::manager`**
    (`:28`), c'est-à-dire une file de claims de chunks, pas le moment où une capacité est construite
    sur un porteur neuf. Il sort, `n` passe de 2 à **1** (`game_events:13`).
38. **Entrée 14, `plantation_specific:7` demande du contenu, pas une re-dérivation d'état.** Son §1
    (`src/plantation_specific/MANQUANT.md:7-39`) demande d'extraire les tags vanilla et d'écrire un
    prédicat `can_survive(state, below, around)` avant `plant`, et le dit lui-même : « C'est du
    contenu de jeu, pas du code MineColonies » (`:39`). Il ne demande donc pas au moteur de
    re-dériver l'état d'un bloc arbitraire : il sort, `n` passe de 2 à **1** (`placement:8`).
39. **Entrée 15, `workorders_view:34` demande un aperçu, pas une transformation d'état.** Son §2
    (`src/workorders_view/MANQUANT.md:34-45`) demande `View::blueprint()` (`:43`), un aperçu client
    qui appelle le parseur `port-blueprint` sur `structure_pack()` + `file_name()` ; la rotation et
    le miroir y sont portés par la vue (`rotation`, `mirrored`, `bounds`), pas appliqués à un
    `BlockState`. Le point 26 avait gardé cette citation : elle sort, `n` passe de 2 à **1**
    (`blueprint:106`).
40. **Entrée 29, `entity_pathfinding:42` demande d'élargir `Costs::step`, pas un profil de chemin.**
    Son §2 (`src/entity_pathfinding/MANQUANT.md:35-55`) conclut : « Pour brancher les sept, il faut
    élargir `Costs::step` à un état de bloc (ce qui est un changement de la première version, **pas
    d'API**) » (`:55`). Le module ne demande donc rien à l'hôte ; il sort, `n` passe de 2 à **1**
    (`cavalry:240`). Le point 32 l'avait compté : sa citation du corps (`:36-52`) reste comme
    **mesure** des 24 champs, pas comme demandeur.
41. **Entrée 28, la citation `worldgen:38` visait une ligne vide.** La section est
    « `## 2. getFirstOccupiedHeight / getFirstFreeHeight n'ont pas d'équivalent », qui commence à
    `src/worldgen/MANQUANT.md:39` ; la sortie demandée est en `:56-57`. La citation de l'entrée passe
    à `worldgen:39` et l'intervalle du §8.13 à `:39-57`.
42. **Entrée 16, le refus de template est en `content.rs:1358`, pas `:1357`.** Mesuré sur
    `horizon-se/crates/horizon-mod-package/src/content.rs` : `file.sounds.validate(&kind)?` est en
    `:1357` et `if !ENTITY_TEMPLATES.contains(&file.template.as_str())` en `:1358`. La citation de
    l'entrée et celle du §5.1 sont corrigées ; `ENTITY_TEMPLATES` a bien 7 entrées en `:728-736`
    et `LIVING_TEMPLATES` 6 en `:745`, inchangés.

---

## 9. Ajout T-0293 — les quatre primitives des faits vivants (base `ad99be12`, 2026-12-12)

`FAITS_VIVANTS.md` (T-0285) compte 20 faits `api-absente` sur 35 ; sa dernière section nommait
quatre primitives absentes de ce fichier. Elles entrent ci-dessus en n° 30 à 33, sans renumérotage :
`entity_inventory` (inventaire d'entité), `block_entity_slots` (slots d'un conteneur de hutte),
`entities_within_radius` (scan borné), `entity_saturation` (saturation en lecture d'entité vivante).
Le n° 32 (`n = 3`) est au palier 2, les trois autres (`n = 1`) au palier 3 ; §1 et le contrôle par
identifiant du §6 passent à 32 entrées / 31 bloquantes (les chiffres de §7 et §8 restent ceux de
T-0009). Chaque `fichier:ligne` des quatre entrées a été relu sur cet arbre (champs, lecteurs,
clés `src/hut.rs:107-121`, lecteur `src/ai_work_07/nether.rs:683`) et chaque appel Java vérifié
dans `/workspace/minecolonies-src`.

Mesure `surface.json` du jour (même méthode que le ticket) : aucun jeton `invent`, `saturation` ni
`nearby` ; voisins `container` (2), `slot` (7), `stack` (4), `items` (2), `entities` (1),
`effect` (2). Deux bornages volontaires, mesurés sur la surface : les effets actifs se lisent déjà
(`LivingRef::effects`), donc le n° 33 ne demande que la saturation ; `LevelRef::entities_in`
rend une boîte AABB, donc le n° 32 demande le rayon, pas le scan entier. Les quatre verdicts sont
`partiel` : la primitive proche existe, mais s'arrête avant le service attendu.
