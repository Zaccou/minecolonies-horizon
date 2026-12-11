# Audit — classes Java jamais citées, rangs 121 à 160 (40 classes)

**Verdict général : mesuré, pas opiné.** Chaque famille et chaque classe
isolée porte un compteur ou un `fichier:ligne` vérifiable. Ce document ne
porte aucune classe : c'est la suite de `AUDIT_CLASSES_NON_CITEES_7.md`
(rangs 111-120), dans la même forme, avec les tableaux par famille demandés
par le ticket T-0195. La tranche suivante (rangs 161-201) écrira
`AUDIT_CLASSES_NON_CITEES_9.md` ; son contenu n'est pas anticipé ici.

## Mesure

- **SHA des preuves** : `c99ad36461863e64e40393176b2a378dc2606ac3`
  (`bureau/integration`, fusion T-0190, base du worktree ; mesure du
  11/12/2026) — chaque preuve `fichier:ligne` ci-dessous a été rouverte sur
  l'arbre de ce commit.
- **Compte et fraîcheur** : `etat.json` a été généré sur le commit
  `d3b3e86e` (`fusion T-0189`, 2026-12-11T05:08Z) : **2062** classes Java,
  **1860** citées, **202 jamais citées**. Re-mesure sur `c99ad364` :
  **201 jamais citées** (`src/citizen_handlers/speech.rs`, T-0190, cite
  désormais `EventType.java`). Les rangs ci-dessous sont ceux de la table
  du ticket (rangs **121-160**), non recalculés.
- **Tranche** : rangs **121-160**, soit **40 classes**. La table du ticket
  additionne **1111** lignes Java ; **mon total mesuré par `wc -l` est
  1071**, soit un écart de **40 lignes, exactement 1 par classe** : chaque
  fichier mesuré sous `minecolonies-src/src/main/java/...` fait une ligne
  de moins que la table (ex. `IMinimumStockModule.java` : 33 lignes
  mesurées, dernière ligne `}` suivie d'un saut de ligne, contre 34 dans
  la table). Tous les compteurs « Lig. » de ce document sont les valeurs
  `wc -l` mesurées le 11/12/2026, et les sommes par famille et par verdict
  sont celles de ces valeurs.
- **« Citée »** = définition de `port-etat.py` : `\b<Classe>\.java\b` dans
  les `*.rs` de `src/`. Compte **0** pour chacune des quarante classes.
- **Recontrôle des 40 d'un coup** : une seule boucle (chemin Java + `wc -l`,
  fichiers Java autres citant le nom, fichiers Rust citant le nom nu,
  occurrences dans les `MANQUANT.md`), sortie dans **`/tmp/verif.txt`**
  (234 lignes). Les comptes de fichiers Java autres et de fichiers Rust
  reproduisent la colonne de la table du ticket pour les 40 classes
  (ex. `IBuildingEventsModule` : 20 fichiers Java autres, 3 Rust ;
  `ColonyProgressType` : 0 et 0).

## Méthode (celle des sept tranches précédentes, une verdict ajouté)

Verdicts, dans cet ordre de priorité, un seul par classe :

1. `portee ailleurs` — une implémentation Rust du comportement existe
   (type, fonction) ; un nom dans une table ou un catalogue ne suffit pas ;
2. `API manquante` — un `MANQUANT.md` de l'arbre mesuré nomme le primitif
   SDK absent qui bloque la classe ;
3. `client hors SPEC` — GUI, rendu, intégration d'un autre mod
   (`projects/port-horizon/SPEC.md:28`) ;
4. `classe morte` — le nom n'apparaît nulle part hors de son propre
   fichier Java (commande `grep` et compte 0 donnés) ;
5. `a porter` sinon — résiduel, avec ce qui manque dit en une ligne.

Chemins Java relatifs à la racine Java
(`minecolonies-src/src/main/java/com/minecolonies/...`).
Un tableau par famille (une verdict, une preuve qui vaut pour la famille) ;
les classes hors famille ont leur ligne propre, verdict et preuve comprises.

## Les familles

### Modules de bâtiment sans objet — `api/colony/buildings/modules` (4 classes, 113 lig.)

`IMinimumStockModule` (n°121, 33), `IBuildingEventsModule` (n°129, 31),
`IModuleWithExternalBlocks` (n°140, 28), `IPersistentModule` (n°154, 21).

| Verdict | Preuve |
|---|---|
| `a porter` | Les quatre ne sont que des clés du conteneur Rust (`src/colony_modules/container.rs:45,52-54` : `BuildingEvents`, `MinimumStock`, `ExternalBlocks`, `Persistent`) ; aucun n'a d'objet Rust portant ses méthodes. Par membre : n°121 `addMinimumStock`/`removeMinimumStock`/`isStocked` (Java `:17,25,32`) absents — seul le plafond par niveau est porté (`STOCK_PER_LEVEL = 5`, `src/colony_buildings/capacity.rs:49-51`) ; n°129 les quatre callbacks par défaut (Java `:13-30`) ne sont pas dispatchés — « le port n'a pas de modules typés avec callbacks » (`src/manager_04/building_events/MANQUANT.md:42`) ; n°140 `onBlockPlacedInBuilding`/`getRegisteredBlocks` (Java `:21,27`) : `grep -rn "on_block_placed_in_building\|registered_blocks" src` = **0** occurrence Rust ; n°154 `serializeNBT`/`deserializeNBT` sont des défauts vides (Java `:14,20`) et `grep serial src/colony_modules/*.rs` ne rend que la clé (`container.rs:54`) — la sérialisation existe par module ailleurs, sans contrat commun. |

### Fabriques de jetons — `api/colony/requestsystem/token` (2 classes, 66 lig.)

`InitializedTokenFactory` (n°122, 33), `RandomSeededTokenFactory` (n°123, 33).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `InitializedTokenFactory.getNewInstance` rend `new StandardToken()` (`:16-18`), `RandomSeededTokenFactory` tire un `UUID` de `new Random(input)` (`:14-18`). Rust : les deux noms ne sont qu'au catalogue déclaré (`src/rs_factory/init.rs:44-49`, doc « This is a list, not a claim » `:44-46`) ; `install_in_scope` n'enregistre que deux fabriques sur 59 (`init.rs:504-524`, 57 absentes) et le module le dit : « Ce n'est pas une API manquante, c'est du travail qui n'est pas fait » (`src/rs_factory/MANQUANT.md:72-77`, jetons nommés `:74`). Le jeton lui-même est porté (`Token`, `src/colony_requests/token.rs:33` ; source fraîche `Tokens::take` `:113`), pas l'étape fabrique — ni le jeton aléatoire, ni la graine `Random(seed)`. |

### Overlay d'item tenu en main — rendu + interface (2 classes, 62 lig.)

`ItemOverlayBoxesRenderer` (n°126, 31, `core/client/render/worldevent`),
`IBlockOverlayItem` (n°128, 31, `api/items`).

| Verdict | Preuve |
|---|---|
| `client hors SPEC` | Le renderer dessine les boîtes de l'item tenu en main (`ItemOverlayBoxesRenderer.java:17-25` : `renderLineBox` sur `OverlayBox` `:21`), l'interface n'existe que pour ce rendu (« render overlays while the player is holding the item », `IBlockOverlayItem.java:12-21`, record `OverlayBox` `:30`). Côté Rust, `OverlayBox` n'a qu'une occurrence, en doc (`src/render/overlay.rs:7`, liste des renderers Java de référence) ; aucun type ne porte les boîtes. Rendu client : `projects/port-horizon/SPEC.md:28`. |

### Modules de fenêtre — `core/client/gui/modules` (2 classes, 58 lig.)

`IWindowModule` (n°127, 31), `IWindowWithLayoutModule` (n°141, 27).

| Verdict | Preuve |
|---|---|
| `client hors SPEC` | Paquet `core/client/gui/modules` (Java `:1` des deux fichiers) ; méthodes par défaut `onOpened`/`onUpdate`/`onClosed`/`onButtonClicked` (`IWindowModule.java:13,18,23,30`), `onLayoutMounted`/`getLayout` pour la seconde (`IWindowWithLayoutModule.java:18,26`). Le port ne les compte que comme fichiers « qui ne sont pas des fenêtres » (`src/client_gui/mod.rs:95-98`), aucun comportement Rust derrière. GUI client : `projects/port-horizon/SPEC.md:28`. |

### Bases d'enregistrement des blocs — `api/blocks`, `api/blocks/interfaces` (3 classes, 88 lig.)

`IBlockMinecolonies` (n°130, 31), `AbstractBlockMinecoloniesHorizontal`
(n°138, 29), `AbstractBlockMinecolonies` (n°139, 28).

| Verdict | Preuve |
|---|---|
| `portee ailleurs` | Java : le contrat est `registerBlock`/`registerBlockItem`/`getRegistryName` (`IBlockMinecolonies.java:16,24,30`), implémenté tel quel par les deux classes abstraites (`AbstractBlockMinecolonies.java:17-26`, `AbstractBlockMinecoloniesHorizontal.java:18-27`, cette dernière héritant le `facing` de `HorizontalDirectionalBlock` `:10`). Dans le port, l'enregistrement est déclaratif : « **86 blocks are registered** » et les 86 fichiers de contenu existent (`src/blocks/mod.rs:5` ; `ls data/minecolonies/horizon/block \| wc -l` = **86**, mesuré), le `facing` de la plantation-field est dans ses `state_properties` (`data/minecolonies/horizon/block/blockhutplantationfield.json`, `facing` + `mirror`). Limites : aucune méthode `registerBlock`/`registerBlockItem` en Rust (`grep -rn register_block src/blocks` = 0) — pas de contrat typé, seulement les tables `src/blocks/` et le contenu. |

### Événements de spawn de colonie — `api/colony/colonyEvents` (2 classes, 53 lig.)

`IColonyStructureSpawnEvent` (n°136, 30), `IColonySpawnEvent` (n°150, 23).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `getSchematicSpawns`/`getShipDesc`/`setMaxRaiderCount` (`IColonyStructureSpawnEvent.java:18,23,29`), `setSpawnPoint`/`getSpawnPos` (`IColonySpawnEvent.java:15,22`). Rust : les deux noms ont **0** occurrence dans les `*.rs` (`/tmp/verif.txt` : `rust_files=0` pour les deux), et les concepts correspondants aussi — `schematic_spawns`, `ship_desc`, `setSpawnPoint` : aucune occurrence Rust (grep du 11/12/2026). Le `max_raiders` de `src/manager_03/raid.rs:354` est la configuration du raid porté depuis `RaidManager`, pas cette interface d'événement. Reste : les spawns de schéma, la description du navire et le point de spawn modifiables par l'événement. |

### Événements de colonie du bus — `api/eventbus/events/colony` (6 classes, 126 lig.)

`ColonyViewUpdatedModEvent` (n°146, 26), `ColonyNameChangedModEvent`
(n°156, 20), `ColonyDeletedModEvent` (n°157, 20),
`ColonyTeamColorChangedModEvent` (n°158, 20), `ColonyCreatedModEvent`
(n°159, 20), `ColonyFlagChangedModEvent` (n°160, 20).

| Verdict | Preuve |
|---|---|
| `portee ailleurs` | Les six entrées sont contiguës dans la table des sujets (`src/events/topic.rs:156-171`, noms Java, paquet `…api.eventbus.events.colony`, famille `AbstractColonyModEvent`, bus `Mod` — `ColonyViewUpdated` notant la vue côté client `:168-171`), et les six variantes existent dans le payload (`src/events/payload.rs:205,208,211,214,226,230` : `ColonyCreated`, `ColonyDeleted`, `ColonyFlagChanged`, `ColonyNameChanged`, `ColonyTeamColorChanged`, `ColonyViewUpdated`, chacune `{ id, colony }`). Limites : `IColony` devient un `i32` d'identifiant ; les sites Java d'émission ne sont pas branchés (`ColonyDeletedModEvent` : « aucun destinataire au bus », `src/manager/MANQUANT.md:177-179` ; création : `src/wire_founding/MANQUANT.md:78`). |

## Les classes isolées (19 classes)

| Rang | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 124 | ModRecipeTypesInitializer | apiimp/initializer | 32 | portee ailleurs | Java `:22-30` enregistre les deux `RecipeTypeEntry` (`Classic`, `MultiOutput`) dans un `DeferredRegister`. Rust : les deux entrées sont l'enum `StorageType` (`src/crafting/kinds.rs:463-474`, ids `minecolonies:classic`/`multi_output`) et la ligne du registre `recipetypeentries` (`src/api_impl/registries.rs:86`, défaut `Classic`). Limites : aucun `DeferredRegister`/`RegistryObject` — le producteur n'est pas stocké, le type se déduit des sorties de la recette (`kinds.rs:466-468`). |
| 125 | StringSettingWithDesc | core/colony/buildings/modules/settings | 31 | portee ailleurs | Java : sous-classe vide, deux constructeurs qui délèguent à `super` (`:16-19,27-30`), Javadoc `:7` « not necessary anymore because `StringSetting` contains a description by default now ». Rust : le kind distinct existe (`SettingKind::StringWithDescription`, `src/building_settings_api/value.rs:62`, « same shape as `Self::String`, apart because its factory id is », `:60-61` ; id de sérialisation `:99`) sur la même valeur `Value::Choice { choices, index }` (`value.rs:262`). Limite : la description n'est pas un champ — seul l'id de fabrique survit, comme en Java. |
| 131 | CollectorUtils | core/util | 30 | portee ailleurs | Java `:27-29` `toShuffledList()` = `Collectors.collectingAndThen(toCollection(ArrayList::new), shuffle)` (`:14-17`). Rust : les deux sites Java sont portés en `shuffle` direct au point d'appel — `draw.shuffle(&mut found)` sous le commentaire `CollectorUtils.toShuffledList()` (`src/ai_work_09/plantation_specific/family/treeside.rs:113-114`) et `draw.shuffle(&mut order)` (`src/ai_work_09/plantation_specific/family/percentage.rs:98-100`, Java `:132`). Limite : pas de collector générique (le port n'en a pas le paradigme) et le RNG du jeu ne tire pas les mêmes nombres que `Collections.shuffle` (`src/util/MANQUANT.md:220-225`). |
| 132 | IJeiProxy | api/compatibility | 30 | API manquante | Java `:16` `isLoaded()` et `:26` `showRecipes(stacks)`, défauts vides d'un proxy « to intercept callouts to JEI when it is not running » (`:8`). Le primitif est nommé absent : « **rien** pour « ouvrir le panneau sur cet objet » ; `panel_items` + `PanelEvent::Clicked` en sont le plus proche » (`src/compatibility/MANQUANT.md:170`, §8 « Deux gestes de JEI… », `:161`). |
| 133 | IFurnaceRecipes | api/compatibility | 30 | portee ailleurs | Java `:21` `getSmeltingResult`, `:29` `getFirstSmeltingRecipeByResult`. Rust : le doc du module revendique l'implémentation complète (« the whole of the `IFurnaceRecipes` implementation: a `loadRecipes` that fills two maps and two lookups », `src/util/furnace.rs:3-6`), struct `FurnaceRecipes` (`:60`), `smelting_result` (`:147`), `first_recipe_by_result` (`:160`). Limites écrites au doc : doublons tranchés par la dernière recette plutôt que l'ordre `HashMap`, clé générique au lieu de `ItemStorage` (`furnace.rs:10-35`). |
| 134 | ColonyProgressType | api/colony | 30 | classe morte | Enum de jalons (`:8-29`, de `COLONY_FOUNDED` à `TAVERN_BUILT`) que **rien** ne cite : `grep -rnw ColonyProgressType minecolonies-src/src \| grep -v ColonyProgressType.java \| wc -l` = **0** (mesuré, sources et ressources) ; `rust_files=0` dans `/tmp/verif.txt` et aucune occurrence dans un `MANQUANT.md`. Porter cette classe produirait du code mort — le cas qui manquait aux tranches précédentes. |
| 135 | ITickable | api/tileentities | 30 | a porter | Java `:18-20` `tick(level, state, pos)` délègue à `tick()` (`:26`) ; quatre implémenteurs (`TileEntityBarrel`, `TileEntityColonyBuilding`, `TileEntityColonySign`, `TileEntityCompostedDirt`, `src/tile_entities/RAPPORT_AUDIT.md:36`). Rust : pas de trait ; le dispatch `Rule` ne couvre que `Barrel` et `Hut` (`src/tile_entities/tick.rs:39-44`) et `rule_for` rend `None` — « le slot laisse alors le block entity au jeu » — pour les autres types (`tick.rs:46-50`). Le tick du panneau demande le `ConnectionManager` absent (`src/blocks/MANQUANT.md:52-55`) ; celui du compost n'a pas de règle. Reste : les corps sign/compost et un contrat commun. |
| 137 | ICitizenJobMount | core/entity/other | 29 | API manquante | Java `:15` `configureMountedPathing` et `:25` `hadHorizontalCollision`, défauts vides. Le type est nommé absent : « Le type `ICitizenJobMount` n'existe pas » (`src/goal_selector/MANQUANT.md:91`), et la table des faits manquants le liste avec `Entity.hadHorizontalCollision` (`:50`). Les mentions Rust restantes sont des commentaires (`src/cavalry/mod.rs:5`, `src/navigation/ladder.rs:124`, `src/entity_ai/facts.rs:797`). |
| 142 | ICitizenEventDescription | api/colony/colonyEvents/descriptions | 27 | portee ailleurs | Java `:13,20` `get/setCitizenName`, `:23-25` `toDisplayString` (`"%s %s at %d %d %d.%n"`). Rust : le nom est le champ `subject` du record porté (`pub struct Description`, `src/manager_04/events.rs:195`, `pub subject` `:198`, setter `with_subject` `:229`), écrit sous la clé citoyen (`is_citizen` + `KEY_CITIZEN_NAME`, `:150-157,264`). Limite : `toDisplayString` n'est pas repris — aucun `Display` pour `Description` (`grep Display events.rs` = `Skipped:383` seul) ; l'affichage passe par les clés de résumé traduites. |
| 143 | ITickableBlockMinecolonies | api/blocks/interfaces | 27 | portee ailleurs | Java `:17-19` `getTicker` crée un ticker qui délègue à `ITickable.tick(level, state, pos)`. Rust : la déclaration équivalente existe pour les huttes — `block_entity_ticks` met `event.ticks = true` si le bloc est dans `BLOCK_IDS` (`src/hut.rs:167-171`, doc `:155-166` citant `EntityBlock.getTicker`), câblée en `src/lib.rs:795-796`, le tick étant routé par le slot (`src/loops/hut_tick.rs:18-42`). Limites : huttes seulement (`BLOCK_IDS`) ; `src/blocks/MANQUANT.md:42-47` (§2) dit encore « aucun tick de block entity » — contredit sur cet arbre par `hut.rs:167`, signalé ici plutôt que recopié. |
| 144 | AbstractItemMinecolonies | core/items | 26 | portee ailleurs | Java `:8` `extends Item`, seul contenu le champ `name` (`:13`) et le constructeur (`:21-24`) — aucun getter dans le fichier (26 lignes). Rust : la taxonomie par super-classe le couvre — `Category::Tool` « `AbstractItemMinecolonies`… **17 items** » (`src/items/mod.rs:83-85`), dans l'enum des douze super-classes couvrant les 163 items (`:79-81`). Limites : le champ `name` est mort (privé, jamais lu) et il n'y a pas de classe de base Rust ; l'enregistrement des items est déclaratif (125 fichiers sous `data/minecolonies/horizon/item`, mesuré). |
| 145 | ModArgumentTypes | core/commands/arguments | 26 | portee ailleurs | Java `:20-25` enregistre `colony_id` et `multi_colony_id` dans un `DeferredRegister<ArgumentTypeInfo>`. Rust : les deux types sont portés comme parsing — `colonyID` « is a **word**, never a number » répondant aux cinq options de `ColonyIdArgument` (`src/colony_commands/mod.rs:312-314`), les deux formes de `MultiColonyIdArgument` (« `@here`, `@mine`, an id, a uuid or a name », `:826-830`). Limite : `grep COMMAND_ARGUMENT_TYPE src` (*.rs) = **0** — aucun registre, les types vivent dans les définitions de commandes (`src/lib.rs:547-549`). |
| 147 | JeiFakeLevel | core/compatibility/jei | 24 | client hors SPEC | Java `:10` `@OnlyIn(Dist.CLIENT)`, `:11` `extends SingleBlockFakeLevel`, `:20-22` `realLevel()` rend `Minecraft.getInstance().level` — le niveau factice de rendu JEI. Aucune occurrence Rust ni `MANQUANT.md` (comptes de `/tmp/verif.txt` : 0 et 0). Intégration client d'un autre mod : `projects/port-horizon/SPEC.md:28`. |
| 148 | IHappinessSupplierWrapper | api/entity/citizen/happiness | 24 | portee ailleurs | Java `:10` `extends INBTSerializable`, `:17` `getValue(citizenData)`, `:23` `getLastCachedValue()`. Rust : les deux sous-classes Java (dynamique à clé, statique à double) sont fermées dans l'enum `Supplier` (`src/citizens/happiness/modifier.rs:211`, doc de la coupe `:204-206`), `value()` dispatchant vers les dix facteurs ou la constante (`:239-251`). Limites : la valeur cachée est abandonnée à dessein — « a cached value the port does not keep » (`src/citizens/happiness/factors.rs:287-289` ; « The cache is dropped on purpose », `src/citizens/happiness/mod.rs:55-58`) et le codec NBT du wrapper n'est pas porté (`mod.rs:55`). |
| 149 | IHasDirty | api/util | 23 | a porter | Java `:11,17,22` `markDirty`/`checkDirty`/`clearDirty`. Le `MANQUANT.md` du module tranche : « `IHasDirty` n'a pas d'équivalent : le port ne marque rien de « sale », il **rend** le changement à son appelant » (`src/util_api/MANQUANT.md:84`) et « **Ce qu'il faudrait.** Rien pour `IHasDirty`. » (`:87`). Résiduel sans comportement, comme `Log` (n°116 du `_7`) : il n'y a rien à écrire, le verdict le dit. |
| 151 | EmptyView | core/colony/buildings/views | 22 | client hors SPEC | Java `:10` `extends AbstractBuildingView`, `:18-20` seul constructeur — la vue-placeholder des bâtiments sans vue. Les vues sont du transport client (champs `FriendlyByteBuf` de 35 paquets « nulle part », `src/moduleviews/MANQUANT.md:7-13`) ; côté serveur l'objet est vide. GUI client : `projects/port-horizon/SPEC.md:28`. |
| 152 | ModContainers | api/inventory | 22 | a porter | Java : sept champs `RegistryObject<MenuType<…>>` (`:9-21` : `craftingFurnace`, `buildingInv`, `citizenInv`, `rackInv`, `graveInv`, `craftingGrid`, `craftingBrewingstand`). Rust : `grep -rn MenuType src` (*.rs) = **0** occurrence ; la conséquence (le clic ouvre le menu) est portée par le moteur pour la hutte (`src/menu/mod.rs:3-10`), et le port juge l'enregistrement lui-même : « non porté et sans objet direct : enregistre des `MenuType` Forge ; `crate::menu` porte la conséquence…, pas l'enregistrement » (`src/api_impl/RAPPORT.md:129`). Résiduel d'enregistrement, pas un comportement à écrire. |
| 153 | IRecipeStorageFactory | api/crafting | 21 | a porter | Java `:16-19` : le défaut **lève** `NotImplementedException` (« use `RecipeStorage.builder()` instead »). Rust : le builder existe (`pub fn builder()`, `src/crafting_api/recipes.rs:87`) et la fabrique de sérialisation est laissée de côté à dessein — « Ce que j'ai fait : rien, volontairement » (`src/crafting_api/MANQUANT.md:146-152`, §8). Résiduel transport sans règle propre, comme le provider vide du n°120 du `_7`. |
| 155 | IAssignsJob | api/colony/buildings/modules | 21 | portee ailleurs | Java `:14` `hasAssignedCitizen()`, `:20` `getJobEntry()`. Rust : isolée de la famille modules car seule portée comme valeur — `Staffing { hut, job, level, assigned }` (`src/citizens/employment.rs:228-233`, `assigned` `:232`, soit `hasAssignedCitizen` ≡ `assigned > 0`) et le couple citoyen `Posting { job, hut }` (`:127-134`). Limites : pas de trait (clé seule au conteneur, `src/colony_modules/container.rs:44`) ; le licenciement qui demande `removeCitizen` à chaque module n'est pas dans ce fichier (`employment.rs:27-35`). |

## Totaux par verdict (rangs 121-160)

| Verdict | Classes | Lignes Java (`wc -l` mesurées) | Détail |
|---|---|---|---|
| `portee ailleurs` | 19 | 488 | familles blocs (3) et `*ModEvent` (6) ; isolées n° 124, 125, 131, 133, 142, 143, 144, 145, 148, 155 |
| `API manquante` | 2 | 59 | n° 132 (30), 137 (29) |
| `client hors SPEC` | 6 | 166 | familles overlay (2) et GUI (2) ; isolées n° 147 (24), 151 (22) |
| `classe morte` | 1 | 30 | n° 134 |
| `a porter` | 12 | 328 | familles modules (4), jetons (2), spawn (2) ; isolées n° 135, 149, 152, 153 |
| **Total** | **40** | **1071** | |

- Contrôle de somme : 19+2+6+1+12 = **40** classes ; familles (21 classes,
  566 lignes) + isolées (19 classes, 505 lignes) = 40 classes, 1071 lignes ;
  par verdict 488+59+166+30+328 = **1071**. L'écart avec les 1111 lignes de
  la table du ticket est les 40 lignes de `wc -l` vues en `Mesure` — 1071 est
  le total mesuré sur cet arbre, pas une recopie.
- Pourquoi si peu d'`API manquante` : deux classes seulement sont bloquées
  par un primitif nommé absent dans un `MANQUANT.md` (le geste JEI du
  n°132, le type monture du n°137). Les autres manques nommés sont internes
  au port (callbacks de modules, ticks sign/compost) ou explicitement « rien »
  (`IHasDirty`, fabriques de jetons au passé : « pas une API manquante »,
  `rs_factory/MANQUANT.md:76`) — ils restent donc en `a porter`.

## Ce qui reste vraiment à porter

Les douze `a porter`, en deux groupes. Le premier a un comportement écrit
nulle part en Rust ; le second est formel — le fichier le dit ou la classe
n'a pas de comportement propre, et il ne faut pas en faire un ticket.

**Vrai reste** (8 classes, 241 lignes) :

| Classe | Lig. | Manque, en une ligne |
|---|---|---|
| IMinimumStockModule (n°121) | 33 | la liste stockée et `add/remove/isStocked` — seul `STOCK_PER_LEVEL` est porté |
| InitializedTokenFactory (n°122) | 33 | la fabrique de jeton aléatoire (le jeton, lui, est porté) |
| RandomSeededTokenFactory (n°123) | 33 | le jeton déterministe depuis `Random(seed)` |
| IBuildingEventsModule (n°129) | 31 | le dispatch des quatre callbacks aux modules |
| ITickable (n°135) | 30 | les ticks `ColonySign` (gestionnaire de connexions) et `CompostedDirt` |
| IColonyStructureSpawnEvent (n°136) | 30 | spawns de schéma, description de navire, `maxRaiderCount` sur l'événement |
| IModuleWithExternalBlocks (n°140) | 28 | l'enregistrement des blocs externes et le callback de pose |
| IColonySpawnEvent (n°150) | 23 | le point de spawn de colonie modifiable par l'événement |

**Résiduels sans comportement** (4 classes, 87 lignes) : `IHasDirty`
(n°149, « Rien » au `MANQUANT.md`), `ModContainers` (n°152, enregistrement
`MenuType` sans objet en Rust), `IRecipeStorageFactory` (n°153, défaut qui
lève — le builder est porté), `IPersistentModule` (n°154, défauts vides ;
la sérialisation existe par module, sans contrat commun).

**Hors `a porter`** : les deux `API manquante` (n°132 geste JEI d'ouverture
de panneau, n°137 type monture) attendent le primitif nommé dans leur
`MANQUANT.md` ; la `classe morte` (n°134) ne demande rien, en Java non plus.

