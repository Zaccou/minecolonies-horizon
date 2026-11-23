# MANQUANT — `src/colony_buildings`

Ce que le Java de `core/colony/buildings/` porte et que cette couche ne peut pas
exprimer, avec le chemin exact, ce qui manque et ce que ça bloque. Rien d'ici
n'est du code fictif : ce sont des trous assumés, chacun avec son coût.

La règle de lecture est celle du dépôt : **une ligne par capacité manquante**, et
si une capacité est *partiellement* exprimée, la ligne dit quelle moitié est là.

## 1. Le conteneur d'une hutte

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `core/colony/buildings/AbstractBuildingContainer.java` (229 l.) | `containerList`, `keepX` (ce que l'ouvrier garde), `priority`, `hasContainerPosition` | savoir où sont les coffres d'une hutte, donc le dépôt et le retrait d'objets. `rules::Hut` compte des **modules**, jamais des blocs |
| `:59-66` | la priorité de ramassage dans la liste de pick-up | l'ordre dans lequel un livreur vide une hutte |
| `core/colony/buildings/AbstractBuilding.java:1120-1146` | `getRequiredItemsAndAmount` (les objets gardés par niveau) | le calcul de ce qu'un ouvrier emporte ; `capacity` ne donne que le **nombre** de stacks (module four) |

## 2. Les listes et les recettes

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `modules/AbstractCraftingBuildingModule.java` (1 155 l.) | la liste de recettes elle-même : `recipes`, `disabledRecipes`, `customRecipes`, `setRecipe`, `switchRecipe`, `isRecipeCompatible` | **la seule chose qui manque vraiment au modèle** : `Capacity::Recipes` donne le nombre de recettes qu'une hutte accepte (2^niveau), pas *quelles* recettes. Il faut `crate::crafting` pour les tokens |
| `:147-151` | `canLearnRecipe` (refus silencieux au-delà du maximum) | la forme du refus ; `Refusal::Full` porte le nombre, pas la recette |
| `:187-260` | `isRecipeCompatibleWithCraftingModule`, les tags par métier (`CRAFTING_BAKER`, …) | dire si une recette *donnée* est acceptée ; `rules::Hut::may_craft` ne dit que « aucune avant le niveau 3 » pour le boulanger |
| `modules/ItemListModule.java` (162 l.) | le contenu des listes : `itemlist_fuel` (charbon + charbon de bois par défaut), `itemlist_ore`, `itemlist_sapling`, `itemlist_flower`, `itemlist_compostable` | filtrer un objet ; la couche dit qu'une liste existe et qu'elle n'a pas de plafond de niveau, pas ce qu'elle contient |
| `modules/RestaurantMenuModule.java` (266 l.) | les plats du menu, `FoodUtils.EDIBLE`, la valeur nutritive | ce que la taverne cuisine. `Capacity::MenuPerLevel` donne le **plafond d'ajout** (5/niveau, `:98`), `Hut::expected_stock` le stock gardé **de chaque plat** (`:212-215`). `may_add_menu_item` prend `edible: bool` en argument : le prédicat appartient à `crate::items::food`, pas à cette couche |
| `modules/MinimumStockModule.java:70-140` | la levée de requêtes qui maintient le stock minimal | le stock minimal est un **nombre** ici, pas un flux de requêtes : il faut `crate::requests` |

## 3. Les modules qui regardent le monde

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `modules/BuildingExtensionsModule.java` (311 l.) | `ownedExtensions`, l'assignation d'une parcelle | les champs du fermier (`capacity` = 1/niveau) et de la plantation (`ceil(niveau/2)`) sont comptés, pas **placés** |
| `modules/MinerLevelManagementModule.java` (292 l.) | `levels`, `MinerLevel`, l'init de structure d'un palier de mine | la profondeur d'une mine ; `miner_levels` est déclaré sans capacité |
| `modules/FurnaceUserModule.java` (147 l.) | la liste des fours trouvés dans le schéma | où sont les fours ; seule la quantité de carburant gardée (`64 × niveau`) est modélisée |
| `modules/BedHandlingModule.java` (111 l.) | la liste des lits | les lits d'une auberge ou d'une caserne ; `bed` est déclaré sans capacité |
| `modules/GraveyardManagementModule.java` (370 l.) | les tombes, leur dégradation, `Grave` | le cimetière ; `graveyard` est déclaré sans capacité |
| `modules/EnchanterStationsModule.java` (154 l.) | les bâtiments qu'un enchanteur peut relier | `enchanter_stations` est déclaré sans capacité |
| `modules/TavernBuildingModule.java` (442 l.) | l'apparition des visiteurs, le coût de recrutement (`RecruitmentItemsListener.getRandomRecruitCost`), la musique (`MAX_STORY`) | `Capacity::ThreePerLevel` donne le nombre de visiteurs (ligne 162), rien de leur venue |
| `modules/AbstractAssignedCitizenModule.java:154-164` | `serializeToView` (l'envoi au client) | rien ici : le port n'a qu'un côté |

## 4. Les réglages

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `modules/settings/*.java` (14 fichiers) | `SettingsModule`, les 8 types de réglage (`BoolSetting`, `IntSetting`, `StringSetting`, `BlockSetting`, `RecipeSetting`, `GuardTaskSetting`, `StringSettingWithDesc`, `BeakerCollectionSetting`…), leurs valeurs par défaut et leur sérialisation | `ModuleKey::is_settings` dit **quels** modules sont des pages de réglages (21 clés) ; il ne dit pas **quel** réglage chacune porte. Il faut les 25 `ISettingKey` déclarées à côté des bâtiments : `building` (`AbstractBuilding.java:108`), `useshears` (`:110`), `recipemode` (`modules/AbstractCraftingBuildingModule.java:77`), `breeding`, `milking_amount`, `stewing_amount`, `milking_days`, `milk_item` (`BuildingCowboy.java:64-79`), `fertilize` (`BuildingFarmer.java:69-70`), `fillblock`, `maxdepth` (`BuildingMiner.java:49-54`), `crushermode`, `dailylimit` (`BuildingCrusher.java:27-28`), `mode`, `buildmode` (`BuildingBuilder.java:42-43`), `replant`, `restrict`, `defoliate`, `dynamictreeharvestsize` (`BuildingLumberjack.java:56-59`), `guard_settings` (`AbstractBuildingGuards.java:68-76`), `kidspawn`, `enterleave`, `autohiring`, `autohousing`, `tape` (`BuildingTownHall.java:64-83`) |
| `modules/GuardPatrolModeSetting.java`, `GuardFollowModeSetting.java` | les valeurs énumérées d'un mode de patrouille et de suivi | régler une garde ; `ModuleKey::GuardSettings` est déclaré, pas configurable |

## 5. La recherche, à moitié

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `core/colony/managers/ResearchManager.java:135-140` | `getResearchEffectIdFrom(block)` appliqué à un **bloc** : le port n'a pas de bloc, donc `catalog::HutSpec::effect` écrit l'identifiant en dur (`blockhutlibrary`) | rien tant que la table est juste : 26 huttes sur 54 sont gatées, et un test vérifie que chaque identifiant existe dans `crate::research::effect` |
| `IResearchEffectManager.getEffectStrength` | l'état de recherche d'une colonie | `Capacity::with_research` et `Hut::research_gate` **prennent** la force en argument ; le port a l'arbre (`crate::research`) mais pas de colonie qui le porte |
| `AbstractBuilding.java:786-800` | `requestUpgrade` refusé faute de recherche | **résolu ailleurs** : `Hut::may_upgrade` porte les deux tests de recherche, et l'**ordre** (BUILD/UPGRADE/`WARNING_NO_UPGRADE`, `:803-814`) est déjà écrit dans `crate::building::behaviour::amelioration::check` (`:280-380`, avec `ParentLevelAhead`). Cette couche ne redit ni l'un ni l'autre |

## 6. Les gardes, en dehors du module

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `core/colony/buildings/AbstractBuildingGuards.java` (800+ l.) | cibles de patrouille, `guardBuildingNear`, `requiresManualTarget`, les multiplicateurs de rayon | le comportement d'une garde ; `rules::Hut` ne donne que son rayon de chunk |
| `workerbuildings/BuildingBarracks.java:162-185` | le rayon de la caserne dépend du **niveau de chacune de ses tours** (3 si toutes ≥ 4, sinon 2, et 3 quand la liste est vide) et rend **0** tant qu'elle n'est pas construite (`:164-167`) | **résolu** : `rules::barracks_claim_radius(niveau, &[niveaux])` prend les deux en argument et rend 0, 3 ou 2. `claim_radius(kind, level)` rend 0 ou 2, le plancher, parce qu'un seul bâtiment ne connaît pas ses tours |
| `workerbuildings/BuildingBarracksTower.java:95-99` | la tour de caserne rend **toujours 0** | modélisé : `claim_radius(BarracksTower, _) == 0` |
| `workerbuildings/BuildingTownHall.java:182-202`, `workerbuildings/BuildingGateHouse.java:75-84` | deux tables de portée supplémentaires | modélisées : `town_hall_claim_radius`, `gate_house_claim_radius`. La porte n'a **aucune** marche au-dessus de 3 (`default -> 0`) parce qu'elle s'arrête elle-même au niveau 3 (`:34`, `:55-58`) |
| `core/colony/buildings/AbstractBuilding.java:637-646` | `getAllAssignedCitizen` agrège les citoyens de **tous** les modules d'assignation | modélisé comme donnée : `rules::StaffPool` dit quels modules comptent le total du bâtiment (11 de garde + les 2 de la mine) au lieu de leur propre liste |
| `workerbuildings/BuildingGateHouse.java:98-107` | `getBuildingLevelEquivalent` (1→1, 2→3, 3→5, sinon 0) | **résolu** : `rules::level_equivalent(kind, level)` et `Hut::level_equivalent()`, avec `ICommonBuilding.java:42-45` pour le défaut. Reste à **raccorder** : `crate::jobs::tool::max_equipment_level` reçoit le niveau brut, donc une porte au niveau 2 répond 2 au lieu de 3 ; `getBonusVision`/`getBonusHealth` de la porte (`:86-95`) ne sont pas portés |
| `workerbuildings/BuildingGateHouse.java:62-72` | `getMaxEquipmentLevel` de la porte arrive par `getBuildingLevelEquivalent()` | partiel : la formule générique est dans `crate::jobs::tool` ; la surcharge de la porte (équivalent, puis `- WOOD_HUT_LEVEL`) n'y a pas de détour, faute d'équivalent dans l'entrée |
| `workerbuildings/BuildingGateHouse.java:175-188` | `setBuildingLevel` et `destroy` préviennent le `ConnectionManager` | absent : il n'y a pas de gestionnaire de connexions dans le port |
| `workerbuildings/PostBox.java:70-74` | `getBuildingLevel()` rend **toujours 1**, quel que soit le niveau stocké | absent, et sans effet observable : un postbox est construit au niveau 1, et `seats` refuse de toute façon une hutte qui ne tient pas debout |
| `workerbuildings/BuildingBarracksTower.java:104-150` | le lien tour → caserne (`setBarracks`, `TAG_POS`) et le refus de dépasser la caserne | `crate::building::Requirements` porte déjà un `ParentRule::Inside(Barracks)` ; le lien *réciproque* (la caserne connaît ses tours) n'est nulle part |

## 7. Les vues

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `core/colony/buildings/moduleviews/` (40 fichiers) + `views/AbstractBuildingView.java` | tout le côté client : `serializeToView`, `RequestTaskModuleView`, `MinerAssignmentModuleView`, `CombinedHiringLimitModuleView`, `StudentBuildingModuleView`… | `ModuleKey::is_view_only` nomme les 8 producteurs **sans moitié serveur** ; il ne dit pas ce que leur fenêtre affiche |
| `moduleviews/FloristFlowerListModuleView.java:48-68` | les trois refus du filtre à fleurs sont **côté client** en Java (`TOO_LOW_LEVEL_TO_FILTER_FLORIST` `:50-56`, `TOO_MANY_FILTERED_BELOW_LVL4_FLORIST` `:58-63`, `TOO_MANY_FILTERED_FLORIST` `:64-68`) | le port les remonte dans `rules::Hut::may_filter_flower` parce qu'il n'a pas de second côté, les trois dans l'ordre de Java. C'est une règle client déplacée serveur, et c'est écrit ici pour que ça ne se perde pas |
| `workerbuildings/BuildingFlorist.java:168-187` | `getPlantablesForBuildingLevel` : 0-1 → pavot et pissenlit seulement, 2 → `#minecraft:small_flowers`, 3-5 → tout | **absent** : il faut le registre d'objets et le tag, qui ne sont pas dans cette couche. C'est une seconde formule de niveau du fleuriste, distincte du filtre (`may_filter_flower`) |

## 8. Ce que la couche ne redit pas, exprès

| Sujet | Où c'est déjà | Pourquoi pas ici |
| --- | --- | --- |
| les 58 modules d'ouvrier (métier, deux compétences, pluie, nombre de têtes) | `crate::jobs::employment` | une table, un endroit à corriger ; `capacity::capacity_on` la **lit**, et un test tient les deux d'accord |
| le niveau, l'étape, le parent, la pose, le module en double | `crate::building` (`instance`, `requirements`) | `Refusal::Building` réexpédie le refus tel quel, pour qu'une règle garde un seul nom |
| **l'ordre d'agrandissement** : BUILD d'une hutte au niveau 0 dont le parent est construit, UPGRADE tant que le parent n'est pas rattrapé, `WARNING_NO_UPGRADE` sinon (`AbstractBuilding.java:803-814`) | `crate::building::behaviour::amelioration::check` (`:291-380`) et `Standing::check_upgrade` (`ParentLevelAhead`) | réécrire la moitié « ordre » ici en aurait fait une deuxième vérité. `Hut::may_upgrade` ne porte que la moitié « recherche + plafond du type », et le dit dans son commentaire |
| le plafond par type (5, une porte et une taverne à 3, un postbox et les deux carrières à 1, un stash à 0) | `crate::building::behaviour::max_level` | `catalog::HUTS` est une table `const` et `behaviour::max_level` n'est pas `const fn` : les deux existent, et un test de `catalog` les tient égaux sur les 54 types |
| **les six tables de rayon de chunk** (`AbstractBuilding.java:654-667` + les 5 surcharges) | `crate::building::behaviour::claim_radius`, `claim_radius_with_towers` | même raison : un appelant des règles de niveau n'a pas de hutte à interroger. Les deux copies existent, et un test de `rules` les compare sur les 54 types × 6 niveaux plus quatre jeux de tours — c'est cette comparaison qui manquait quand la caserne répondait 2 au lieu de 0 |
| les outils et leur niveau par palier de hutte | `crate::jobs::tool` | `getMaxEquipmentLevel` n'est pas retraduit ici ; cf. §6 pour l'écart de la porte |
| les 106 effets de recherche et leurs échelles | `crate::research::effect` | les portes de cette couche les **nomment**, un test vérifie qu'elles existent |
| **ce qui est sauvegardé** d'une hutte : `type`, `isBuilt`, `building_modules` (un compound par clé de module), `customName`, `prestige` (`AbstractBuilding.java:370-392`, `NbtTagConstants.java:15`, `:75`, `:140`) | `crate::building::instance` (`to_compound`/`from_compound`, `KEY_MODULES = "building_modules"`) | cette couche n'a **aucun état** : elle ne lit que le niveau d'un enregistrement, donc elle ne sauvegarde rien. Deux clés sont propres au port et déclarées là-bas : `level` dans le compound d'un module et `worker` sur la hutte |

## 9. Une prémisse du brief qui était fausse

Le brief demandait « module → **niveau de déblocage** ». Java n'a pas de niveau
de déblocage de module : `BuildingEntry.produceBuilding` enregistre **tous** les
modules de l'entrée, sans test de niveau
(`api/colony/buildings/registry/BuildingEntry.java:139-145`). Ce que le niveau
change est le **contenu** (une capacité de 0, 1, 2^niveau…), plus deux
capacités à seuil (tri de l'entrepôt au niveau 3, types d'artisanat du boulanger
au niveau 3), la **marche d'escalier** du filtre à fleurs du fleuriste (rien en
0-1, une fleur en 2-3, cinq en 4, illimité en 5) et deux portes de recherche
(marksman, huscarl). `colony_buildings::Gate` nomme ces quatre conditions, et un
test vérifie qu'aucune ne décide de l'**existence** d'un module.

## 9bis. Les autres formules de niveau de `core/colony/buildings/`, et où elles sont

Relevé exhaustif des `getBuildingLevel()` multipliés, mis en puissance, plafonnés
ou transposés dans le paquet, à la date de l'audit : **21 expressions**, dont
**15 portées** par cette couche et **6 nommées plus bas** comme absentes. Les deux
formules de fabrique `(b) -> …` de `BuildingModules.java:406` et `:411` sont dans
le compte.

| Formule Java | Où | État dans le port |
| --- | --- | --- |
| `level × 5 × (1 + minimumstockmultiplier)` | `MinimumStockModule.java:60` | `Capacity::StockPerLevel` |
| `level × 5` (plafond d'ajout du menu) | `RestaurantMenuModule.java:98` | `Capacity::MenuPerLevel` (les deux menus) |
| `level` et `1` (stock par plat, `getExpectedStock`) | `RestaurantMenuModule.java:212-215`, `BuildingModules.java:86`, `:89` | `capacity::expected_stock`, `Hut::expected_stock` |
| `2^level × (1 + recipesmultiplier)` (×5 si `canLearnManyRecipes`) | `AbstractCraftingBuildingModule.java:174-178`, `:87` | `Capacity::Recipes` / `ManyRecipes` |
| `level × 2` | `CourierAssignmentModule.java:100` | `Capacity::TwiceLevel` (via `jobs::employment`) |
| `level > 0 ? 4 : 0` | `TavernBuildingModule.java:97-106`, `TavernLivingBuildingModule.java:15-18` | `Capacity::FlatWhenBuilt(4)` |
| `3 × level` | `TavernBuildingModule.java:162` | `Capacity::ThreePerLevel` |
| `max(prev, level)` | `HomeBuildingModule.java:21` | `Capacity::PerLevel` (la valeur par hutte ; le pli de colonie n'est pas ici) |
| `STACKSIZE × level` | `FurnaceUserModule.java:95` | `Capacity::KeptStacksPerLevel(64)` |
| `ceil(level / 2)` + 1 si `plantationlarge` | `BuildingPlantation.java:248-251` | `Capacity::HalfLevel` |
| `level` (champs du fermier) | `BuildingFarmer.java:283` | `Capacity::PerLevel` |
| `level² × 16` / `× 64`, `Integer.MAX_VALUE` au niveau 5 | `BuildingCrusher.java:88-96`, `BuildingSifter.java:80-88` | `Hut::daily_limit` |
| `2 × level` (élève et étudiant) | `BuildingModules.java:406`, `:411` | `Capacity::TwiceLevel` (via `jobs::employment`) |
| `getClaimRadius(level)` (6 tables) | `AbstractBuilding.java:654-667` + les 5 surcharges | `rules::claim_radius` |
| `1 → 1, 2 → 3, 3 → 5` | `BuildingGateHouse.java:98-107` | `rules::level_equivalent` |
| `PATROL_BASE_DIST + level × PATROL_DISTANCE` | `AbstractBuildingGuards.java:487` | **absent** : la distance de patrouille d'une garde |
| `level × BONUS_HEALTH_PER_LEVEL` | `AbstractBuildingGuards.java:675` | **absent** : PV bonus d'une garde |
| `BASE_VISION_RANGE + level × VISION_RANGE_PER_LEVEL` | `AbstractBuildingGuards.java:708` | **absent** : vision bonus d'une garde |
| `(6000 / level) × citoyens / maxCitoyens` | `TavernBuildingModule.java:166` | **absent** : le délai avant un nouveau visiteur |
| `getPlantablesForBuildingLevel(level)` | `BuildingFlorist.java:168-187` | **absent** : cf. §7 |
| `getBuildingLevel() × 2` (nourriture gardée) | `AbstractBuilding.java:1136` | **absent** : `alterItemsToBeKept` de la nourriture |

Les cinq dernières lignes sont des règles de `core/colony/buildings/` que le port
n'a pas ; aucune n'est dans cette couche parce que chacune demande un monde (une
cible de patrouille, une entité, un registre d'objets) ou un tick de colonie. Ce
sont des trous, pas des oublis silencieux.

## 10. Le journal d'expédition (`expedition_log`)

`core/colony/buildings/modules/expedition/ExpeditionLog.java` (402 l.) est porté
en entier — les six états, les deux stats, les sept champs, les règles de
`reset`/`setStatus`/`setCitizen`/`setKilled`/`addMob`/`addLoot`, et les deux
formats. Ce qui suit est ce que le port **ne peut pas** représenter, chaque ligne
avec le chemin Java, ce qui manque et ce que ça coûte. Chaque cas est refusé par
un nom de `expedition_log::Refusal`, jamais contourné.

### 10.1 `ItemStorage` n'existe pas dans le port

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `api/crafting/ItemStorage.java` (337 l.) | le type lui-même : un `ItemStack` + un `amount` + **deux drapeaux de comparaison** (`ignoreDamage`, `ignoreNBT`) qui changent ce que « le même objet » veut dire (`:260-266`) | `:66` `Map<ItemStorage, ItemStorage>` et `:220-231` `addLoot`. Le port le remplace par `Loot { stack, amount }` et compare **l'objet et ses composants** (`same_loot`), ce qui est `ItemStorage.equals` quand les deux drapeaux sont faux. `ignoreDamage`/`ignoreNBT` à vrai sont refusés (`Refusal::LootMatchNotExact`), parce que `addLoot` ne les écrit jamais faux→vrai (`:224` construit `new ItemStorage(stack)`, `ItemStorage.java:113-118`) |
| `api/util/ItemStackUtils.java:483-486` | `getSize(stack)` = `stack.getCount()`, et `isEmpty` | rien : le port lit `ItemStack::count` et `ItemStack::is_empty` (`network/common.rs:618-621`) |
| `:225-229` | `merge` qui **mute** la valeur déjà dans la map (`o.setAmount(o.getAmount()+n.getAmount())`) et laisse la clé telle quelle | rien d'observable : le port additionne dans `Loot::amount` et garde la clé normalisée à `count = 1` |

### 10.2 L'« id » que Java écrit est un id d'entité, pas un id de citoyen

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `:145` `this.id = citizen.getId()` | `AbstractEntityCitizen` **ne redéfinit pas** `Entity.getId()` (aucun `public int getId()` dans la classe, vérifié sur l'arbre) : c'est l'id réseau de l'entité, qui ne survit ni à un rechargement ni à la mort (`:157` le remet à 0) | se raccorder à `crate::colony::Citizen` (id de `CitizenData`). Le port garde les deux champs **comme Java les écrit** (`id`, `name`) et n'invente pas de couple (id, nom) résoluble. La correction serait côté Java : `citizen.getCitizenData().getId()` (`CitizenData.java:510`) |
| `:113` « does not reset when killed » | la paire (id 0, nom présent) n'est pas une identité | `ExpeditionLog::name()` reste lisible après `set_killed`, et `id()` vaut 0 : c'est le comportement Java, un test le tient |

### 10.3 `EntityType<?>` et le registre des entités

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `:65` `Map<EntityType<?>, Integer>`, `:261` `ForgeRegistries.ENTITY_TYPES.getKey(...)`, `:310` `getValue(type)` | le registre, donc la résolution nom → type | `addMob`/`getMobs`. Le port garde un **nom de registre validé** (`MobKind`, même contrôle de charset que `inventory::ItemName`) et le rend trié. Différence observable : Java **jette** un nom valide mais inconnu du registre (`:311-314`, `if (entityType != null)`), le port ne peut pas le savoir et le garde |
| `:309` `new ResourceLocation(mob.getString(TAG_TYPE))` | `ResourceLocation` | un nom inanalysable **lève** hors de `deserializeNBT` en Java (rien ne l'attrape) ; le port refuse par `Refusal::UnparsableName` — c'est le seul refus de ce module qui n'est **pas** une invention du port |

### 10.4 `FriendlyByteBuf`

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `:330-401` `serialize`/`deserialize(FriendlyByteBuf)` | `FriendlyByteBuf`, `writeVarInt`, `writeUtf`, `writeDouble`, `writeItem`, `writeRegistryIdUnsafe` | rien de bloquant : la convention du dépôt est qu'un message est un `Compound` (`network/common.rs:15-19`), donc `to_compound`/`from_compound` écrivent les mêmes champs dans un compound. Deux écarts assumés : l'état est écrit par **nom** et non par `ordinal()` (`:332`, `:367`, pour la raison de `RequestState.java:84-90`), et l'ordre des mobs est trié au lieu d'être celui d'une `HashMap` (`:348`) |
| `:367` `Status.values()[buf.readVarInt()]` | la lecture par ordinal | Java lève `ArrayIndexOutOfBoundsException` sur un ordinal inconnu ; le port refuse par `Refusal::UnknownStatus`, qui est le même refus que côté fichier |
| `:350`/`:387` `writeRegistryIdUnsafe` | l'id numérique d'un type d'entité | remplacé par le nom (`:261` fait déjà cette traduction côté fichier) |
| `ExpeditionLogModule.serializeToView` (`:46-56`) | l'enveloppe du message et le verrou de recherche (`research == null \|\| getEffectStrength(research) > 0`) | **non porté ici** : la porte est déjà `colony_buildings::gate(NetherWorker, NetherWorkerExpedition) = Gate::Research("netherexpeditionlog")`, et une seconde copie de la condition serait une deuxième vérité. `ExpeditionLogModuleView.java` (`unlocked` + `log.deserialize`) est du côté client, absent du port comme les 40 autres vues |

### 10.5 Un seul type de nom de registre, et un seul module NBT

| Ce qui est dupliqué | Où c'est déjà | Ce qu'il faudrait |
| --- | --- | --- |
| le contrôle de charset d'un nom de registre | `inventory::ItemName` (`src/inventory/stack.rs:33-54`) et maintenant `expedition_log::MobKind` | un `RegistryName` dans `crate::base::ident`, pour qu'un mob ne soit pas un `ItemName` et qu'il n'y ait pas deux vérifications |
| les lectures tolérantes de `CompoundTag` (`getInt`, `getString`, `getDouble`, `getBoolean`, `getCompound`, `getList`) | `requests::nbt`, `persistence::nbt`, `manager_07::nbt`, et les cinq fonctions privées de ce module | un seul module public (`crate::base::nbt` ?) : les trois premiers sont privés, donc un frère ne peut pas les nommer, et `network::common` refuse là où un fichier doit répondre un défaut |

### 10.6 Ce que le Java écrit et que ce port ne relit pas

| Chemin Java | Ce qui manque | Ce que ça bloque |
| --- | --- | --- |
| `:284-289` `StandardFactoryController.deserialize`, branche `Type` (nom de classe) quand `NType` est absent | la résolution d'une fabrique par nom de classe | une sauvegarde antérieure au schéma d'ids n'est pas lue : `Refusal::UnknownLootType { id: None }`. Aucune ligne de MineColonies n'écrit plus `Type` — `serialize` écrit toujours `NType` (`:266-267`) |
| `ItemStack.save`'s `tag` | rien : le patch de composants est **gardé** (`network::common::ItemStack::data`) et réécrit tel quel dans `tag` | — |
| `:79` `this.equipment = Collections.emptyList()` contre `new ArrayList<>()` (`:64`) | rien d'observable | — |
| `:322` `loot.put(storage, storage)` sur une ligne écrite **deux fois** | `HashMap.put` garde l'**ancienne clé** et ne remplace que la valeur, et `getLoot()` trie le `keySet` (`:211-213`) : un serveur Java afficherait le montant de la **première** ligne | rien de bloquant : Java n'écrit jamais deux lignes pour la même entrée (`serializeNBT` itère la map, `:267-272`), et le port remplace la ligne entière (montant de la seconde). C'est écrit sur `put_loot` |
| `addLoot` avec un `ItemStack.EMPTY` | Java stocke une ligne `air × 0` (`ItemStorage(EMPTY)` est vide mais reste une clé) | le port **saute** la pile vide : c'est un écart de comportement, pas un manque d'API, et il est écrit sur `add_loot` |

