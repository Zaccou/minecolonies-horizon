# Les doublons — la même demande sous trois noms

Le dépôt porte 1 179 sections `##` réparties sur 145 `MANQUANT.md`. Une même demande y revient
jusqu'à **19 sections** (le tirage aléatoire), et les modules ne lui donnent presque jamais le même
nom : chacun nomme l'objet **Java** qu'il avait sous la main (`IPathJob`, `IItemHandler`,
`FriendlyByteBuf`, `getRandom()`), jamais la primitive Horizon qui pourrait le remplacer.

C'est la cause mécanique des doublons, et c'est aussi ce qui rend la liste illisible : l'issue
amont ne peut pas demander « `FriendlyByteBuf` » (Horizon n'a pas de Netty) ; elle doit demander
« un tampon à curseur ». Ce fichier fait cette traduction, groupe par groupe.

**Règle de fusion retenue :** une formulation est retenue si **tous** les membres du groupe
l'acceptent sans perdre ce qu'ils demandent. Quand un membre demande *plus* que les autres, le
supplément n'est pas supprimé : il devient une ligne à part (`+`), et il est dit.

Chaque membre est cité `module:ligne`, la ligne étant **le titre de sa section** — donc
vérifiable par `sed -n '<ligne>p' src/<module>/MANQUANT.md`.

---

## 1. `worker.getRandom()` — 19 sections citées, 1 besoin, 3 formulations

| | |
| --- | --- |
| **Formulations rencontrées** | « aucune source aléatoire » (9 sections), « les tirages sont des faits » (5), « l'aléatoire n'est pas rejouable » (2), « le hasard du niveau n'atteint pas le slot » (3) |
| **Formulation retenue** | **Un tirage reproductible, semé et rejouable, que la règle reçoit au lieu de le prendre.** |
| **Verdict SDK** | **déjà là** pour la moitié : `Host::level_random(level) -> Option<LegacyRandom>` (`host/levels.rs:633`), `LevelRef::with_random` (`:622-631`, « stores the stream »), `level_set_random` (`:1572`) |
| **Ce qui reste ouvert** | le tirage **dans un hook en lecture seule** : `finalize_spawn` reçoit `&dyn Host`, `with_random` exige `&mut dyn ServerHost` (`entity_mobs:371`) — c'est le seul membre du groupe qui demande encore quelque chose |

Membres — les 9 qui réclament une API :

- `ai:13` — « Un tirage aléatoire — `worker.getRandom()` » (`AbstractEntityAIBasic.java:1260`)
- `ai_work_04:41` — le cribleur (`EntityAIWorkSifter.java:192`)
- `ai_work_08:116` — le compost (`EntityAIWorkFlorist.java:234`)
- `entity_ai:167` — sommeil, deuil, taverne, vagabondage
- `data_listeners:55` — les visiteurs (`:256`), le coût de recrutement (`:97`)
- `entity_pathfinding:141` — jitter de 0.1 par pas, `PathJobWalkRandomEdge:262`
- `loops:14` — le pas du tonneau (`TileEntityBarrel.java:69`)
- `tile_entities:19` — le même tonneau, autre tranche
- `ai_work_12:136` — cinq tirages (enchanteur, guérisseur, croque-mort)

Les 7 qui ont déjà tranché **contre** le besoin (et qu'il faut citer pour ne pas rouvrir le débat) :

- `ai_gather:139` — « disponibles, mais volontairement des faits … `src/ai/MANQUANT.md` §1 dit
  “aucune source aléatoire”, **ce qui n'est plus exact** » : la correction est déjà écrite
- `ai_work_06:166` — « Aucun tirage aléatoire — par conception, pas par manque »
- `ai_build:181`, `ai_work_01:114`, `ai_work_10:90` — « des faits », assumé
- `entity_mobs_behaviour:90` (`M-E`) — le tirage appartient à `manager_03`, pas au SDK
- `manager_05:76`, `manager_06:151`, `manager_views:26`, `job_views:32` — tirages **côté port**
  (`getRandomBuilding`, `getRandomLeisureSite`, `getRandomCitizen`), aucun appel d'hôte

Les 3 hors sujet, à ne pas fusionner : `building_events_api:14` (identité aléatoire d'un
événement = H6), `colony_commands:214` (uuid du propriétaire abandonné), `worldgen:13`
(`random_spread` d'un `structure_set` = P3).

---

## 2. Accélérer une entité de bloc — 6 sections, 2 formulations, **réfuté**

| | |
| --- | --- |
| **Formulations** | « accélérer un four / un baril » (`barrel.tick()`, `FurnaceBlockEntity.serverTick`, `AbstractEntityAIUsesFurnace.accelerateFurnaces`) |
| **Retenue** | **Faire tourner le tick programmé d'un bloc, N fois, avec ses tirages.** |
| **Verdict** | **déjà là** : `level_block_tick(level, pos)` — « Run the block at `pos`'s scheduled tick now … with the same random draws and level events » (`host/levels.rs:1046-1051`) |

Membres : `ai:77`, `ai_work_02:34`, `ai_work_03:40`, `ai_work_04:62`, `tile_entities:19`,
`loops:14`. **Les six se trompent.** Le port doit appeler `level_block_tick` N fois, pas réclamer
une API. À noter pour l'amont : la doc de `levels.rs:1047` cite un `schedule_block_tick` **qui
n'existe pas** dans `host/` — un commentaire à corriger, pas une API à ajouter.

---

## 3. Écrire dans le monde — 12 sections, 4 besoins distincts

Le groupe est le plus trompeur : « poser/casser un bloc » est **déjà là**, mais quatre autres
demandes se cachent derrière la même phrase.

| Retenue | Verdict | Membres |
| --- | --- | --- |
| Poser / casser / détruire un bloc avec ses drapeaux | **déjà là** : `level_set_block(…, flags)` `levels.rs:954`, `level_remove_block` `:965`, `level_destroy_block(drop, tool)` `:995` | `ai:32`, `ai_build:58`, `ai_work_05:69`, `ai_work_07:166`, `ai_work_08:96`, `colony_world:30` (le `+` : `edit_blocks` sans drapeaux), `entity_mobs_behaviour:34` (M-C), `entity_ai:143` (ouvrir une porte), `pathfinding_proxy` (échelle/pont) |
| **Poser un document de structure entier** (blocs + block entities + entités) | **absent** (O1) | `colony_world:6`, `blueprint:41`, `manager_05:62`, `workorders_core:9`, `ui_window_02:9`, `ui_window_07:79` |
| Que l'état posé se re-dérive du voisinage | **absent** (O4) | `placement:8`, `plantation_specific:7`, `blueprint_iterators:124` |
| **Programmer** un tick (fluide, bloc) | **absent** (O3) | `placement:70` |

Trois modules ont déjà écrit que ce n'était pas un manque et **doivent être cités** en défense :
`ai_work_04:106` (« Les écritures du monde — et pourquoi ce ne sont pas des manques »),
`ai_work_07:166` (« Aucune n'est une API manquante »), `ai_build:222`.

---

## 4. Marcher — 8 sections, 1 besoin, **réfuté**

| | |
| --- | --- |
| **Formulations** | `walkToBuilding`, `walkToSafePos`, `walkToWorkPos`, `walkToRandomPosWithin`, « aucune API de navigation » |
| **Retenue** | **Donner à une entité un ordre de déplacement obéi, et savoir si elle est arrivée.** |
| **Verdict** | **déjà là** : `mob_move_to` (`host/mobs.rs:312`), `mob_move_to_path` (`:338`), `mob_stop` (`:348`), `mob_set_navigation_speed` (`:356`), `mob_wanted_position` (`:97`), `mob_is_done` (`:64`) |

Membres : `ai_build:75`, `ai_work_03:93`, `ai_work_05:11`, `ai_work_08:96`,
`entity_mobs_behaviour:70` (M-D), `navigation` (la marche elle-même), `ai_work_01:69`,
`ai_work_11:10`. **Le vrai manque derrière ce groupe est le §5** : calculer le chemin, pas le
suivre. Séparer les deux est la décision de fusion la plus utile du fichier — 8 modules demandent
« marcher », 1 seul demande « trouver la route ».

---

## 5. Le pathfinder — 15 sections, 3 noms, 1 besoin

| | |
| --- | --- |
| **Formulations** | `IPathJob` (`pathfinding_api:16`), `MinecoloniesAdvancedPathNavigate` (`entity_pathfinding:13`), `PathResult` (`path_results:22`), « les connexions sont décidées, pas marchées » (`manager_04:33`) |
| **Retenue** | **Un job de recherche de chemin que le moteur exécute et dont le mod lit le résultat** — et, à part, les **prix** qu'il facture. |
| **Verdict** | **absent** (P1, P2, P3, P4) |
| **Ce qu'il faut garder** | trois membres demandent trois choses différentes : *exécuter* (`path_results:22`), *suivre nœud par nœud* (`entity_pathfinding:13`), *choisir les prix* (`registries:18`). Fusionner les trois en « un pathfinder » ferait perdre la pause, le `recalc` et les 7 prix |

Membres : `entity_pathfinding:13`, `:179` (`PathJobFindWater` imbriqué), `path_results:22`,
`pathfinding_api:16`, `pathfinding_api:125` (`addToProxyList`), `pathfinding_proxy:168`,
`manager_04:33`, `registries:18`, `registries:38`, `registries:56` (le producteur `DEFAULT`),
`cavalry:231`, `navigation:120` (watchers), `ai_work_10:67`, `registries:66` (`&'static`),
`entity_pathfinding:121` (le cache de monde).

Ne pas fusionner : `client_models:140` (« un `ModelPart` n'a pas de nom, donc une règle est un
chemin ») et `structures:214` (« ni son style ni son chemin ») — le mot « chemin » n'a rien à voir.

---

## 6. Le tampon réseau — 11 sections, 4 noms (Netty, `PayloadBytes`, `Wire`, « codec »)

| | |
| --- | --- |
| **Formulations** | `FriendlyByteBuf` (7), `write_network`/`read_network` (1), « les deux codecs de la maladie » (1), « le codec d'un jeton » (1), « la forme réseau d'une extension » (1) |
| **Retenue** | **Un tampon à curseur** (`writeUtf`, `writeUUID`, `writeBlockPos`, `writeVarInt`) **et** la conversion `Compound ⇄ PayloadBytes`. |
| **Verdict** | **partiel** (W1 + W5) : `PayloadBytes(Vec<u8>)` est nu (`payload.rs:18`) ; `Tag` et `Text` sont `Wire`, mais un `Compound` ne se projette pas dans un `PayloadBytes` en un appel |
| **Le supplément à ne pas perdre** | `manager_02:66` ne demande pas un tampon mais un **indice de registre stable** sur le fil (W3) : c'est une deuxième ligne |

Membres : `channel:16`, `entity:43`, `jobs:7`, `graves:9`, `job_views:70`, `moduleviews:7`,
`workorders_view:54`, `requestsystem_location:82`, `rs_factory` (`IFactory`, deux paires),
`manager_07` (§11, `{NType, Data}`), `settings_factories:86`, `citizen_handlers:83`,
`manager_09:12`, `manager_03:59`, `research_factories:63`, `network:84`.

---

## 7. Une liste dans un écran — 11 sections, 2 noms (`ScrollingList`, « widget de liste »)

| | |
| --- | --- |
| **Retenue** | **Un widget de liste : lignes, sélection, focus, molette, pouce, et le clic sur une ligne.** |
| **Verdict** | **partiel** (S1) : les briques de dessin existent (`push_clip` `draw.rs:145`, `text_split` `client_text.rs:48`, `item_stack` `draw.rs:78`, `screen_mouse_scrolled_pre`), mais `Widgets` n'a que `add_button` et `add_text_field` (`client/widgets.rs:316`, `:322`) : ni focus, ni sélection, ni ligne |
| **Le piège** | 4 des 11 sections ne sont pas un widget mais une **liste de données** (`getAllMonsters`, « liste de joueurs », « liste des items d'un tag ») : ne pas les compter ici |

Membres (widget) : `ui:9`, `client_gui:25`, `workorders_view:6`, `widgets:143`,
`ui_window_05:9`, `ui_window_07:33`, `ui_window_11:55`, `ui_window_12:101`, `ui_window_13:9`,
`ui_window_14:10`, `ui_window_15:115`, `ui_window_16:20` (liste déroulante), `ui_window_09:31`.
Membres (liste de données, à sortir) : `advancements_api:120`, `combat_threat:92`,
`crafter_recipes:29`, `permissions_api:120`, `research:33`, `tile_entities:188`.

---

## 8. Le nom d'un joueur — 8 sections, 1 besoin, **réfuté**

| | |
| --- | --- |
| **Formulations** | `colony.getPermissions().getOwner()`, `{id, name, rank}`, `GameProfile`, `getFilteredPlayers(Rank)`, « l'annuaire des joueurs » |
| **Retenue** | **Résoudre un uuid en profil (nom + propriétés), et un nom en uuid.** |
| **Verdict** | **déjà là** : `profile_by_uuid` (`players.rs:105`), `profile_by_name` (`:114`), `player(uuid) -> PlayerRef` (`:18`) |

Membres : `colony:162`, `permissions_api:56`, `commands:45`, `persistence:41` (§3), 
`manager_01` (§4, la vue de citoyen), `quests:19`, `quests_api:54`, `building_events_api:14`
(le seul qui reste : l'**identité** d'un événement, H6).

---

## 9. Le tick d'une entité — 5 sections, 3 noms

| | |
| --- | --- |
| **Formulations** | `AbstractAISkeleton.tick`, « un tick par citoyen », `entity_tick_pre`, « la colonie X tique » |
| **Retenue** | **Un tick qui nomme une entité précise d'une famille vanilla** (le citoyen), à côté du tick global qui existe. |
| **Verdict** | **partiel** (H2) : `general_entity_tick` existe et nomme une entité — **mais** « a part attached to `minecraft:zombie` hears no tick from this hook » (`hooks/general_entity_tick.rs`, doc), et le ticket amont #6509 est cité comme celui qui unifiera les familles |

Membres : `ai_work_03:7`, `entity:7`, `wire_tick` (§4), `visitors:8` (la taverne ne tique pas),
`ai_work_11:10`.

**Le supplément à séparer :** `wire_tick:111` demande un tick de **colonie** (H3), pas d'entité.
Deux hooks, deux lignes.

---

## 10. La revendication d'un chunk — 9 sections, 5 noms

| | |
| --- | --- |
| **Formulations** | `IColonyTagCapability` (`colony_commands:10`), « la carte des claims » (`loops:50`, `tile_entities:33`), `getColonyByPosFromWorld` (`tile_entities:33`), « claim map » (`entity_mobs:483`), « chunk capability » (`network_messages:68`) |
| **Retenue** | **Une donnée persistée par chunk, écrite avant le chargement, et interrogeable par position.** |
| **Verdict** | **partiel** (H1 + O13) : `AttachmentType` accepte `Chunk(ChunkRef)` et `Level(LevelRef)` (`entity/attachment_holder.rs:15-26`) — donc le stockage existe ; il manque le **moment** d'attache et un **index** par position/dimension |

Membres : `colony_commands:10`, `colony_world:79`, `colony_world:113`, `manager:10`,
`loops:50`, `tile_entities:33`, `entity_mobs:483`, `network_messages:68`, `util:122`,
`interaction_registry:23` (le seul qui demande « ce chunk est-il chargé ? », qui est
`level_entity_ticking`-like : à vérifier, pas un claim).

---

## 11. L'état typé d'une entité de bloc — 9 sections, 6 classes Java

| | |
| --- | --- |
| **Formulations** | `BrewTime`/`isLit` (`ai_work_01:35`), `FurnaceBlockEntity.getItem(RESULT_SLOT)` (`ai_work_03:19`), `TileEntityNamedGrave.getTextLines` (`entity_ai:125`), `BeehiveBlockEntity` (`ai_work_07:82`), `TileEntityCompostedDirt` (`ai_work_08:30`), `SignBlockEntity.setText` (`tile_entities:168`) |
| **Retenue** | **Lire et écrire l'état d'une entité de bloc vanilla par ses champs nommés, pas par un compound opaque.** |
| **Verdict** | **partiel** (O5) : `block_entity_data` rend un `Compound` opaque (`block_entities.rs:58`), les slots passent par `block_entity_item_slot`/`set_item_slot` (`:88`), et un mod qui connaît le schéma vanilla peut lire les clés lui-même — donc **contournable, pas bloquant** |

Membres : `ai_work_01:35`, `ai_work_02:34` (moitié lecture), `ai_work_03:19`, `ai_work_07:82`,
`ai_work_08:30`, `entity_ai:125`, `tile_entities:168`, `wire_tick:126`, `graves:26`,
`loops:50` (le tonneau remet son bloc sur un autre état).

---

## 12. L'inventaire d'un bâtiment — 5 sections, 3 noms

| | |
| --- | --- |
| **Formulations** | `IItemHandler` d'un `IBuilding` (`util_api:14`), `CombinedItemHandler` (`tile_entities:179`), `getContainers()` + `TileEntityRack.getAllContent()` (`ui_window_03:40`), `AbstractBuildingContainer.containerList` (`colony_buildings:10`) |
| **Retenue** | **L'union des conteneurs d'un bâtiment présentée comme un seul inventaire.** |
| **Verdict** | **partiel** (O10) : `container_*` prennent un `BlockSide` (`items.rs:233-276`) — un conteneur à la fois |

Membres : `colony_buildings:10`, `util_api:14`, `buildings_core` (§6), `tile_entities:179`,
`ui_window_03:40`.

---

## 13. L'identité d'une pile — 9 sections, 4 noms

| | |
| --- | --- |
| **Formulations** | `ItemStorage.equals` + `ignoreDamageValue` (`building_utils:46`, `crafting_api:18`), `stack.getDescriptionId() + "-" + hashCode` (`ai_build:108`), `compareItemStacksIgnoreStackSize` (`recipe_utils:137`), `ItemStorage(ignoreDamageValue, ignoreNBT)` (`tile_entities:104`) |
| **Retenue** | **Une clé d'identité de pile : item + composants (dégâts, NBT), et son hachage.** |
| **Verdict** | **partiel** (O11) : `hover_name` (`items.rs:151`), `item_default_component` (`:30`), `item_resource_*` (`:172-233`) ; pas de hash de composants, pas de comparaison canonique |

Membres : `building_utils:46`, `building_utils:63`, `ai_build:108`, `crafting_api:18`,
`crafting_api:39` (`matchNBTExactly`), `recipe_utils:137`, `tile_entities:104`,
`research_api:79`, `building_utils:30` (le **nom** de l'item : S4, pas O11).

---

## 14. Les avancements — 4 sections, 3 formulations

| | |
| --- | --- |
| **Formulations** | « enregistrer un critère » (`advancements_api:9`), « le une seule fois du joueur » (`:31`), « déclencher un trigger depuis un message » (`network_messages:112`), « les advancements du chantier » (`workorders_core:105`) |
| **Retenue** | **Enregistrer un critère nommé, le déclencher pour un joueur, et laisser le jeu ne l'accorder qu'une fois.** |
| **Verdict** | **partiel** (H10) : le déclenchement existe — `player_trigger_criterion(player, trigger, Arc<dyn CriterionTest>)` (`host/players.rs:974-977`) accorde et affiche ; la lecture seule d'`advancements.rs:12` laissait croire le contraire. Le point ouvert est le **chargement** d'un fichier nommant un trigger de mod, pas le déclenchement |

Membres : `advancements_api:9`, `:31`, `:153` (`minecraft:placed_block`), `network_messages:112`,
`workorders_core:105`, `ui_window_04:97` (le clic qui accorde).
Ne pas fusionner : `data_listeners:116` et `quests:58` (`triggerOrder` des quêtes) — c'est le
moteur de quêtes du port, pas le critère du jeu.

---

## 15. Le nuage de rendu — 11 sections, 6 besoins

Ce groupe **ne se fusionne pas** : il faut le couper en 5 lignes, chacune avec son API.

| Ligne | Membres |
| --- | --- |
| `ModelData` recalculé par pile (retexture d'une étagère) | `client_model:12` |
| visibilité d'une couche (`hat.visible = false`) | `client_models:98`, `raider_models:34` |
| nom d'un `ModelPart` (`getChild("dress")`) | `client_models:140` |
| `attack_time` / `setupAnim` d'un humanoïde | `raider_models:53`, `render:11` |
| `uvlock`, `rescale` d'une rotation d'élément | `client_model:42`, `client_model:59` |
| couche de rendu d'un bloc (`cutout`) | `client_model:75`, `game_events:215` |

Retenue commune : « la surface de modèle client » (S5), mais **six API différentes** : une seule
issue qui demanderait « le rendu de modèle » serait refusée pour imprécision.

---

## 16. Les registres — 9 sections, 3 formulations

| | |
| --- | --- |
| **Formulations** | `IForgeRegistry<T>` + `getValue`/`getKeys`/`setIDRange` (`api_impl:62`), `DeferredRegister` figé (`interaction_registry`), « un id inconnu n'est pas distinguable » (`data_listeners:12`) |
| **Retenue** | **Chercher une entrée par id et lister le registre** — l'ajout d'une ligne est une autre question (contenu). |
| **Verdict** | **partiel** (R1) : `block_key(&str)` `keys.rs:22`, `item_keys()` `:60`, `entity_type_keys()` `:65`, `block_key_id` `:106` — la lecture existe ; l'énumération par un mod tiers et le gel n'existent pas |

Membres : `api_impl:62`, `data_listeners:12`, `quests:117`, `research_api:39`,
`ui_window_15:46`, `colony:134`, `colony_modules:95`, `buildings_api:9`,
`interaction_registry:94`.

---

## 17. Ce qui n'est PAS un doublon (et qu'il ne faut pas fusionner)

Les paires suivantes se ressemblent et demandent deux choses différentes. Les traiter ensemble
ferait perdre une règle :

| A | B | Différence |
| --- | --- | --- |
| `blueprint:164` (lire un fichier de blueprint) | `blueprint:41` (poser ce blueprint) | lire existe (`Host::resource`), poser n'existe pas (O1) |
| `blueprint:106` (tourner le document) | `colony_world:6` (poser le document) | la rotation est un calcul de document, pas une écriture de monde (O2 ≠ O1) |
| `ai_work_05:11` (marcher) | `entity_pathfinding:13` (trouver la route) | §4 est réfuté, §5 est ouvert |
| `manager_04:11` (lire l'empilement des panneaux) | `manager_04:33` (marcher jusqu'au panneau) | une lecture de bloc vs un job de chemin |
| `advancements_api:9` (un critère du jeu) | `quests:58` (`triggerOrder` d'une quête) | deux moteurs différents |
| `colony_commands:10` (claim d'un chunk) | `colony_commands:120` (`claiminfo` imprime un nom) | donnée vs affichage |
| `entity:43` (codec de sauvegarde) | `channel:16` (codec de paquet) | NBT sur disque vs octets sur le fil |
| `food` : `visitors:30` (nutrition d'un item) | `colony_buildings:18` (menu de la taverne) | une propriété d'item vs une liste de plats |

---

## 18. Le vocabulaire — pourquoi les doublons existent

Chaque module nomme l'objet Java. Voici la traduction, vérifiée dans le SDK épinglé. C'est le
tableau à joindre à toute demande amont : il évite qu'un mainteneur réponde « ça existe » à
chacune des 23 sections.

| Nom Java (ce que les modules écrivent) | Nom Horizon (ce qu'il faut écrire) | Où |
| --- | --- | --- |
| `MathUtils.RANDOM`, `worker.getRandom()` | `level_random(level)`, `LevelRef::with_random` | `host/levels.rs:633`, `:622` |
| `Level.setBlock(pos, state, flags)` | `level_set_block(level, pos, state, flags)` | `host/levels.rs:954` |
| `Level.destroyBlock(pos, drop)` | `level_destroy_block(level, pos, drop, tool)` | `host/levels.rs:995` |
| `BlockState.tick` / `FurnaceBlockEntity.serverTick` | `level_block_tick(level, pos)` | `host/levels.rs:1051` |
| `ForgeRegistries.ITEMS.tags().getTag(id)` | `Tags::items(TagKey)`, `Tags::is_in_tag` | `world/tags.rs:45`, `:36` |
| `BlockState.is(BlockTags.X)` | `block_in_tag(block, tag)` | `host/tags.rs:21` |
| `EntityType.is(TagKey)` | `entity_type_in_tag(id, tag)` | `host/items.rs:51` |
| `Item.getId(item)` / `getDescriptionId` | `item_key_id(key)` / `hover_name(stack)` | `host/keys.rs:110`, `items.rs:151` |
| `ForgeRegistries.BLOCKS.getKey(block)` | `block_key_id(key)` | `host/keys.rs:106` |
| `new FakePlayer(level, profile)` | `fake_player(level, uuid, name)` | `host/players.rs:26` |
| `ServerLifecycleHooks…getProfileCache().get(uuid)` | `profile_by_uuid(uuid)` | `host/players.rs:105` |
| `Component` / `MutableComponent` | `Text` (arbre complet, `text/mod.rs:9-31`) | `horizon-mod-vocab/src/text/` |
| `Font.width` / `Font.split` | `text_width(Text)` / `text_split(Text, width)` | `host/client_text.rs:39`, `:48` |
| `GuiGraphics.fillGradient` | `fill_gradient(rect, top, bottom)` | `host/draw.rs:52` |
| `renderItem(stack, x, y)` | `item_stack(stack, at, size)` | `host/draw.rs:78` |
| `ItemBlockRenderTypes.setRenderLayer` | *(rien : O/T H9)* | — |
| `AttachCapabilitiesEvent<LevelChunk>` | `AttachmentType` sur `ChunkRef` (stockage seul) | `entity/attachment_holder.rs:15-26` |
| `PathNavigate` + `PathJob` | `mob_move_to` (suivre) ; calculer : **rien** | `host/mobs.rs:312` |
| `FriendlyByteBuf` | `PayloadBytes(Vec<u8>)` (nu) | `payload.rs:18` |
| `ServerConfiguration.getServer().key.get()` | `setting(mod_id, key)` / `set_setting` | `host/config.rs:32`, `:38` |

---

## 19. Le compte, après fusion

| | |
| --- | ---: |
| sections relues | 1 179 |
| groupes de doublons ci-dessus | **18** |
| sections citées par les 18 groupes | **174** |
| **manques distincts qui restent à demander** | **48** (voir `API_MANQUANT.md` §4) |
| groupes **entièrement réfutés** (à retirer de toute demande amont) | **5** : §1 (random, sauf 1 membre), §2 (accélération), §4 (marche), §8 (profils) ; s'y ajoute la recette maison (`API_MANQUANT.md` §3 D11) |
| sections citées en tout (union `API_MANQUANT.md` + ce fichier) | **329** sur 1 179 |

Le rapport 1 179 → 48 (÷ 24) est le chiffre à retenir : **une issue amont de 48 lignes est
rédigeable, une de 1 179 ne l'est pas.** Les quatre premières à demander, par (modules servis /
surface) : `O1` poser une structure (6), `H10` les critères d'avancement (4), `C1`+`C2` les
templates et champs d'`entity_type` (3+1), `O2` tourner un blueprint (3). Le type de recette
maison, lui, n'est plus à demander : il est réfuté (`API_MANQUANT.md` §3 D11).
