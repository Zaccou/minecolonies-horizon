# MANQUANT — `src/util_api`

Ce que les 35 fichiers de `api/util` (11 114 lignes) et les 22 de `api/util/constant/`
(4 936 lignes) demandent et que ce module **ne peut pas** écrire : une poignée du jeu, un type
Forge, un objet vanilla hors du dépôt de référence, ou une API que le SDK pinné n'exporte pas.
Pour chaque entrée : **ce que je voulais faire**, **pourquoi ce n'est pas ici**, et **ce qu'il
faudrait**.

Rien de ce qui suit n'est écrit en code fictif. Ce qui *a* été porté est dans les dix modules
voisins, et la ligne dit où.

---

## 1. Les trois inventaires — 4 768 lignes, le tiers de la mission

**Fichiers :** `InventoryUtils.java` (3 518), `ItemStackUtils.java` (1 001),
`InventoryFunctions.java` (249).

**Ce que je voulais faire.** `InventoryUtils` est fait de **142** méthodes `public static` qui
prennent toutes un `IItemHandler` (Forge) ou un `IBuilding` et lisent ses slots :
`getItemCountInItemHandler`, `hasBuildingEnoughElseCount`, `openSlotCount`, `isBuildingFull`, `transferItemStackIntoNextFreeSlotInItemHandler`…

**Pourquoi ce n'est pas ici.** Un handler est une **poignée**, pas une donnée : il lit et écrit un
inventaire vivant. Le port a déjà la moitié qui est une décision — `crate::inventory::slots`
(insertion, extraction, comptage, premier slot d'un item), `crate::inventory::stack` (une pile,
son plafond), `crate::inventory::engine` (lecture et réécriture d'une rangée de slots par le
`Host`) — et `ai/facts.rs` y renvoie déjà (`:291`, `:296`, `:358`, `:385`). Un second
`InventoryUtils` en Rust serait un second compteur là où un seul suffit.

**Ce qu'il faudrait.** Rien pour la partie arithmétique : elle est écrite. Pour les 40 méthodes qui
traversent un **bâtiment** (`getItemCountInBuilding`, `isBuildingFull`), il faut que
`crate::colony_buildings` expose ses conteneurs de stockage comme une liste de `Slot`s — c'est le
même trou que `colony_buildings/MANQUANT.md` §2, et il se ferme d'un côté ou de l'autre, pas des
deux.

`ItemStackUtils` est dans le même cas, à une exception près : ses trois prédicats de four
(`hasBrewableAndNoFuel`, `hasFuelAndNoBrewable`, `hasNeitherFuelNorBrewable`) sont déjà portés
**deux fois** — `ai_work_01/facts.rs:143-169` et `ai_work_03/facts.rs` — et le second cite le
premier. Le reste lit `stack.getTag()`, un NBT de pile que le SDK donne (`ItemStack`) mais qu'une
règle ne peut pas lire sans la pile.

---

## 2. Les positions et le monde — `BlockPosUtil`, `WorldUtil`, `EntityUtils`

**Fichiers :** `BlockPosUtil.java` (1 243), `WorldUtil.java` (449), `EntityUtils.java` (336),
`ColonyUtils.java` (196), `ChunkLoadStorage.java` (353), `ChunkCapData.java` (120).

**Ce que je voulais faire.** `BlockPosUtil` est le fichier le plus utilisé du mod : chaque distance
(`getDistanceSquared`, `getDistance2D`, `distManhattan`), `isInArea`, la lecture et l'écriture d'une
position en NBT (`read`/`write`, `:42-64`), et une dizaine de scans (`getFirstBlockInRange`,
`findRandomLand`…).

**Pourquoi ce n'est pas ici.** Les distances **sont** portées, dans `crate::base::geom` (sept
fonctions, `dist_sqr` garde le détecteur de débordement de Java `:410-415`), et la boîte de
`isInArea` est `base::geom::BlockBox`. La lecture NBT est portée dans `crate::blueprint`, qui cite
les mêmes lignes (`format.rs:117`, `structure_nbt.rs:102`). Le scan en cube est désormais
`crate::util_api::utils::block_in_range`, avec la cellule lue par une fermeture. Ce qui reste
demande un `BlockGetter`/`Level` — donc le `Host`, et un état de monde qu'une règle ne tient pas.

`WorldUtil` et `EntityUtils` sont pires : `WorldUtil.getBestSpawnPoint` ouvre un `ServerChunkCache`
et un `ChunkHolder` ; `EntityUtils` manipule des `LivingEntity` (regarder, pousser, équiper).

**Ce qu'il faudrait.** Pour `BlockPosUtil`, rien : ce qui est portable l'est. Pour les deux autres,
un `Host` de niveau « monde » (`Host::block_state_at`, `Host::entity_of`), et surtout **une raison** :
le port n'a jusqu'ici jamais eu besoin de spawner un raid ni de pousser une entité, et `camps` +
`entity_mobs` calculent déjà ce qu'ils peuvent sans.

---

## 3. Les structures — deux handlers et un drapeau

**Fichiers :** `CreativeBuildingStructureHandler.java` (185), `LoadOnlyStructureHandler.java` (72),
`IHasDirty.java` (20).

**Ce que je voulais faire.** Les deux handlers appliquent un `Blueprint` (Structurize) à un monde :
poser les blocs, remplacer les entités, garder la liste des blocs posés pour pouvoir annuler.
`IHasDirty` est une interface à deux méthodes (`setDirty`, `isDirty`) que la moitié du mod
implémente.

**Pourquoi ce n'est pas ici.** Un `Blueprint` **est** porté — `crate::blueprint` le lit, le
convertit et le pose (`placement`) — mais un handler est la boucle qui écrit dans le monde, et
`placement` la possède déjà. Un second handler ici compilerait contre un `Blueprint` qu'il ne peut
pas poser. `IHasDirty` n'a pas d'équivalent : le port ne marque rien de « sale », il **rend** le
changement à son appelant (`base::claims` le dit pour la capability de chunk : `base/mod.rs`).

**Ce qu'il faudrait.** Rien pour `IHasDirty`. Pour les handlers, ce que `placement` demande déjà :
une écriture de bloc par lot, et un `LevelRef`.

---

## 4. Le texte et le son — 2 269 lignes qui sont du contenu

**Fichiers :** `MessageUtils.java` (408), `SoundUtils.java` (365), `WindowConstants.java` (1 195),
`TranslationConstants.java` (891), plus `constant/translation/`.

**Ce que je voulais faire.** `MessageUtils` construit des `Component` cliquables (un bouton « ici »
qui téléporte), `SoundUtils` envoie un `ClientboundSoundPacket` au joueur le plus proche, et les
deux fichiers de constantes sont des **clés de traduction** (`"com.minecolonies.coremod.…"`).

**Pourquoi ce n'est pas ici.** Une clé de traduction n'est pas une règle : c'est une ligne de
`assets/minecolonies/lang/en_us.json`, c'est-à-dire du **contenu**, qui se copie verbatim et ne
s'écrit pas en Rust. `Component` existe côté SDK (`mod_api` exporte `text`), mais un message
cliquable a besoin d'un `ServerPlayer` pour l'envoyer. Les écrans du port (`ui_window_*`) portent
déjà leurs propres clés.

**Ce qu'il faudrait.** Pour les clés : rien, elles vivent dans le pack de langue. Pour les sons : le
`Host` a `SoundPlay` (`exports/built.rs:7`), donc un `play_at(player, sound)` est **possible** — mais
`SoundUtils.playSoundAtCitizen` choisit le son d'après `ICitizenData`, un objet vivant, et ce choix
est déjà dans `citizens`.

---

## 5. Ce que le SDK pinné ne donne pas aux règles écrites ici

Cinq entrées, chacune nommant la ligne du SDK qui manque.

| Ce que je voulais faire | Pourquoi c'est impossible | Ce qu'il faudrait |
| --- | --- | --- |
| identifier `Shapes.block()` / `Shapes.empty()` par **identité** (`ShapeUtil.java:24`, `:30`) | `VoxelShape` existe (`horizon-core/src/geometry/shape.rs:33`) mais `mod_api` ne l'exporte pas : les exports nomment `BlockShapes` (des boîtes), pas la forme | rien : `util_api::shapes` teste « une seule boîte pleine » et « aucune boîte », qui sont les deux réponses de l'identité sur la représentation que le SDK donne |
| tourner une tête de `rotateTowards(current, target, maxStep)` (`LookHandler.java:55`) | `Mth.rotateTowards` est vanilla, absent de `minecolonies-src` | `util_api::look::yaw_towards` rend l'angle **cible** et laisse le pas au demandeur ; un `Host` de rotation n'existe pas et n'est pas demandé |
| parcourir `BlockPos.spiralAround(...)` (`Pond.java:48`) | vanilla ; un seul appel dans tout `minecolonies-src`, donc aucune source à citer | `util_api::pond::check_pond` prend les colonnes dans l'ordre du demandeur. **L'ordre est observable** (la coupure à 30 %), donc un port qui l'inventerait changerait la réponse : c'est au demandeur de fournir la spirale, ou au SDK d'exporter un `spiral_around` |
| connaître la couleur de feu d'artifice d'un `DyeColor` (`FireworkUtils.java:78`) | `DyeColor.getFireworkColor()` est une donnée vanilla, hors du dépôt de référence | `util_api::firework::Explosion::colours` porte des **indices** ; les noms sont déjà dans `ui_window_01::banner::DYES` (16, ordre de déclaration), et la table RGB demanderait d'inventer 16 entiers |
| savoir si un état de bloc **a** une propriété (`BlockStateUtils.java:99`) | une définition de bloc est côté `Host` : `BlockStates::definition(BlockKey)` (`horizon-mod-vocab/src/block/block_states.rs:154`), qu'un module sans `Host` ne peut pas appeler | `util_api::states` travaille sur `blueprint::format::BlockState`, dont la carte de propriétés **est** la réponse ; `BlockStates::matches` (`:161`) reste la voie du `Host` pour une comparaison contre un état vivant |

---

## 6. Ce qui n'a rien à porter — six fichiers et demi

| Fichier | Lignes | Pourquoi rien |
| --- | --- | --- |
| `CompatibilityUtils.java` | 49 | trois méthodes d'une ligne (`entity.level()`, `world.addFreshEntity`), un shim 1.10 → 1.15 que le port n'a jamais eu à traverser |
| `Log.java` | 36 | un `LogManager.getLogger` — le port n'a pas de façade de log, et n'en veut pas une dans une règle |
| `ReflectionUtils.java` | 64 | réflexion Java (`TypeToken.getTypes`, `Field.setAccessible`) : sans objet en Rust |
| `TypeConstants.java` | 74 | des `TypeToken<…>` — l'équivalent d'une liste de `TypeId` Java ; le registre du port est `model_registry` |
| `Suppression.java` | 118 | des noms d'avertissements Sonar (`"squid:S1166"`) |
| `NameConstants.java` | 5 | vide : la Javadoc annonce « Array of male first names » et le corps ne déclare rien. Les noms vivent dans `data/` |
| `MathUtils.java` | 66 | déjà dans `base::geom` : `square` est `n * n`, `twoDimDistance` est `dist_2d` (le `hypot` est conservé), `clamp` garde l'ordre d'imbrication de Java |
| `NBTUtils.java` | 60 | trois flux sur un `ListTag` : `blueprint::nbt` lit déjà les listes, et un itérateur de `Tag` est un `Vec` |

---

## 7. Les constantes qui vivent déjà chez leur module

Une constante n'est pas une donnée partagée par nature : elle appartient au module qui la lit.
La recopier ici créerait une deuxième réponse. Les 22 fichiers de `constant/` se répartissent
donc ainsi — **et cette répartition est la raison pour laquelle ce module porte dix fichiers et
non trente-cinq** :

| Constante | Où elle est déjà |
| --- | --- |
| `Constants.BLOCKS_PER_CHUNK`, `HALF_BLOCK`, `SLIGHTLY_UP` | `base::constants` |
| `Constants.TICKS_*`, `GLOW_EFFECT_DURATION` | `util_api::time` (porté ici) |
| `Constants.STACKSIZE` | `items::STACKSIZE` (`items/mod.rs:326`, même source `:23`) |
| `Constants.SLOT_PER_LINE` | `tile_entities::rack::SLOT_PER_LINE` (`:38`, `:163`) |
| `Constants.RESULT_SLOT`, `SMELTABLE_SLOT`, `FUEL_SLOT` | `ai_work_03::facts` et `ai_work_03::smelter` |
| `Constants.INGREDIENT_SLOT`, `BREWING_FUEL_SLOT` | `ai_work_01::facts` et `ai_work_01::brewing` |
| `InventoryConstants` (18 valeurs de mise en page) | `ai_work_01`/`ai_work_03` pour les slots, `ui_window_*` pour les offsets |
| `EquipmentLevelConstants.TOOL_LEVEL_*`, `ARMOR_LEVEL_*` | `jobs::tool`, `items::tools`, `plantation_specific::tool` |
| `ColonyConstants` (les 7 intervalles, l'heure) | `util_api::time` ; `NO_COLONY_ID` est dans `base::constants` |
| `ColonyConstants.SMALL_HORDE_*`, `ARCHER_BARBARIANS_MULTIPLIER` | `entity_mobs_behaviour::facts`, `manager_03::raid` |
| `ColonyConstants.MAX_COLONY_EVENTS` | `manager_04::events` |
| `BuildingConstants.DEFAULT_REQUIRED_SORT_LEVEL` | `colony_buildings::rules` |
| `BuildingConstants.NO_WORK_ORDER`, `MIN_SLOTS_FOR_RECOGNITION` | **aucun** : le port n'a pas de « pas de work order » (-1) ni de seuil de reconnaissance de stockage ; à écrire dans `manager_08`/`colony_buildings` le jour où la question se pose |
| `HappinessConstants` | `citizens::happiness::modifier`, `citizen_handlers::happiness` |
| `PathingConstants.MAX_JUMP_HEIGHT` | `base::constants`, `entity_pathfinding::parity` |
| `SchematicTagConstants` | `util_api::tags` (les 20) + `ai_work_09::plantation_specific::TAGS` (les 26) |
| `StatisticsConstants` | `util_api::stats` (les 62) + `advancements::stats` (les 8 qui y étaient déjà) |
| `TagConstants` (45 tags de bloc/item) | `data/minecolonies/tags/blocks/` (16) et `items/` (73) |
| `DamageSourceKeys` (47 clés) | `data/minecolonies/damage_type/` (47 fichiers) |
| `NbtTagConstants` (307 clés) | chaque module nomme les siennes et cite sa ligne (`advancements::stats:49-57`) |
| `SerializationIdentifierConstants` (61 short) | **aucun** : ce sont les identifiants de fabrique du système de requêtes, un registre que le port n'a pas (`requests` porte les types, pas les identifiants de sérialisation) |
| `WindowConstants`, `TranslationConstants` | les clés de `assets/`, c'est-à-dire du contenu (§4) |
| `CitizenConstants`, `GuardConstants`, `UndertakerConstants`, `RSConstants` | leurs modules (`citizens`, `manager_02`, `entity`, `requests`) — **mesure non refaite fichier par fichier** par cette session, contrairement aux lignes ci-dessus |

---

## 8. Une prémisse du brief qui est fausse, avec les chiffres

Le brief présente `DamageSourceKeys.java` et `TagConstants.java` comme des tables de constantes à
porter. Le premier l'est **entièrement en contenu**, le second aux **38/45** :

- `data/minecolonies/damage_type/` : **47 fichiers**, exactement les 47 `ResourceKey` de
  `DamageSourceKeys.java:11-58` (`ls | wc -l` = 47, et l'inventaire est dans
  `entity_mobs/MANQUANT.md` §2.1 : 4 génériques + 7 mécaniques + 21 raids + 15 camps) ;
- `data/minecolonies/tags/` : **16 tags de bloc**, **73 tags d'item**, **5 d'entité** et **4 de
  biome**. Sur les 45 `ResourceLocation` de `TagConstants.java:13-57`, **38 sont des fichiers du
  pack** (vérifié nom par nom : `decoblocks`, `pathblocks`, `compostables`, `coldbiomes`,
  `raiders`…).

Ce que le mod appelle « `minecolonies:pathblocks` » est donc un **fichier JSON du pack**, pas une
constante Rust : un port qui écrirait `pub const PATHBLOCKS: &str = "minecolonies:pathblocks"`
ajouterait une troisième source pour la même chaîne, et c'est exactement ce que la règle 6 du brief
interdit.

**Les sept qui manquent sont `tier0blocks` … `tier6blocks`**, et leur absence est déjà expliquée
ailleurs : ce sont les tags d'`IForgeTier`, que `TierSortingRegistry` construit au démarrage — donc
une donnée qui n'existe dans aucun fichier du dépôt de référence (`src/util/MANQUANT.md` §2 le dit
pour `WorkerUtil.getCorrectHarvestLevelForBlock`). Les écrire ici demanderait d'inventer la liste
des blocs de chaque palier.

**Le seul reste vrai de `TagConstants` est `:59-73`** : les quinze noms de métier de fabrication
(`baker`, `blacksmith`, `dyer_smelting`, `reduceable`…), qui sont des clés de **module de
fabrication** et non des tags. Ils vivent dans `jobs::kinds` et `colony_buildings::key` — pas ici.
