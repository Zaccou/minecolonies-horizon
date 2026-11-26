# Ce que le port de MineColonies réclame à Horizon — la liste dédupliquée

Mesure de périmètre, **23/11/2026 20:00 UTC**, sur ce dépôt seul (celle du brief) :

```
ls src/*/MANQUANT.md | wc -l        # 145
cat src/*/MANQUANT.md | wc -l       # 23 268
grep -c '^## ' src/*/MANQUANT.md    # 1 325 sections (1 179 hors préambules)
```

**Re-mesure en fin de passe, 23:40 UTC : 147 fichiers, 23 659 lignes.** Deux modules
(`misc_behaviour`, `research_unlocks`) ont été écrits par d'autres agents pendant que je lisais.
Les deux sont pris en compte dans les tableaux (§4 : ils ajoutent sept mentions de module, et
**aucune ligne nouvelle** — leurs manques tombent dans des familles déjà ouvertes), mais les
chiffres de périmètre restent ceux du brief pour que la comparaison soit possible.

Les fichiers ont été lus **par leur titre de section et le premier paragraphe**, pas
recopiés : 1 179 sections classées à la main dans 59 familles, puis **chaque famille vérifiée
contre le SDK épinglé** (`.horizon/sdk/api/crates/`, `surface.json`). C'est la vérification qui
change le résultat, et pas la lecture.

> **À ne pas confondre avec ce qui existe déjà à la racine du dépôt.**
> `MANQUANTS.md` (67 l.) parle des **recettes** — items et tags qu'une recette nomme et que le
> pack ne livre pas ; `INVENTAIRE_MANQUES.md` (373 l.) compte les **ids de blocs et d'items**
> Java absents du contenu (8 blocs, 77 items). Les deux sont du **contenu à écrire**. Ce fichier-ci
> parle d'**API** : ce qu'un mod ne peut pas *faire* parce qu'Horizon ne le lui donne pas. Un id
> manquant ne demande rien à Horizon ; un hook manquant, si.
> `DEMANDE_API_RAIDER.md` et `DEMANDE_API_SKELETON_DROWNED.md` sont deux brouillons d'issue
> existants : ils sont **repris** ici (respectivement en « réfuté » et en C1) au lieu d'être
> recopiés à part.

---

## 1. Le résultat en six lignes

| | nombre |
| --- | ---: |
| fichiers `MANQUANT.md` | **145** |
| lignes | **23 268** |
| sections (`## `) | **1 179** |
| **manques distincts encore ouverts** | **48** |
| **manques réfutés — déjà dans le SDK** | **11** |
| familles qui ne demandent rien à Horizon (dette du port, contenu, configuration) | **reste des 1 179** |

Les 48 manques ouverts se répartissent en **8 surfaces** : hooks (11), opérations d'hôte (14),
types de wire (5), écrans et modèles client (5), contenu et données (5), attachements et sauvegarde
(2), pathfinding (4), registres et dispatch (2).

**Le chiffre qui décide de la suite est 48**, pas 23 268 : la même demande revient en moyenne
**5 fois** (241 mentions de module pour 48 manques — colonne `n` ; 9 modules pour le tirage aléatoire,
8 pour la marche, 9 pour le `FriendlyByteBuf`, 11 pour la liste d'écran, 8 pour le nom d'un
joueur, 6 pour l'accélération d'une entité de bloc). Le détail des fusions est dans
`FUSION.md`.

**Et le second chiffre compte autant : 11 familles sont déjà servies par le SDK.** Elles
représentent 45 sections écrites contre des manques qui n'existent plus dans le build épinglé, et
**42 modules sur 147** en portent au moins une. La preuve, fonction par fonction, est au §3.
C'est le résultat le moins attendu du passage : le SDK a beaucoup plus que ce que 23 000 lignes
de `MANQUANT.md` supposent, et une partie des fichiers a été écrite contre un build plus ancien.

---

## 2. La vérification, d'abord

Chaque famille porte un **verdict** parmi trois :

- **absent** — rien dans le SDK épinglé ne rend le service ; le manque est réel et chiffrable ;
- **partiel** — la primitive existe mais s'arrête avant ce que le module en attend (moitié
  lecture seule, contexte trop pauvre, pas de variante par dimension…) ; la ligne dit où elle
  s'arrête ;
- **déjà là** — la primitive existe sous un autre nom que celui que le module avait deviné.
  Le module n'est pas fautif : la plupart de ces fichiers datent du 17-18/11 et le SDK a bougé
  depuis, ou la primitive ne porte pas le nom Java.

La vérification a porté sur une quarantaine de primitives, chacune citée avec son fichier et sa ligne.
Les six lectures qui ont le plus changé la liste :

| Le module croyait | Ce que le SDK a | Où |
| --- | --- | --- |
| « aucune source aléatoire » (6 modules) | `LevelRef::with_random`, `Host::level_random -> Option<LegacyRandom>` | `host/levels.rs:622-633`, `:1572` |
| « écrire ou casser un bloc : aucune API » | `level_set_block(…, flags: BlockUpdateFlags)`, `level_remove_block`, `level_destroy_block(drop, tool) -> Option<Vec<ItemStack>>` | `host/levels.rs:954`, `:965`, `:995` |
| « accélérer un four : le tick de l'entité de bloc » (6 sections) | `level_block_tick` fait tourner le tick programmé du bloc, avec ses tirages | `host/levels.rs:1051` |
| « le SDK n'a pas de tags d'items » (4 sections) | `Tags::is_in_tag(ItemKey, TagKey)`, `Tags::items(TagKey)` | `world/tags.rs:36`, `:45` |
| « un mod ne peut pas nommer un bloc » | `block_key_id(BlockKey) -> String`, `item_key_id` | `host/keys.rs:106`, `:110` |
| « pas de `FakePlayer`, pas de profil de joueur » | `fake_player(level, uuid, name)`, `profile_by_uuid`, `profile_by_name` | `host/players.rs:26`, `:105`, `:114` |

Et trois écrans, que le port croyait impossibles et que `DrawContext` couvre déjà : le texte
coupé (`text_split`, `client_text.rs:48`), le dégradé (`fill_gradient`, `draw.rs:52`), l'icône
d'objet (`item_stack`, `draw.rs:78`), plus l'échelle (`draw.rs:231`), le sprite (`:60`), le
découpage (`push_clip`, `:145`) et la molette (`hooks/screen_mouse_scrolled_pre.rs`).

---

## 3. Les 11 familles réfutées — déjà dans le SDK

Chacune portait au moins deux sections. **Aucune ne doit entrer dans l'issue amont.**

| # | Ce que les modules réclamaient | Ce qui existe, et depuis où | Modules qui l'ont écrit |
| --- | --- | --- | --- |
| D1 | Un tirage aléatoire `worker.getRandom()` | `Host::level_random(level) -> Option<LegacyRandom>` (`host/levels.rs:633`) et `LevelRef::with_random` (`:622-631`), qui « stores the stream » ; `legacy_random` est réexporté en `exports/horizon_core.rs` | `ai` §1 (`ai:13`), `ai_work_04` §2, `ai_work_08` §6, `entity_ai` §7, `data_listeners` §3, `visitors` §8, `loops` §1, `tile_entities` §1, `ai_work_12` §6 ; déjà corrigé par `ai_gather` §5 (« ce qui n'est plus exact ») et `ai_work_06` §7 (« par conception ») |
| D2 | Écrire / casser un bloc | `level_set_block` + `BlockUpdateFlags` (`levels.rs:954`), `level_remove_block` (`:965`), `level_destroy_block(drop, tool) -> Option<Vec<ItemStack>>` (`:995-1001`), `edit_blocks` en lot (`world_edit.rs:17`) | `ai` §2, `ai_build` §3, `ai_work_05` §5, `ai_work_07` §6, `ai_work_08` §5, `colony_world` §1-3, `entity_mobs_behaviour` M-C, `entity_ai` §6, `pathfinding` §3 ; déjà démenti par `ai_work_04` §5 (« et pourquoi ce ne sont pas des manques ») |
| D3 | Accélérer une entité de bloc (`barrel.tick()`, `FurnaceBlockEntity.serverTick`) | `level_block_tick(level, pos)` : « Run the block at `pos`'s scheduled tick now … with the same random draws and level events » (`levels.rs:1046-1051`) | `ai` §4, `ai_work_02` §2, `ai_work_03` §3, `ai_work_04` §3, `tile_entities` §1, `loops` §1 |
| D4 | Tags d'items | `Tags::is_in_tag(ItemKey, TagKey)` (`world/tags.rs:36`), `Tags::items(TagKey) -> Option<Vec<ItemKey>>` (`:45`) ; `block_in_tag` (`host/tags.rs:21`), `entity_type_in_tag` (`host/items.rs:51`) | `blueprint_iterators` §1, `crafter_recipes` §2, `items` §5, `research` §6, `ai_gather` §2, `manager_04` §1 |
| D5 | Nom d'un `BlockKey` / `item_key(&str)` | `block_key_id(BlockKey) -> String` (`keys.rs:106`), `item_key_id` (`:110`), `entity_type_key_id` (`:130`) ; `block_key(&str)` (`:22`) | `hook_placed` §3, `wire_click` §5, `research_api` §3, `compat_mods` §2§5 |
| D6 | `FakePlayer` pour agir au nom d'un joueur | `fake_player(level, uuid, name) -> Option<PlayerRef>` (`players.rs:26`) | `compat_mods` §4, `permissions_api` §6 |
| D7 | Nom / profil d'un joueur (owner, membres, annuaire) | `profile_by_uuid` (`players.rs:105`), `profile_by_name` (`:114`), `player(uuid) -> Option<PlayerRef>` (`:18`) | `permissions_api` §4, `colony` §10, `commands` §3, `persistence` §3, `manager_01` §4, `quests` §2 |
| D8 | Un widget de texte qui coupe, une mesure, une échelle | `client_text::text_split(Text, width)` (`client_text.rs:48`, = `Font.split`), `text_width(Text) -> i32` (`:39`), `DrawContext::scale` (`draw.rs:231`), `text_width(&str)` (`:96`) | `widgets` §1§3§5, `client_gui` §3, `ui_window_04` §1, `ui_window_13` §6 |
| D9 | Un dégradé / un sprite de bouton / une icône d'objet | `fill_gradient` (`draw.rs:52`), `sprite` (`:60`), `tiled_sprite` (`:177`), `gui_nine_slice` (`:87`), `item_stack` (`:78`), `gui_draw_item_with` (`:182`) | `widgets` §2§6§8, `ui_window_04` §1, `ui_window_09` §1, `ui_window_13` §7, `visitors` §2 |
| D10 | Une configuration serveur à lire | `setting(mod_id, key)` / `set_setting` (`host/config.rs:32`, `:38`) : un mod tient ses propres clés, ce que `getConfig()` demande en Java ; le fichier de config de MineColonies est **sa** donnée, pas une API du moteur | `api_impl` M-2, `blueprint_iterators` §5, `entity_pathfinding` §9, `research` §5, `research_api` §5, `colony_commands` §5, `visitors` §10, `ui_window_17` §3 |
| D11 | Un **type de recette maison qui s'apparie** (`minecolonies:zero_waste`, `minecolonies:composting`) | `register_crafting_recipe_serializer(name, kind)` enregistre sous `"minecraft:crafting"` (`parts/crafting_recipes.rs:162-168`) — exactement ce que `installed_crafting_recipe` exige (`:186`) — et le `CraftingRecipeKind` fourni porte `matches`/`assemble`/`remaining_items` (`:120-141`). `register_raw_recipe_serializer` (`parts/recipe_serializers.rs:67`) est l'entrée **lecture seule**, documentée « never matches it » (`:13`, `matches → false` `:33-36`). Conséquence : `zero_waste` se porte avec un `CraftingRecipeKind` dont `remaining_items` rend des piles vides, comme `ZeroWasteRecipe.java:52-59` | `crafting` §2 (`crafting:57`), `recipes_content` §1 et §2, `recipes_custom` §1 |

**Le brouillon `DEMANDE_API_RAIDER.md` est une abstention, pas une demande, et la mesure le
confirme.** Ses deux manques (M-11 « écrire l'arme dans la main », M-19 « tirer la table de butin »)
sont servis : `UnspawnedMobEdits::set_equipment` (`entity/unspawned_mob.rs:56`),
`living_set_equipment` (`host/living.rs:533`), `unspawned_mob_equipment` (`host/mobs.rs:213`),
`level_roll_loot` (`host/levels.rs:1181`). Ce qui manquait était le **faux hôte du port**
(`src/harness/host.rs`) : la demande est donc à retirer, pas à publier. Le fichier garde sa valeur
de preuve et n'est pas recopié ici.

**Une réfutation à moitié, qui reste donc dans le tableau :**

- **la marche** (à côté de D2, mais pas D2) : `mob_move_to`, `mob_move_to_path`, `mob_stop`,
  `mob_set_navigation_speed` existent (`host/mobs.rs:312`, `:338`, `:348`, `:356`) — un citoyen
  **peut** recevoir un ordre de déplacement. Ce qui n'existe pas, c'est de *calculer* le chemin
  (P1, P2, P4) : le moteur planifie. Les 8 modules qui écrivent « aucune API de déplacement »
  (`ai_build` §4, `ai_work_03` §7, `ai_work_05` §1, `ai_work_08` §5, `entity_ai` §1,
  `entity_mobs_behaviour` M-D, `ai_work_11` §1, `ai_work_01` §5) demandent donc en réalité
  « un ordre de marche obéi », qui existe, **ou** « un pathfinder », qui est P1-P4.


---

## 4. Les 48 manques ouverts, par surface

Colonnes : **besoin** (une ligne), **verdict**, **modules** (un `fichier:ligne` par module qui le
demande — la liste est exhaustive, elle sert de compte), **ce que ça bloque chez un vrai mod**,
et **n** = nombre de modules. Le `fichier:ligne` pointe la section du `MANQUANT.md` du module.

### 4.1 Hooks — 11

| # | Besoin | Verdict | Modules (exemplaire) | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| H1 | Un moment « on attache une capacité » sur un chunk et sur un level (`AttachCapabilitiesEvent`) | absent : `AttachmentType` accepte `Chunk(ChunkRef)`/`Level(LevelRef)` (`entity/attachment_holder.rs:15-26`) mais rien n'annonce la construction | `game_events:13`, `colony_commands:10`, `colony_world:79`, `manager:90`, `util:58`, `network_messages:47`, `entity_mobs:483` | la revendication de chunk de la colonie ne peut pas exister **avant** le chargement ; `Storage.writeNBT` de Java écrit différemment selon un drapeau de dimension qu'un `AttachmentType` n'a pas | 7 |
| H2 | Un tick qui nomme **une** entité d'une famille vanilla (le citoyen) | partiel : `general_entity_tick` existe mais **seulement pour les types généraux** — « a part attached to `minecraft:zombie` hears no tick » (`hooks/general_entity_tick.rs`, doc) ; `entity_tick_pre` est global | `entity:7`, `ai_work_03:7`, `wire_tick:138`, `visitors:8`, `ai_work_11:10` | l'IA d'un citoyen ne peut pas être appelée « à son tour » ; 127 états de Java attendent un tick par citoyen, pas un tick par entité du monde | 5 |
| H3 | Un hook « la colonie X tique », et le tick lent | absent : `server_tick` est global et sans niveau (`hooks/server_tick.rs:6-18`) | `wire_tick:62`, `wire_tick:111` | les 13 appels de `Colony.worldTickSlow` (`Colony.java:486-516`) tournent à la main, sans horloge de colonie | 1 |
| H4 | Le tick d'une entité de bloc qui porte **position et type** dans le slot natif | partiel : `block_entity_tick` existe (`hooks/block_entity_tick.rs:7-30`) mais le slot de `src/loops/hut_tick.rs:15-24` ne garde qu'un compteur | `blocks:40`, `wire_tick:100`, `loops:75` | le tonneau, la ruche et le panneau ne peuvent pas se ticker eux-mêmes ; le port ne garde qu'un compte de ticks | 3 |
| H5 | Le franchissement de chunk par une entité (`onEnteringChunkEntity`) | absent : `chunk_load`/`chunk_unload` sont par chunk, pas par entité | `game_events:97`, `entity_mobs:483` | un garde qui entre dans le chunk d'une **autre** colonie n'est pas ajouté à ses attaquants | 2 |
| H6 | Un bus d'événements : identité par événement, priorité, veto, abonnement pendant la publication | absent | `events:13`, `events:34`, `events:83`, `building_events_api:114`, `manager:177`, `manager_04:167`, `graves:56`, `colony_modules:103` | un auditeur ne peut ni dédupliquer deux réceptions du même événement, ni refuser une suppression, ni s'abonner depuis un handler | 6 |
| H7 | Des événements qui portent les objets vivants (`IBuilding`, `IColony`, `ICitizenData`) | absent | `events:83`, `building_events_api:34`, `:72`, `:56` | « un bâtiment a été retiré » arrive sans le bâtiment : l'auditeur ne peut pas lire son niveau ni ses modules | 2 |
| H8 | Un contexte de hook qui donne le monde et l'entité | partiel : `farmland_trample` est déclaré `context = "loop"` et ne reçoit ni monde ni entité (`hooks/farmland_trample.rs:9-17`) | `game_events:35`, `game_events:52` | la recherche `SOFT_SHOES` ne peut pas empêcher un fermier de piétiner : la règle a besoin du métier **et** de la force d'un effet | 1 |
| H9 | Les hooks client de rendu : overlay en espace monde, renderer d'entité de bloc, couche de rendu, décoration d'item, rejointe d'entité | absent | `game_events:150`, `:170`, `manager_01:69`, `render:11`, `client_model:75`, `model_registry:107`, `compat_journeymap:40`, `misc_behaviour:109` | ni la bordure de colonie, ni les 7 renderers de block entity, ni le `cutout` des cultures ne peuvent être posés par un mod | 7 |
| H10 | Qu'un fichier d'avancement puisse nommer un **trigger de mod**, et le déclencher | partiel : le déclenchement **existe** — `player_trigger_criterion(player, trigger, test: Arc<dyn CriterionTest>)` (`host/players.rs:974-977`) évalue les prédicats du joueur, accorde et affiche ; il manque de savoir si un fichier `data/<mod>/advancement/` nommant `mymod:trigger` est **chargé** (aucune API d'enregistrement : `host/advancements.rs:12` ne lit que `advancement(id)`) | `advancements_api:9`, `:31`, `:153`, `network_messages:112`, `workorders_core:105`, `ui_window_04:97` | les 16 triggers de `AdvancementTriggers.java:47-65` ont un chemin de déclenchement ; ce qui reste à prouver est que le **fichier** se charge, sinon les 80+ JSON d'avancement sont inertes | 4 |
| H11 | Un envoi par joueur au moment de la synchronisation du data-pack | absent | `game_events:163`, `game_events:178` | les cinq messages de `DataPackSyncEventHandler.java:66-74` n'ont pas de moment pour partir | 1 |

### 4.2 Opérations d'hôte — 14

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| O1 | **Poser un document de structure** (blocs + block entities + entités + voisins + chunks) | absent : `structure_template` rend un **instantané** en lecture seule (`world_edit.rs:97-104`), il ne pose rien | `colony_world:6`, `blueprint:41`, `manager_05:62`, `workorders_core:9`, `ui_window_02:9`, `ui_window_07:79`, `misc_behaviour:163` | un camp de raid, une épave, un avant-poste de expédition ou un aperçu de blueprint ne peuvent pas entrer dans le monde d'un coup | 7 |
| O2 | Tourner / mirroir un blueprint **avant** de le poser | absent : poser est possible par bloc, tourner ne l'est pas | `blueprint:106`, `structures:170`, `workorders_view:6` | une hutte « facing: east » demande la structure tournée ; Java la tourne lui-même (`Blueprint.java:628-770`) | 3 |
| O3 | **Mettre en file** un tick de bloc ou de fluide (`scheduleTick`) | absent : `level_block_tick` **exécute** (`levels.rs:1051`), rien ne programme ; la doc de `:1047` cite un `schedule_block_tick` qui n'a pas de déclaration dans `host/` | `placement:70` | l'eau d'un blueprint posé ne s'écoule jamais : `DimensionFluidHandler.java:82` programme un tick que le SDK n'a pas | 1 |
| O4 | L'état d'un bloc après une pose qui dépend du voisinage, et « le monde porte-t-il déjà cet état ? » | partiel : `state_outline`, `block_state_*` existent ; la re-dérivation (`updateShape`) et le prédicat de `iterateWithCondition:109` n'ont pas d'appel | `placement:8`, `plantation_specific:7`, `ai_build:191`, `blueprint_iterators:124` | murs, barrières, barreaux et piliers se posent dans le mauvais état ; une culture posée sur du sable ne casse pas | 4 |
| O5 | L'état **typé** d'une entité de bloc (four : `isLit`, `CookTime` ; alambic : `BrewTime` ; panneau : `SignText` ; ruche ; tombe) | partiel : `block_entity_data` rend un `Compound` opaque, `block_entity_item_slot`/`set_item_slot` existent (`block_entities.rs:58`, `:88`) ; aucun accesseur par classe | `ai_work_01:53`, `ai_work_02:34`, `ai_work_03:19`, `ai_work_07:82`, `ai_work_08:30`, `entity_ai:67`, `tile_entities:179`, `wire_tick:138`, `graves:26` | l'alchimiste ne sait pas si son alambic distille ; le garde ne peut pas lire les lignes d'une tombe nominative | 9 |
| O6 | L'aspect d'une entité : écrire sa pose, changer son type, sa hauteur de marche, les données de monture | partiel : `entity_pose` lit (`entities.rs:550`), `entity_start_riding`/`stop_riding` écrivent (`:888`, `:894`) ; pas d'écriture de pose, pas de `convertTo`, pas de `setMaxUpStep`, pas de `Variant`/`Temper`/`OwnerUUID` | `cavalry:38`, `:65`, `:174`, `:197`, `ai_work_05:29`, `ai_work_06:113`, `entity_ai:15`, `navigation:48`, `misc_behaviour:11` | ni l'assise d'un cheval de cavalerie, ni le sommeil d'un citoyen (`Pose.SLEEPING`), ni la conversion d'un cheval vanilla en cheval du mod | 7 |
| O7 | Les tags d'un **type de dégât**, et deux questions d'effet | absent : `entity_invulnerable_to_damage(entity, damage_type)` (`entities.rs:221`) et `entity_hurt` (`:693`) prennent un nom, mais rien ne dit si ce type est dans `IS_EXPLOSION`/`IS_PROJECTILE` | `cavalry:138`, `compat_mods:134`, `entity_other:13`, `:37`, `:60`, `citizens:56`, `entity_ai:125` | un cheval immunisé aux explosions ne peut pas l'être ; une potion de druide ne sait pas si elle est instantanée | 5 |
| O8 | Un message qui **choisit ses destinataires** (managers, joueurs importants, clients qui suivent une entité) | partiel : `chat_line(Text)`, `send_chat`, `player_send_packet`, `player_send_payload` existent (`host/network.rs:44`, `:53`, `:19`, `payloads.rs:14`) ; aucun sélecteur | `combat_threat:67`, `manager_04:76`, `:118`, `manager_06:11`, `ai_work_03:75`, `ai_work_04:84`, `ai_work_08:77`, `citizen_handlers:145`, `manager_01:69`, `visitors:30`, `misc_behaviour:76` | « la colonie est attaquée » ne peut pas aller aux managers seulement ; une particule ne peut pas suivre un citoyen pour un client | 10 |
| O9 | Statistiques de joueur, horloge murale, accès disque | absent (et pour le disque : par conception, un mod wasm n'a pas de `std::fs`) | `commands_general:13`, `:24`, `:43`, `colony_commands:49`, `:69`, `persistence:79`, `wire_persistence:101`, `manager:135`, `registries:75`, `game_events:163` | `resetsupplies` ne peut pas remettre une statistique à zéro ; Halloween lit `LocalDateTime.now()` ; `/colony export` n'a pas de fichier | 8 |
| O10 | L'union des conteneurs d'un bâtiment (la hutte **et** tous ses racks) comme un seul inventaire | partiel : `container_size`/`container_stack`/`container_insert`/`container_extract` prennent un `BlockSide` (`items.rs:233-276`, `:410-433`) | `colony_buildings:10`, `util_api:14`, `buildings_core:94`, `tile_entities:179`, `ui_window_03:55` | 142 méthodes de `InventoryUtils` qui lisent « le bâtiment » n'ont pas d'objet ; l'écran « tout l'inventaire » ne peut pas sommer les racks | 5 |
| O11 | L'identité d'une pile : nom traduit, dégâts/composants, nutrition, palier d'outil | partiel : `hover_name` (`items.rs:151`), `item_default_component` (`:30`), `item_resource_*` (`:172-233`) ; pas de nutrition, pas de `TierSortingRegistry`, pas de hachage de composants | `building_utils:30`, `:46`, `:63`, `ai_build:108`, `crafting_api:18`, `:56`, `recipe_utils:159`, `research_api:189`, `tile_entities:179`, `visitors:30` | deux pioches d'usure différente comptent pour une ; le tri du constructeur compare des ids au lieu de noms ; la taverne ne sait pas nourrir | 9 |
| O12 | L'attribut d'un type de mob **déclaré par un mod** (`minecraft:...` neuf) | absent : `living_set_attribute_base` pose une valeur sur une entité (`living.rs:521`), `unspawned_mob_attribute_base` sur un non-spawné (`mobs.rs:221`), mais rien n'enregistre un attribut neuf | `entity_mobs:277`, `camps:81` | `minecolonies:mc_mob_damage` n'existe pas : les 36 raiders frappent avec les dégâts du zombie | 2 |
| O13 | Un index des colonies du monde (quelle colonie possède ce chunk / cette position) | absent : `crate::colony` porte **une** colonie, `src/wiring.rs:32-37` le dit | `wire_founding:6`, `wire_commands:27`, `loops:14`, `tile_entities:19`, `manager:10`, `colony_world:79`, `manager_04:102`, `interaction_registry:85`, `research_unlocks:30` | fonder une colonie ne peut pas refuser « trop près d'une autre » ; un panneau ne trouve pas la colonie de son chunk | 9 |
| O14 | `edit_blocks` avec des drapeaux, et le résultat par position | partiel : `edit_blocks(dimension, &BlockEdit) -> Result<u64, String>` (`world_edit.rs:17`) ; pas de `BlockUpdateFlags`, pas de liste des positions refusées | `colony_world:30`, `:57`, `:68` | un chantier ne peut pas savoir quelles positions n'ont pas été écrites, donc il se marque fini à tort | 1 |

### 4.3 Types de wire — 5

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| W1 | Un codec `Compound → PayloadBytes` et retour | partiel : `PayloadBytes(Vec<u8>)` est nu (`payload.rs:18`), `player_send_payload`/`send_payload_to_server` prennent des octets (`payloads.rs:14`, `:31`) ; rien ne convertit un `Compound` | `channel:16` | le canal est écrit et mort : `route::Envelope` (un compound) ne devient jamais un corps de paquet | 1 |
| W2 | Les distributeurs d'envoi (dimension, tous, entité suivie, chunk) | partiel : `player_send_packet`, `player_send_payload` sont **par joueur** ; le mod doit retrouver la liste lui-même | `channel:57`, `manager_07:48`, `network:127`, `network_messages:197`, `game_events:163` | les 9 façons d'envoyer de `NetworkChannel.java:315-426` n'ont pas d'équivalent ; `sendToTrackingEntity` demande au mod de recalculer qui suit qui | 5 |
| W3 | L'encodage d'un id de registre sur le fil, et la stabilité de son indice | absent | `manager_02:66`, `network:46`, `items_scrolls:30`, `:57` | un paquet qui écrit un indice de registre forge ne se relit pas : deux mods peuvent décaler les indices | 3 |
| W4 | Découper une charge utile trop grosse et la recoller | absent | `network_messages:90` | `SplitPacketMessage` (943 718 octets, `NetworkChannel.java:461-462`) n'a pas de pendant : un message de plus d'un mégaoctet ne part pas | 1 |
| W5 | Un curseur de tampon typé (`FriendlyByteBuf` : `writeUtf`, `writeUUID`, `writeBlockPos`) | partiel : `Tag` et `Text` sont `Wire`, mais aucun tampon à curseur n'est exposé aux mods | `graves:9`, `job_views:70`, `moduleviews:7`, `workorders_view:54`, `requestsystem_location:82`, `rs_factory:6`, `manager_07:157`, `settings_factories:79`, `network:127` | les 35 `*ModuleView.serializeToView` et les six `*JobView.deserialize` ne peuvent pas être écrits champ par champ | 9 |

### 4.4 Écrans, menus et modèles client — 5

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| S1 | Une liste défilante avec ses lignes, son pouce et son clic | partiel : les briques existent (`push_clip` `draw.rs:145`, `screen_mouse_scrolled_pre`, `text_split`), mais `Widgets` ne connaît que `add_button` et `add_text_field` (`client/widgets.rs:316`, `:322`) — pas de focus, pas de sélection, pas de ligne | `ui:9`, `client_gui:25`, `ui_window_05:9`, `ui_window_09:12`, `ui_window_11:112`, `ui_window_12:136`, `ui_window_13:9`, `ui_window_14:10`, `ui_window_15:131`, `widgets:46`, `workorders_view:6` | les 15 fenêtres de module, la page citoyens de l'hôtel de ville et les 3 pages du journal de quêtes n'ont pas de liste : 10 `ScrollingList` de Java | 11 |
| S2 | Une grille de cases pour un conteneur, et sa barre d'onglets | partiel : `open_menu`, `menu_slot`, `menu_slot_boxes`, `menu_slot_kinds` existent (`menus.rs:20`, `:93`, `:130`, `:141`) ; le conteneur du **mod** ne se déclare pas au-delà de `slots: 1..256` (`content.rs`, kind `menu`) | `ui:31`, `ui_window_08:9`, `ui_window_10:8`, `client_gui:9` (dernier : le Java de `ContainerField` n'est pas dans le checkout — limite du port, pas du SDK) | les 3 écrans de conteneur (alambic, inventaire de bâtiment, rack 27→108 cases) ne peuvent pas décrire leur grille ni leurs textures | 4 |
| S3 | Un identifiant d'écran connu du SDK, et un effet « ouvrir cet écran » | absent (l'ouverture existe : `ClientHost::mod_screen_open`) | `ui:31`, `ui_window_05:61`, `ui_window_06:25`, `ui_window_11:124`, `ui_window_17:7` | la table métier → écran et les 16 `Effect::Opens` reposent sur des chaînes du port ; un écran ne peut pas en rouvrir un autre | 5 |
| S4 | Une table de langue : « cette clé existe-t-elle ? », un nom traduit | partiel : `text_string(Text)` résout côté client (`client_text.rs:17`), mais il n'y a pas de `I18n.exists` ni de nom d'item traduit côté serveur | `ui_window_04:26`, `ui_window_09:64`, `ui_window_10:65`, `ui_window_17:130`, `requestable_api:72`, `research_api:114`, `:203`, `commands:128`, `building_utils:30`, `misc_behaviour:195`, `rs_management:25`, `recipe_utils:182` | les pages de guide comptent leurs pages par `I18n.exists` ; un coût de recherche s'affiche `minecolonies:ancienttome` au lieu de son nom | 12 |
| S5 | La surface de modèle client : `ModelData` par pile, visibilité d'une couche, nom d'un `ModelPart`, `attack_time`, `setupAnim` | absent | `client_model:12`, `:42`, `:59`, `:95`, `client_models:13`, `:98`, `:140`, `raider_models:12`, `:40`, `render:11`, `model_registry:93` | l'étagère ne retexture pas son modèle selon son contenu ; les 9 modèles de raider ne cachent pas leur chapeau ; l'attaque n'a pas de champ (`LivingRenderState`, `entity_renderers.rs:38-71`) | 11 |

### 4.5 Contenu et données — 5 (C4 réfuté, voir §3 D11)

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| C1 | Deux templates d'entité de plus : `minecraft:skeleton`, `minecraft:drowned` | absent : `ENTITY_TEMPLATES` en a **7** (`horizon-mod-package/src/content.rs:728-736`), refus à `:1358` | `entity_mobs:158`, `camps:55`, `entity_mobs_api:11` + **`DEMANDE_API_SKELETON_DROWNED.md`** (déjà rédigé) | 22 des 36 raiders sont déclarés zombies : 14 archers ne tirent pas de flèche, 6 noyés ne nagent pas | 3 |
| C2 | La **boîte** et la **catégorie** d'un type de mob déclaré | absent, et c'est le résidu le plus net du fichier : la voie *générale* porte déjà `width`/`height` (`parts/entity_types.rs:66-71`, défaut 0,6 × 1,8), mais sa catégorie n'a qu'un variant, `Misc` (`:38-45`, « never gains natural spawning policy ») ; la voie *contenu* (`content/entity_type.rs:11-41`, `deny_unknown_fields` à `:10`) n'a **ni** boîte **ni** catégorie **ni** butin **ni** exp | `entity_mobs_api:11`, `:44`, `:82`, `:106`, `camps:55` | un raider garde la boîte de son template et reste `Misc` : aucune politique d'apparition, aucun plafond de monstres, et `getAllMonsters()` d'un autre mod ne le voit pas (les butins et l'exp, eux, ont des hooks : `hooks/living_drops.rs`, `hooks/living_experience_drop.rs`) | 2 |
| C3 | Une table de butin déclarable | absent | `entity_mobs_api:82`, `manager_09:104`, `crafting_api:115`, `generation:58`, `research_unlocks:111` | les 18 tables de `DefaultEntityLootProvider.java:44-176` ne peuvent pas être écrites ; une recette « loot » sans sortie primaire n'a pas de sens | 5 |
| C5 | Déclarer un enchantement | absent | `items:120`, `compatibility:145`, `generation:8` | `minecolonies:raider_damage_enchant` n'existe pas : les 5 niveaux de l'enchanter ne s'appliquent à rien | 3 |
| C6 | Une propriété d'état de bloc **entière** (`IntegerProperty`) | absent : `StateProperty` n'a que `Boolean` et `Enum` (`content.rs:358-371`) | `blocks:58` | les 15 cultures ne peuvent pas déclarer `age 0..6` comme Java ; un enum à 7 valeurs le contourne, au prix de 7 noms | 1 |

### 4.6 Attachements et sauvegarde — 2

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| A1 | Le compound d'un objet de requête (demandable, interaction, maladie, bonheur) en un seul endroit | partiel : `AttachmentStore` et `Compound` existent ; les sept classes Java ont **deux** codecs chacune et le port n'a ni l'un ni l'autre | `entity:43`, `requestable_api:6`, `citizen_handlers:83`, `jobs:7`, `misc_api:12`, `graves:26` | une requête ne se sauve pas ; l'humeur et la maladie d'un citoyen ne survivent pas au rechargement | 6 |
| A2 | Écrire un fichier (sauvegarde de colonie, backup, export, scan) | absent **par conception** : un mod wasm n'a pas de `std::fs` ; c'est une décision d'orchestrateur, pas une demande à Horizon | `persistence:79`, `manager:135`, `colony_commands:69`, `wire_persistence:101`, `commands_general:13`, `network_messages:197`, `util:260`, `commands:71` | pas de `colonies.dat`, pas de `colony<id>.dat.deleted`, pas d'export `/colony export` : la colonie ne vit que dans le compound d'un block entity | 8 |

### 4.7 Pathfinding — 4

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| P1 | Un **job de chemin** exécutable : `Future`, `recalc`, recherche imbriquée, gestionnaire de blocage | absent : le SDK donne des ordres de déplacement, pas de recherche (`host/mobs.rs:312`, `:338`) | `entity_pathfinding:13`, `:59`, `:179`, `path_results:22`, `pathfinding_api:45`, `manager_04:53`, `pathfinding_proxy:168` | les 14 classes de `pathjobs/` et les 1 387 lignes de `MinecoloniesAdvancedPathNavigate` n'ont pas de moteur ; le joueur ne voit pas le chemin d'un citoyen | 7 |
| P2 | Les 7 prix et les 5 permissions du chemin (`PathingOptions`, `computeCost`) | absent | `entity_pathfinding:59`, `registries:56`, `cavalry:231`, `navigation:23` | un citoyen ne sait pas traverser une porte, payer un rail ou éviter une grotte : les 12 prix de `costs` ne couvrent pas `computeCost` | 4 |
| P3 | Lire le monde en vrac pour un A\* (instantané de chunks, cache de blocs), et la géométrie de départ | absent | `entity_pathfinding:99`, `:121` | recalculer un chemin coûte des milliers de lectures d'hôte une par une | 1 |
| P4 | Les témoins de débogage d'un chemin | absent | `path_results:54`, `navigation:120`, `commands_citizen:86`, `manager_09:47` | `/minecolonies citizens track` écrit une carte que personne ne consomme | 4 |

### 4.8 Registres et dispatch — 2

| # | Besoin | Verdict | Modules | Ce que ça bloque | n |
| --- | --- | --- | --- | --- | ---: |
| R1 | Un registre **vivant** (chercher par id, lister, figer) au lieu d'une table de spécifications | partiel : `block_key`/`item_keys`/`entity_type_keys` lisent (`keys.rs:22`, `:60`, `:65`) ; rien ne permet à un mod d'**ajouter** une ligne à un registre du jeu ni de le geler | `api_impl:62`, `data_listeners:12`, `quests:131`, `research_api:39`, `ui_window_15:131`, `colony:134`, `colony_modules:95`, `buildings_api:9`, `interaction_registry:94`, `research_unlocks:129` | un id inconnu ne peut pas être distingué d'un id d'un autre mod ; un data pack qui renomme échoue en silence | 10 |
| R2 | Faire traverser la frontière wasm à un **objet** et à une **fermeture** (`Mob`, `Predicate<Mob>`, `Function<Mob, …>`, `BlockItem`) | absent | `api_impl:13`, `api_impl:44`, `registries:6`, `colony_modules:7`, `settings_factories:8`, `compat_mods:61` | `IMobAIRegistry` et `IPathNavigateRegistry` demandent une lambda sur une entité vivante ; 40 prédicats d'interaction et 208 lignes d'extensions n'ont pas de forme | 6 |

---

## 5. Ce qui n'est pas une demande à Horizon (et ne doit pas entrer dans l'issue)

Le reste des 1 179 sections. Trois tas, avec un exemple chacun :

1. **Dette interne du port** — un type du port trop étroit, pas une API absente. Ex. le tirage
   déjà disponible mais « assumé comme un fait » (`ai_work_12:136`), `WorldFacts` fermé
   (`ai_gather:13`, `ai_work_06:49`, `ai_work_12:40`, 4 modules), `Machine<S, F>` monomorphe
   (`ai_gather:74`, `ai_work_06:15`, `ai_work_12:15`), `Refusal` à 20 variantes (`ai_work_12:61`),
   les **six** copies d'un lecteur d'entier NBT (`colony:8`, `persistence:182`,
   `wire_persistence:120`, `workorders_core:207`, `research:47`, `manager_02:153`), `wiring::record_in` privé
   (`wire_commands:8`), `src/lib.rs` qui n'enregistre pas les hooks écrits (`channel:80`,
   `commands_general:101`, `wire_persistence:8`, `hook_placed:6`).
2. **Contenu à écrire** — des fichiers `data/`, déjà mesurés par `INVENTAIRE_MANQUES.md` :
   33 `damage_type` de raid (`entity_mobs:47`), 15 de camp (`camps:34`), les 36 `entity_type`,
   18 œufs (`camps:81`), 18 tables de butin, 135 `crafterrecipes/` (`generation:58`).
3. **Décision d'orchestrateur** — où vit la colonie (compound de block entity, `wire_persistence:8`),
   qui écrit les 5 clés d'un block entity de colonie (`wire_persistence:178`), comment un camp
   entre dans le monde (`camps:110`).

---

## 6. Ce que ce fichier ne dit pas

- Il ne compte pas les sections **par famille** : le compteur d'une ligne est le nombre de
  **modules** qui la demandent, chacun avec son `fichier:ligne`, et la liste est exhaustive.
  Un lecteur qui veut le nombre de sections peut relancer `grep` sur les titres cités.
- Les 59 lignes s'appuient sur **329 sections citées nommément** (`module:ligne`, chacune
  vérifiée : la ligne est bien un titre de `## `). Les autres ont été lues et rangées au jugé
  dans les trois tas du §5, **sans citation individuelle** : c'est la limite de ce passage, et
  c'est dit plutôt que maquillé en compte exact. Elles ne changent pas le compte de 48 ; elles
  changeront le compte de *détail* d'une PR.
- Deux familles restent **`a verifier`**, faute d'avoir pu mesurer sans compiler :
  O4 (la re-dérivation de voisinage est-elle couverte par `level_set_block` + `BlockUpdateFlags` ?)
  et S4 (le nom traduit d'un item côté serveur — `hover_name` est un `String`, mais sa langue
  est celle du client appelant).
