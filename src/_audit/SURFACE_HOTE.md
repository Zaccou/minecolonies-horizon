# Surface hôte opposée aux vingt faits `api-absente`

**Base mesurée** : `35f294674a12` (2026-12-12), branche du ticket T-0305.
**Objet** : re-mesurer les 20 faits logiques classés `api-absente` dans
`src/_audit/FAITS_VIVANTS.md:81-100` contre les traits de l'hôte, et non contre
`DEMANDES_API.md`. Chaque ligne ci-dessous a été re-grepée sur cet arbre : les
`fichier:ligne` des champs sont ceux du jour (par exemple `Blocks::at` est à
`src/ai/facts.rs:187`, non `:185` comme l'écrit encore FAITS_VIVANTS).

Préfixe `host/` = `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`
(lien `.horizon` pointant sur le SDK ; les fichiers cités sont ceux de
`horizon-mod-vocab/src/host/*.rs`).

## Règle de verdict, énoncée avant le tableau

- `deja-lisible` : une méthode d'hôte rend le fait **pour un citoyen** (pas
  seulement pour un joueur). Le filtrage et la dérivation côté port sont
  admis : énumérer une boîte, filtrer par type d'entité ou de bloc, sommer
  des slots rendus n'empêchent pas le verdict.
- `joueurs-seulement` : la primitive complète existe, mais sa signature
  prend un `PlayerRef` ; un citoyen (mob) n'y a pas accès.
- `absente` : aucune méthode d'hôte ne rend le fait **entier** (tous les
  champs du fait groupé de FAITS_VIVANTS). Le grep qui prouve l'absence est
  cité dans la colonne « ce qu'elle rend, et sa limite ».

Conséquence assumée : un fait groupé dont un seul champ est lisible est
`absente` ou `joueurs-seulement`, et le champ lisible est nommé dans la
limite et repris en « prenables partiellement » dans la liste finale. C'est
le cas de `navigation_done` (row navigation) et des effets actifs (row
saturation).

## Le cas hutte, traité en premier : lire le compound n'est pas la correction

La page de vague du 12/12 présente le rafraîchissement du niveau de hutte
figé à l'embauche comme une « demande d'API ». Mesure du jour, en trois temps :

1. **La lecture existe.** `host.block_entity(level, pos)`
   (`host/block_entities.rs:11`) puis `block_entity_data`
   (`host/block_entities.rs:58`) rendent le compound d'une block entity à
   une position chargée. Le port lit déjà ce compound à l'embauche :
   `hire` lit `entity.data(host)` puis `hut::state_of` (`src/hire.rs:159-161`),
   et `Saved.hut_level` est posé là (`src/wire_tick/citizen.rs:534`,
   conversion en plafond à `:654`, recopie dans `building.level` à
   `:871-877`).
2. **Mais le compound ne porte le niveau qu'à la pose.** La clé est
   `KEY_LEVEL` (`src/hut.rs:110`) ; son seul écrivain de production est
   `initial_data_for` (`src/hut.rs:187`), qui écrit `LEVEL_MIN = 1`
   (`src/hut.rs:127`). Les autres occurrences de `grep -rn KEY_LEVEL src`
   sont des tests : `src/wire_click/fields.rs:205` (sous `#[cfg(test)]`
   à `:193`), `src/wire_tick/citizen.rs:2221` (sous `mod tests` à `:1497`),
   `src/tile_entities/slow.rs:942` (sous `mod tests` à `:581`). Aucun
   écrivain de production ne met jamais à jour ce niveau quand la hutte
   monte de niveau.
3. **Donc lire le compound épinglerait toute hutte au niveau 1.**
   `hut::level_of` (`src/hut.rs:287-288`) relit la clé avec repli sur
   `LEVEL_MIN` : un rafraîchissement qui relirait le compound à chaque tick
   rendrait le niveau 1 partout, et serait pire que le niveau figé à
   l'embauche sur une hutte déjà montée quand le citoyen a été embauché.

**La vraie source est le record de colonie / bâtiment, que le tick du
citoyen ne joint pas.** Le tick porte la position de hutte et le niveau figé
(`Saved.hut_pos`, `Saved.hut_level`, `src/wire_tick/citizen.rs:534`) ; il ne
joint ni le record de colonie ni le registre des bâtiments. Présenter
`block_entity_data` comme le correctif de ce fait serait donc faux : la
lecture hôte répond, la donnée lue ne dit pas la vérité. C'est la même
forme qui revient dans tout ce tableau : « la méthode existe » et « la
donnée rendue est complète » sont deux questions séparées, et la colonne
« limite » est là pour ne pas les confondre.

## Un verdict de FAITS_VIVANTS est faux sur cet arbre

La ligne « saturation et effets actifs » de FAITS_VIVANTS affirme :
« ni saturation ni liste d'effets en lecture entité ». La seconde moitié
est fausse sur `35f294674a12` : `living_effects` (`host/living.rs:37`) et
`living_effect` (`:30`) lisent les effets actifs d'un `LivingRef`, y compris
pour un citoyen — la conversion `host.living(entity)` (`host/living.rs:15`)
est déjà employée par `host_facts` pour la santé du citoyen
(`src/wire_tick/citizen.rs:1478`). `DEMANDES_API.md` n°33 (`:169`) le dit
déjà (« les effets actifs se lisent déjà ») ; cette ligne le re-mesure.
Seule la saturation reste absente pour un citoyen (voir la ligne 13).

## Table des vingt faits

| fait | champ (fichier:ligne) | primitive attendue | méthode d'hôte qui répond (fichier:ligne) | ce qu'elle rend, et sa limite | verdict |
| --- | --- | --- | --- | --- | --- |
| inventaire du citoyen (plein, slots, main vide, compostable, dump…) | `full`/`slots`/`open_slots`/`needed_count`/`empty_main_hand`/`compostable`/`has_space`/`dump` (`src/ai/facts.rs:315,317,319,325,328,331,333,336`, structure `:313`) | lecture complète des slots du handler citoyen (`worker.getInventoryCitizen()`) | `player_inventory` (`host/players.rs:433`) ; partiels citoyen : `living_hand_item` (`host/living.rs:199`), `living_equipment` (`host/living.rs:195`), `entity_container_size` (`host/items.rs:371`) | `player_inventory(PlayerRef)` rend tous les slots, mais un citoyen n'est pas un joueur : aucun `fn entity_inventory` dans `host/*.rs` (grep : seul `entity_container_size` prend l'entité, en `u32`, et ne rend qu'un compteur). Pour le citoyen : main seule (`living_hand_item`, donc `empty_main_hand` seul est prenable), 7 slots d'équipement (`living_equipment`), ni `full`, ni `slots` ouverts, ni `dump`, ni `compostable`. Demande : `DEMANDES_API.md` n°30 (`:167`). | joueurs-seulement |
| outil en main / dans inventaire | `citizen_has_tool` (`src/ai/facts.rs:422`) | `isEquipmentInItemHandler(inventory, tool, min, max)` : scan de **tout** l'inventaire citoyen | `living_hand_item` (`host/living.rs:199`) ; complet seulement via `player_inventory` (`host/players.rs:433`) | La doc du champ (`src/ai/facts.rs:420-421` ; `building.citizen_has_tool` est `hasTool()`, `src/entity_ai/guard.rs:222`) parle de tout l'inventaire, pas de la main. `living_hand_item` ne rend que la pile en main : un outil rangé dans le sac est invisible. Le scan complet est joueur uniquement. Demande : n°30 (`:167`). | joueurs-seulement |
| outil en conteneur + requêtes d'outils | `container_has_tool` (`src/ai/facts.rs:424`), `open_tool_requests` (`:426`), `completed_tool_requests` (`:428`) | contenu des coffres de la hutte + compteurs de requêtes `Tool` du bâtiment | contenu : `container_listing` (`host/items.rs:264`), `container_kind_amount` (`:251`), `block_entity_item_slot` (`host/block_entities.rs:88`) ; requêtes : aucune (`grep -rn "fn .*_request" host/*.rs` : seuls `level_request_save` `host/levels.rs:1061` et les réglages de livre de recettes joueur `host/players.rs:624`) | À position connue, le contenu se lit : `container_listing(BlockSide, from, limit)` rend les slots atteints par une face ; pour la hutte (conteneur de mod), `block_entity_item_slot` lit un index à la fois et **ne rend pas le nombre de slots** — le port passe ses 9 déclarés (`src/hut.rs:105`, `src/hut.rs:242-244`) et `read_slots` (`src/inventory/engine.rs:77`) boucle dessus, sans appelant de production à ce jour. Les positions des coffres de la hutte et les compteurs de requêtes sont un état de bâtiment côté colonie : absents. Demandes : n°31 (`:168`) pour les slots, n°24 (`:161`) pour les requêtes. | absente |
| requêtes ouvertes/complétées, coffre au needed | `has_open_sync_request` (`src/ai/facts.rs:403`), `completed_requests` (`:405`), `completed_sync` (`:409`), `completed_async` (`:412`), `chest_with_needed` (`:419`) | état des requêtes du bâtiment + position du coffre qui tient le stack demandé | `container_kind_amount` (`host/items.rs:251`) pour le coffre seul ; requêtes : aucune (même grep `fn .*_request` que ci-dessus) | `container_kind_amount(at, resource)` rend le total d'une ressource dans les slots atteints d'un emplacement donné : si l'appelant fournit les positions des coffres du bâtiment, `chest_with_needed` se dérive en les sommant. Mais l'ensemble des coffres du bâtiment et les compteurs de requêtes complétées/ouvertes sont l'état de colonie du bâtiment (`AbstractBuilding.java:1565-1579`, doc du champ) : aucun `fn` hôte ne les nomme (`grep -rn "fn .*colon\|fn .*building" host/*.rs` : 0 hit). Demande : n°24 (`:161`, tick de colonie). | absente |
| priorité de ramassage | `pickup_priority` (`src/ai/facts.rs:390`) | réglage du bâtiment (`building.getPickUpPriority()`, `:1179`) | aucune | `grep -rn "pickup" host/*.rs` : les seuls hits sont le ramassage de fluides (`level_pickup_fluid`, `host/fluids_energy.rs:96`) et les délais d'orbes — aucun `fn` ne lit ce réglage de bâtiment. C'est un réglage de bâtiment côté colonie, écrit par le joueur dans l'écran de la hutte. Demande : n°24 (`:161`). | absente |
| ramassage : entité / items présents | `pickup_has_entity` (`src/ai/facts.rs:433`), `pickup_items_present` (`src/ai/facts.rs:436`) | `world.getBlockEntity(pickupLocation) != null` (`:587-591`) et présence des items demandés dans les handlers valides (`:607`) | `block_entity` (`host/block_entities.rs:11`) pour le premier ; `container_kind_amount` (`host/items.rs:251`) + `level_entities_in` (`host/levels.rs:308`) et `item_entity_stack` (`host/item_entities.rs:21`) pour les items au sol | `pickup_has_entity` est **déjà lisible** : `block_entity(level, pos)` à la position de ramassage répond exactement `!= null` (limite : `None` aussi pour un chunk déchargé ou une entité en cours de tick — à distinguer d'un vrai vide par l'appelant). `pickup_items_present` exige la liste des livraisons de la requête ouverte : cette liste est un état de colonie, absent (`grep -rn "fn .*colon\|fn .*building" host/*.rs` : 0 hit) ; à livraisons connues, les montants se lisent par conteneur. Demande : n°32 (`:139`) pour le scan borné, n°24 (`:161`) pour la requête. | absente |
| navigation terminée / chemins | `navigation_done` (`src/ai/facts.rs:256`) ; `path` (`src/ai_gather/facts.rs:280`), `path_reaching` (`:594`), `path_failed` (`:596`) | `getNavigation().isDone()` (`:1853`) + lecture du chemin courant (nœuds, atteignabilité, échec) | `mob_is_done` (`host/mobs.rs:64`) via `mob` (`host/mobs.rs:12`) ; écriture seule : `mob_move_to` (`:312`), `mob_move_to_path` (`:338`) | `mob_is_done` est `PathNavigation.isDone` : `navigation_done` est **lisible pour un citoyen** dès qu'on a son `MobRef`, serveur seulement, `None` pour un handle périmé ou le dragon. En revanche **aucune lecture du chemin courant n'existe** : `grep -rn "current_path\|path_nodes\|fn find_path" host/*.rs` ne rend que `mob_pathfinding_malus` (`host/mobs.rs:110`) ; `path_reaching`/`path_failed` demandent un calcul de chemin (`mob_move_to_path` suit un chemin fourni, ne le calcule pas). Demande : n°11 (`:148`, `find_path`). | absente |
| blocs du monde (arbre, cultures, eau…) | `Blocks` (`src/ai/facts.rs:161`, `at` `:187`) ; `tree_candidate` (`src/ai_gather/facts.rs:282`) | lecture d'état de bloc à une position (`world.getBlockState(pos)`), et balayage d'une zone pour un candidat | `level_block_state` (`host/levels.rs:330`) ; classification : `block_in_tag` (`host/tags.rs:21`) | `level_block_state(level, pos)` rend l'`BlockState` à une position : `Blocks::at` au cas par cas est **lisible**, y compris la distinction que le port exige — chunk déchargé rend `None` (à mapper sur « non chargé », `Blocks::is_loaded`), pas sur « air ». La limite est le **vrac** : aucun `fn level_block_states` (grep : 0 hit) ; balayer une zone coûte un appel par position, et `tree_candidate` (une zone de recherche bûcheron) se dérive par boucle bornée, pas gratuitement. Demande de confort : n°27 (`:164`, lecture en vrac). | deja-lisible |
| position de l'étagère | `book_shelf` (`src/ai_work_06/facts.rs:91`) | `BuildingSchool.getRandomBookShelf()` (`BuildingSchool.java:124`) : une étagère de la hutte | `level_block_entities` (`host/levels.rs:84`), puis `level_block_state` (`host/levels.rs:330`) par candidat | `level_block_entities(level, min, max)` rend position + type id de chaque block entity d'une boîte, chunks chargés seulement, `None` sur client, boîte vide, hors hauteur ou plus de 64 chunks. Les étagères ne sont pas des block entities : on énumère les BE de la boîte (la hutte elle-même, ses coffres) ou on boucle `level_block_state` sur la boîte et on filtre par type via `block_in_tag` (`host/tags.rs:21`). Limites : la boîte de la hutte (étendue du bâtiment) n'est pas rendue par l'hôte — l'appelant la fournit ; le choix « aléatoire » de Java est une politique d'appelant (`src/ai/facts.rs` a déjà le patron du tirage fourni, champ `coin`). | deja-lisible |
| patients / malades proches | `sick_nearby` (`src/ai_work_12/facts.rs:371`), `patients` (`src/ai_work_12/facts.rs:373`) | citoyens malades **dans** le bâtiment (`WorldUtil.getEntitiesWithinBuilding`, `EntityAIWorkHealer.java:112-115`) + dossiers de patients de l'hôpital | énumération : `level_entities_in` (`host/levels.rs:308`) + `entity_kind` (`host/entities.rs:183`) ; classification malade : aucune | Le scan rend les citoyens dans une boîte AABB (aucun rayon, aucun filtre de classe : à filtrer côté port, demande n°32 `:139`). Mais « malade » et le dossier `Patient` (`sick`, `disease`, état) viennent du `CitizenDiseaseHandler` côté colonie (`src/ai_work_12/facts.rs:255-263`) : `grep -rn "fn .*sick\|fn .*disease\|fn .*patient" host/*.rs` = 0 hit (exit 1). `hospital.getPatients()` est un registre de bâtiment. Demandes : n°32 (`:139`) pour le scan filtré, n°24 (`:161`) pour l'état patient. | absente |
| menu / nourriture du cuisinier | `menu_empty` (`src/ai_work_11/facts.rs:242`), `menu_has_minecolonies_food` (`:245`), `food_in_inventory` (`:267`) | menu du bâtiment (`menuModule.getMenu().isEmpty()`, `:153`), plats `IMinecoloniesFoodItem`, piles mangeables du sac | nutrition vanilla : `item_default_component(item, "minecraft:food")` (`host/items.rs:30`) ; menu : aucune ; sac : `player_inventory` (`host/players.rs:433`) seulement | La valeur alimentaire vanilla est **lisible** : le composant `minecraft:food` rend un compound `nutrition`/`saturation` (le port l'utilise déjà : `src/crafting/mod.rs:77-80`, `src/crafting/MANQUANT.md:95`) — la demande n°4 (`:150`) est donc caduque pour la nutrition vanilla, il ne resterait que la classification `IMinecoloniesFoodItem`, qui est une propriété des items du mod (connue du port, pas de l'hôte). Mais le menu est un module de bâtiment côté colonie (absent : même grep `fn .*colon|fn .*building` = 0 hit ; demande n°24 `:161`) et `food_in_inventory` exige l'inventaire citoyen complet (joueurs-seulement, n°30 `:167`). | absente |
| animaux / montures proches | `animals` (`src/ai_work_10/facts.rs:267`), `mounts` (`src/ai_work_10/facts.rs:445`) | `searchForAnimals(module::isCompatible)` (`:596-599`), chevaux à moins de 30 blocs (`:746-754`), `countCurrentMounts()` (`:553-557`) | énumération : `level_entities_in` (`host/levels.rs:308`) + `entity_kind` (`host/entities.rs:183`) + `entity_type_in_tag` (`host/items.rs:51`) ; champs `PenAnimal` : `living_baby` (`host/living.rs:95`), `living_alive` (`:123`), `entity_passengers` (`host/entities.rs:381`) | Le scan d'une boîte filtré par type rend les bêtes (l'enclos est une boîte, le « rayon 30 » se filtre par distance côté port). Mais `PenAnimal` porte aussi `in_love`, `sheared`, couleur de mouton (`src/ai_work_10/facts.rs:147-155`) : aucune méthode hôte ne les nomme pour un mouton (grep dédié `shear|in_love` sur `host/*.rs` : aucun match). Et `mounts` compte les `CavalryHorseEntity` dont la hutte est la maison : un registre d'écurie côté colonie, absent. Demande : n°32 (`:139`, scan filtré) ; le reste relève du record de colonie (n°24 `:161`). | absente |
| saturation et effets actifs | `saturation` (`src/ai_work_07/facts.rs:425`) ; effets : aucun champ `WorldFacts` (voir §2) | `citizenData.getSaturation()` (`:963`) + effets actifs du citoyen | effets : `living_effects` (`host/living.rs:37`), `living_effect` (`:30`) ; saturation : `player_food` (`host/players.rs:477`) seulement | **Contradiction avec FAITS_VIVANTS** (voir §2) : les effets se lisent déjà pour un citoyen via `host.living(entity)` (`host/living.rs:15`), déjà câblé pour la santé (`src/wire_tick/citizen.rs:1478`). La saturation, elle, n'existe que sur `PlayerRef` : `player_food` rend `PlayerFood { level, saturation, exhaustion }` (`host/players.rs:477`, type `entity/types.rs:1134`), et `grep -rn "saturation" host/living.rs host/mobs.rs` = 0 hit ; or la saturation Java est un champ `CitizenData` de colonie (`double`, `CitizenData.java:196`), pas une `FoodData` vanilla. Demande : n°33 (`:169`, `entity_saturation`, déjà bornée aux effets lisibles). | joueurs-seulement |
| effets de recherche débloqués | `teaching_effect` (`src/ai_work_06/facts.rs:231`) | `getResearchEffects().getEffectStrength(TEACHING)` (`ResearchConstants.java:138`) | aucune | `grep -rn "fn .*research" host/*.rs` = 0 hit (exit 1). Les effets de recherche sont l'état de recherche de la colonie, porté par le record de colonie. Demande : n°24 (`:161`). | absente |
| mortel / invisible | `worker_invisible` (`src/ai_work_07/facts.rs:411`), `worker_dead` (`src/ai_work_07/facts.rs:413`) | `worker.isDeadOrDying()` (`:409`) et `worker.isInvisible()` (`:167` ; `CitizenData.java:980`, `:645`) | `living_alive` (`host/living.rs:123`) via `living` (`:15`) ; `entity_is_invisible` (`host/entities.rs:544`) | Les deux se lisent pour un citoyen : « mourant » n'est pas `alive` (doc de `living_alive` : « A dying mob, mid death animation, is not »), et `entity_is_invisible` est `Entity.isInvisible` (effet ou drapeau). Limites : `None` pour handle périmé — un citoyen mort-`removed` peut ne plus avoir d'entité résolue, auquel cas `host_facts` retombe sur les défauts (`src/wire_tick/citizen.rs:1473-1494`) ; serveur pour `living_alive`. Aucune demande à écrire pour ce fait. | deja-lisible |
| arrivée arbre / eau (positions terrain) | `at_tree` (`src/ai_gather/facts.rs:310`), `ponds` (`:588`), `at_water` (`:606`) | `walkToTree` / `walkToSafePos` (`:310`, `:606`) : être à la position cible, et compter les étangs (:588) | `level_block_state` (`host/levels.rs:330`) + `block_in_tag` (`host/tags.rs:21`) ; position du travailleur déjà lue (`entity_block_position`, `host/entities.rs:173`) | Contrairement à `at_building` (position portée par le record), la cible arbre/étang se trouve par balayage : boucle bornée de `level_block_state` sur la zone de recherche, filtrée par `block_in_tag` (bûches, eau) — `ponds` se compte de même. L'arrivée est ensuite une comparaison de positions côté port, comme les faits `deja-la` de FAITS_VIVANTS. Limites : coût d'un appel par position (pas de vrac, n°27 `:164`), `None` ≠ air sur chunk déchargé, et la zone de recherche reste une politique du métier. | deja-lisible |
| postes de métier (tombe, champ, fourneau, poste de travail) | `at_grave` (`src/ai_work_12/facts.rs:454`), `at_field` (`src/ai_work_09/facts.rs:196`), `at_furnace` (`src/ai_work_03/facts.rs:231`), `at_work_pos` (`src/ai_work_01/facts.rs:321`) | `walkToSafePos(module.getPositionToWalkTo(world, actionPosition))` : arrivée au poste désigné par le module du bâtiment | arrivée si position connue : comparaison port + `entity_block_position` (`host/entities.rs:173`) ; positions : `level_block_entities` (`host/levels.rs:84`) pour les BE | Ces champs sont des **booléens d'arrivée** vers des positions que le module de bâtiment désigne : `grave_to_work_on` (`src/ai_work_12/facts.rs:446`), champ courant (`src/ai_work_09/facts.rs:192`), poste de travail du module. L'hôte ne nomme aucun registre de modules (`grep -rn "fn .*colon\|fn .*building" host/*.rs` : 0 hit) ; `level_block_entities` énumère les BE d'une boîte (une tombe est une BE, un champ en est souvent une) mais ne dit pas **lequel** le module a désigné. Exception partielle : `at_furnace` mesure la distance au four que `Memory::furnace_pos` désigne déjà côté port (`src/ai_work_03/facts.rs:229-231`) — position fournie par l'appelant, donc prenable champ par champ. Demande : n°24 (`:161`). | absente |
| extensions de hutte | `has_extensions` (`src/ai_gather/facts.rs:503`), `has_extensions` (`src/ai_work_09/facts.rs:184`) | `module.hasNoExtensions()` inversé (`:112`) : la hutte a au moins une annexe (champ, etc.) | aucune | `grep -rn "fn .*extension\|fn .*colon\|fn .*building" host/*.rs` : 0 hit. La clé `main` (`src/hut.rs:121`, lue `src/hut.rs:274`) relie une hutte annexe à sa principale, position contre position, mais n'énumère pas les annexes d'une hutte principale, et le tick du citoyen ne joint pas ce registre. Demande : n°24 (`:161`). | absente |
| ordres de travail | `has_work_order` (`src/ai_gather/facts.rs:381`) ; `work_order` (`src/quarrier/facts.rs:136`) | `building.getWorkOrder()` (`:189`, `:789`) | aucune | `grep -rn "fn .*work_order\|fn .*colon\|fn .*building" host/*.rs` : 0 hit. Les ordres de travail sont portés par le bâtiment dans le record de colonie. Demande : n°24 (`:161`). | absente |
| contenus des coffres de hutte | `compost_in_building` (`src/ai_work_08/facts.rs:136`) et la famille `*_in_building` / `*_in_hut` | `hasBuildingEnoughElseCount(building, IS_COMPOST, 1)` (`:175`) et équivalents : total dans tous les coffres de la hutte | `container_kind_amount` (`host/items.rs:251`), `container_size` (`:233`), `container_listing` (`:264`) ; hutte elle-même : `block_entity_item_slot` (`host/block_entities.rs:88`) | À position connue, le total se lit en un appel par ressource (`container_kind_amount`) et les slots par `container_listing(BlockSide, from, limit)` — `BlockSide { level, pos, side }` a des champs publics (`item/capability.rs:30-37`), donc constructible côté port pour `side: None`. Limites sérieuses : (1) l'ensemble des coffres **du bâtiment** (hutte + racks + coffres posés) est un registre de colonie — l'hôte lit un emplacement à la fois, jamais « le bâtiment » (`src/api_impl/API_MANQUANT.md:168`, O10 : partiel) ; (2) pour la hutte (conteneur de mod), `block_entity_item_slot` ne rend pas le nombre de slots — le port passe les 9 déclarés (`src/hut.rs:105`, `src/hut.rs:242-244`) et `read_slots` (`src/inventory/engine.rs:77`) est écrit mais sans appelant de production ; (3) les positions des coffres se trouvent par `level_block_entities` dans la boîte de la hutte, dont l'étendue est côté colonie. Demande : n°31 (`:168`) pour l'énumération des slots d'un conteneur de hutte. | deja-lisible |

## Compte

Sur 20 faits re-mesurés : **5 `deja-lisible`**, **3 `joueurs-seulement`**,
**12 `absente`** — dont 8 portent aussi un champ partiellement lisible
(nommé en limite et en liste finale). Trois lignes de FAITS_VIVANTS
changent de nature : « blocs du monde », « arrivée arbre/eau » et
« contenus des coffres de hutte » passent d'`api-absente` à lisibles à
coût borné ; « mortel/invisible » et « position de l'étagère » sont
directement lisibles ; la ligne « saturation et effets » est en partie
fausse (effets lisibles).

## Ce que cette mesure change aux demandes existantes

- **n°24 (`colony_tick`, `DEMANDES_API.md:161`) absorbe plus que prévu.**
  Tel quel, FAITS_VIVANTS l'invoque pour 9 des 20 faits ; la mesure
  en retire un (« mortel/invisible », lisible) et confirme les 8 autres :
  état de requêtes, priorité de ramassage, menu,
  recherche, registres de modules (postes, extensions), ordres de
  travail, dossiers de patients, et le niveau de hutte courant (§1).
  Aucune de ces données n'est un état d'entité ou de bloc : c'est le
  record de colonie, et l'hôte ne le joint pas au tick du citoyen.
- **n°4 (`item_nutrition`, `:150`) est en grande partie caduque** : le
  composant `minecraft:food` se lit (`host/items.rs:30`), comme le port
  le fait déjà dans `src/crafting/`. Reste la classification des plats
  du mod, qui n'est pas une propriété d'item lisible chez l'hôte parce
  qu'elle est définie par le mod lui-même.
- **n°27 (`level_block_states`, `:164`) change de statut** : de
  bloqueur, il devient un confort. Les faits « blocs du monde »,
  « étagère » et « arbre/eau » sont lisibles position par position ou
  par énumération de block entities ; le vrac ne ferait que baisser le
  coût d'appel.
- **n°32 (`entities_within_radius`, `:139`) se réduit** : le scan en
  boîte existe (`host/levels.rs:308`) ; ce qui manque vraiment est le
  rayon et le filtre de classe/prédicat — filtrage que le port peut
  faire, au prix d'énumérer toute la boîte. La demande reste utile pour
  le coût, pas pour la possibilité.

## Faits prenables maintenant

Pour chaque item : la méthode à câbler et le module qui lit le champ.

1. **Blocs du monde** (`Blocks`, `src/ai/facts.rs:161`, lue par
   `src/ai_gather/lumberjack.rs:302` et la famille `WorkBlocks` de
   `src/ai_work_07/facts.rs`). Câbler `level_block_state`
   (`host/levels.rs:330`) position par position dans le remplissage de
   `Blocks`, en mappant `None` sur « non chargé » et jamais sur « air ».
   Limite : pas de vrac (demande n°27, `DEMANDES_API.md:164`, reste un
   gain de performance, pas un bloqueur).
2. **Position de l'étagère** (`book_shelf`, `src/ai_work_06/facts.rs:91`,
   lue par `src/ai_work_06/researcher.rs:114`). Câbler
   `level_block_entities` (`host/levels.rs:84`) sur la boîte de la hutte
   fournie par l'appelant, filtrer par type, compléter par
   `level_block_state`/`block_in_tag` pour les blocs qui ne sont pas des
   BE. Limite : boîte à fournir, choix parmi plusieurs étagères à
   l'appelant (patron `coin` de `src/ai/facts.rs`).
3. **Mortel / invisible** (`worker_dead`/`worker_invisible`,
   `src/ai_work_07/facts.rs:413,411`, lus par
   `src/ai_work_07/nether.rs:428,583`). Câbler `living_alive`
   (`host/living.rs:123`) et `entity_is_invisible`
   (`host/entities.rs:544`) dans `host_facts`
   (`src/wire_tick/citizen.rs:1473`), qui a déjà le `LivingRef` en main
   (`:1478`). Aucune limite de donnée, seulement les `None` habituels.
4. **Arrivée arbre / eau** (`at_tree`/`ponds`/`at_water`,
   `src/ai_gather/facts.rs:310,588,606`, lus par
   `src/ai_gather/lumberjack.rs:360` et `src/ai_gather/fisherman.rs:190`).
   Câbler le même balayage borné que le point 1 (`level_block_state` +
   `block_in_tag`) pour trouver et compter, puis comparer à la position
   du travailleur (déjà lue par `entity_block_position`).
5. **Contenus des coffres de hutte** (`compost_in_building`,
   `src/ai_work_08/facts.rs:136`, lu par
   `src/ai_work_08/florist.rs:303` ; même forme `src/ai_gather/facts.rs:506`,
   `src/ai_work_09/facts.rs:506,510`). Câbler `container_kind_amount`
   (`host/items.rs:251`) sur chaque emplacement de coffre connu, et
   `block_entity_item_slot` (`host/block_entities.rs:88`) en boucle
   `0..9` pour la hutte elle-même — le code existe déjà dans
   `read_slots` (`src/inventory/engine.rs:77`), il manque l'appelant.
   Limite : l'union « tous les coffres du bâtiment » reste côté colonie
   (point 7.3 de la liste suivante) ; ce qui est prenable est le total
   sur les emplacements que l'appelant énumère.

### Prenables partiellement (un champ du fait, le reste reste absent)

- `empty_main_hand` (fait 1) : `living_hand_item` (`host/living.rs:199`)
  rend la main principale du citoyen ; le reste de `InventoryFacts`
  reste joueur-only/absent.
- Un contrôle « outil en main » approché (fait 2) : même méthode, main
  seule — **pas** l'équivalent de `isEquipmentInItemHandler` sur tout
  l'inventaire ; à ne câbler que si la décision accepte l'approximation,
  en le nommant comme tel.
- `container_has_tool` à position connue (fait 3) : `container_listing`
  (`host/items.rs:264`) sur les coffres énumérés par l'appelant ; les
  compteurs de requêtes d'outils restent absents (n°24).
- `chest_with_needed` à positions fournies (fait 4) :
  `container_kind_amount` (`host/items.rs:251`) par coffre candidat ;
  les compteurs de requêtes restent absents (n°24).
- `pickup_has_entity` (fait 6) : `block_entity` (`host/block_entities.rs:11`)
  à la position de ramassage — réponse exacte au champ, prenable seule.
- `navigation_done` (fait 7) : `mob_is_done` (`host/mobs.rs:64`) — le
  champ de `src/ai/facts.rs:256` est prenable seul, via
  `host.mob(entity)` (`host/mobs.rs:12`) ; `path_reaching`/`path_failed`
  restent en attente du n°11.
- Énumération des citoyens d'une boîte (fait 10) :
  `level_entities_in` (`host/levels.rs:308`) + `entity_kind`
  (`host/entities.rs:183`) rend les candidats ; leur classification
  « malade » reste absente (n°24).
- Énumération des animaux d'une boîte (fait 12) : mêmes méthodes +
  `entity_type_in_tag` (`host/items.rs:51`) rendent la liste des bêtes ;
  `PenAnimal.in_love/sheared/color` et le compteur `mounts` restent
  absents.
- Effets actifs (fait 13) : `living_effects` (`host/living.rs:37`) rend
  la liste pour un citoyen — aucun champ `WorldFacts` ne la porte
  encore, c'est un câblage neuf dans `host_facts`, pas une demande d'API.
- Arrivée au fourneau à position déjà portée (fait 17) :
  `at_furnace` se dérive de `Memory::furnace_pos` (déjà détenu par
  l'appelant, `src/ai_work_03/facts.rs:229-231`) comparé à
  `entity_block_position` (`host/entities.rs:173`).
- Nutrition vanilla d'un item (fait 11, sous-partie) :
  `item_default_component(item, "minecraft:food")` (`host/items.rs:30`),
  déjà décrit par `src/crafting/mod.rs:77-80` — rend `nutrition` et le
  modificateur de saturation ; la classification « plat MineColonies »
  et le menu restent côté colonie.

## Faits vraiment absents

Ordre de FAITS_VIVANTS. « Joueurs-seulement » = absent pour un citoyen.

1. **Inventaire du citoyen** — `joueurs-seulement`
   (`player_inventory`, `host/players.rs:433`). Demande déjà écrite :
   `entity_inventory`, `DEMANDES_API.md` n°30 (`:167`).
2. **Outil en main / dans inventaire** — `joueurs-seulement` (scan complet
   joueur uniquement ; main seule lisible). Demande : n°30 (`:167`).
3. **Outil en conteneur + requêtes d'outils** — `absente` pour les
   compteurs de requêtes. Demandes : n°31 (`:168`, slots d'un conteneur
   de hutte) et n°24 (`:161`, tick de colonie — compteurs).
4. **Requêtes ouvertes/complétées, coffre au needed** — `absente`.
   Demande : n°24 (`:161`).
5. **Priorité de ramassage** — `absente`. Demande : n°24 (`:161`).
6. **Ramassage : entité / items présents** — `absente` pour
   `pickup_items_present` (livraisons d'une requête de colonie).
   Demandes : n°24 (`:161`) et n°32 (`:139`, scan borné filtré).
7. **Navigation terminée / chemins** — `absente` pour
   `path`/`path_reaching`/`path_failed` (`navigation_done` est prenable,
   voir ci-dessus). Demande : n°11 (`:148`, `find_path` + état de
   blocage) ; aucun `fn` de lecture du chemin courant n'existe dans
   `host/mobs.rs` (grep cité dans la table).
8. **Patients / malades proches** — `absente` pour la classification
   malade et les dossiers. Demandes : n°24 (`:161`, état patient côté
   colonie) et n°32 (`:139`).
9. **Menu / nourriture du cuisinier** — `absente` pour le menu (module
   de bâtiment) et `food_in_inventory` (inventaire citoyen). Demandes :
   n°24 (`:161`) et n°30 (`:167`). La demande n°4 (`:150`) est à
   réduire : la nutrition vanilla se lit par le composant
   `minecraft:food` (`host/items.rs:30`), il ne resterait que la
   classification `IMinecoloniesFoodItem`.
10. **Animaux / montures proches** — `absente` pour `PenAnimal` complet
    et le compteur `mounts` (registre d'écurie). Demande : n°32 (`:139`)
    pour le scan filtré ; le registre relève du n°24 (`:161`).
11. **Saturation** — `joueurs-seulement` (`player_food`,
    `host/players.rs:477`). Demande déjà écrite et bornée : n°33
    (`:169`, `entity_saturation`). Les effets actifs ne sont **pas**
    dans cette liste : ils se lisent (`host/living.rs:37`).
12. **Effets de recherche débloqués** — `absente`. Demande : n°24
    (`:161`, état de recherche de colonie).
13. **Postes de métier (tombe, champ, fourneau, poste de travail)** —
    `absente` pour les positions désignées par les modules de bâtiment
    (sauf fourneau à position déjà portée, voir les prenables
    partiels). Demande : n°24 (`:161`).
14. **Extensions de hutte** — `absente`. Demande : n°24 (`:161`).
15. **Ordres de travail** — `absente`. Demande : n°24 (`:161`).
