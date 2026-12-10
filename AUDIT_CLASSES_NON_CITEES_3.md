# Audit — classes Java jamais citées, rangs 71 à 85 (15 classes)

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur (lignes Java de la
mesure T-0125, recopiées telles quelles) ou un `fichier:ligne` vérifiable. Ce document ne
porte aucune classe : c'est la suite de la carte de `AUDIT_CLASSES_NON_CITEES_2.md` (T-0136,
rangs 41-70).

## Mesure

- **SHA mesuré** : `8b6b2155bcb944a67e656f91c7eba40030ac164f` (`bureau/integration`,
  10/12/2026 15:51 +0100) ; la liste ci-dessous est celle de cette mesure et n'a pas été
  re-mesurée (les noms ne sont pas des numéros de ligne du Rust).
- **Compte** : `1849/2062` classes citées, **213 jamais citées**, 15 214 lignes jamais citées.
- **Tranche** : rangs **71-85**, soit **15 classes, 952 lignes** Java.
- **Relecture sur l'arbre actuel (T-0141)** : chaque preuve `fichier:ligne` ci-dessous a été
  rouverte sur cet arbre (fusion T-0127 passée). Trois citations avaient glissé et sont
  corrigées sur leur ligne : `src/crafting_api/MANQUANT.md:148` → titre §8 à `:146`,
  `src/building_settings_api/MANQUANT.md:54` → délégation du prédicat à `:60-61`,
  `src/manager_01/sound.rs:155` (le `String` est dans `TimedSound` à `:75`). La citation
  décisive du n°71 tient : `src/util/MANQUANT.md:189` est le titre §6 « `MultimapCollector`
  et `CollectorUtils.toShuffledList` », le variant ordonné non écrit est à `:210-217`.
  Aucun verdict ne change.

## Méthode (celle de T-0116, recopiée)

Verdicts, dans cet ordre, un seul par classe :

1. `portee ailleurs` — une implémentation Rust du comportement existe (type, fonction) ;
   une ligne de catalogue ou un nom dans une table ne suffit pas ;
2. `API manquante` — un `MANQUANT.md` de l'arbre mesuré nomme le primitif SDK absent qui
   bloque la classe ;
3. `client hors SPEC` — GUI, rendu, particules, intégration d'un autre mod
   (`projects/port-horizon/SPEC.md:28`) ;
4. `a porter` sinon.

Chemins Java relatifs à la racine Java
(`minecolonies-src/src/main/java/com/minecolonies/...`). Collision de nom court à surveiller
dans cette tranche : `EventType` (n°73) a un homonyme Rust sans rapport (voir sa ligne).

## Les 15 classes (rangs 71-85)

| Rang | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 71 | MultimapCollector | core/util | 69 | a porter | `src/util/MANQUANT.md:189` (§6, titre « `MultimapCollector` et `CollectorUtils.toShuffledList` ») : le variant ordonné `group_ordered` (Java `toMultimap`, ordre d'insertion) est décrit à `:210-217` comme **non écrit** (« Il n'est pas écrit maintenant parce que personne ne l'appelle », `:216-217`) ; `util::sorting::group` (`src/util/sorting.rs:85`) trie par clé et somme des `u32`, ce n'est pas le multimap de la classe. Différé rédactionnel, pas un primitif SDK. |
| 72 | CrafterRecipeSetting | core/colony/buildings/modules/settings | 67 | portee ailleurs | Le kind et sa porte existent : `src/building_settings_api/value.rs:67` (`SettingKind::CrafterRecipe`) et `:137` (`Gate::Research("minecolonies:effects/recipemodeunlock")` = le `isActive` Java `:49-52`, force de `RECIPE_MODE`) ; défaut `priority` exerce en `src/building_settings_api/module.rs:411`. Nuance dite par le port : l'évaluation est deleguee a l'appelant (predicat), `src/building_settings_api/MANQUANT.md:60-61` (§4, titre `:51`). |
| 73 | EventType | api/sounds | 67 | a porter | Enum Java de 17 valeurs (id + chance) : `api/sounds/EventType.java:6-26`. Aucune table Rust equivalente (grep `gotobed`/`lowsaturation`/`farewell` dans `src/` : 0) ; l'homonyme `src/colony_modules/transition.rs:40` (`EventType::AiBlocking`…) est l'evenement de machine a etats, pas le son. `SoundQueue` (`src/manager_01/sound.rs:155`) ne prend que des `TimedSound`, dont le nom de son est un `String` (`sound_event`, `:75` dans `TimedSound` `:73`), pas cette enum. |
| 74 | IItemListModuleView | api/colony/buildings/modules | 65 | portee ailleurs | Les mecaniques des deux views vivent dans `src/moduleviews/lists.rs` : `FilterList` (`:68`), `allowed` (`:90`), `add` (`:96`, doublons conserves comme `List.add` Java `:75`), `remove` (`:102`, premier match), `size` (`:113`) ; l'en-tete `:1-17` rattache explicitement `ItemListModuleView.java` (152) et `EntityListModuleView.java` (131). C'est la vue-donnee, pas la fenetre GUI. |
| 75 | IItemStorageFactory | api/crafting | 64 | a porter | `src/crafting_api/MANQUANT.md:146` (§8, interfaces listées à `:148`) : « Les fabriques de sérialisation ne sont pas portées », contrat ecrit dans `core/colony/crafting/ItemStorageFactory.java:55-104` (compte force a 1, montant dans `size`, redit `MANQUANT.md:164-166`) — a ecrire maintenant que `persistence`/`network` du port existent (`src/persistence/`, `src/network/`) ; le type `ItemStorage` existe (`src/crafting_api/storage.rs:59`), pas sa fabrique de transport. Pas de primitif SDK nomme comme bloquant. |
| 76 | DebugWindowCitizen | core/debug/gui | 63 | client hors SPEC | Fenêtre GUI de debug : `core/debug/gui/DebugWindowCitizen.java:20` (`extends AbstractWindowSkeleton`), `:40-43` (`findPaneOfTypeByID`, handlers `Button`) ; seule trace Rust : le nom dans le catalogue d'onglets `src/client_gui/citizen.rs:173` (`Tab::Debug => "DebugWindowCitizen"`), pas la fenêtre. `projects/port-horizon/SPEC.md:28`. |
| 77 | IResearchEffect | api/research | 63 | portee ailleurs | Le cœur (id, force, dépassement) est porté : `EffectCategory` (`src/research/effect.rs:41-46`, `strength` `:90`, `display` `:107`) et les effets de colonie (`src/research/progress.rs:358` `advance`, `:528` `Effects`, commentaire `:565` sur `applyEffect`/`overrides`). Limite dite par le port : pas d'enregistrement d'effet NBT (`name`/`subtitle`/`effect`/`display`) — `src/research_api/MANQUANT.md:132` (§11), les effets se reconstruisent (`:136-137`). |
| 78 | IItemListModule | api/colony/buildings/modules | 63 | a porter | Interface serveur Java (`addItem`/`isItemInList`/`removeItem`/`getList`/`clearItems`/`resetToDefaults`, `IItemListModule.java:17-61`) ; le contenu des listes n'est pas porté (`src/colony_buildings/MANQUANT.md:25`, §2) et l'appartenance arrive en fait fourni (`src/ai_work_04/facts.rs:185`) ; seule étiquette Rust : `src/colony_modules/container.rs:49`. Même constat que l'implémentation `ItemListModule` (T-0116 n°25). |
| 79 | BuildingFisherman | core/colony/buildings/workerbuildings | 62 | a porter | Classe mince (`BuildingFisherman.java:16`, niveau max 5 `:21`) dont le seul comportement propre est la règle `keepX` du constructeur (`:36`, canne `fishing_rod`, `WOOD_OR_GOLD`, plafond d'équipement du bâtiment) ; côté Rust le kind seul existe (`src/colony_buildings/catalog.rs:125`, `Fisherman: 5` + modules) et la forme `keepX` aussi (`src/buildings_core/container.rs:231`, `Kept`), mais aucune règle pêcheur n'est instanciée (grep `fishing_rod` dans `src/ai_gather` : 0 occurrence littérale ; seuls les refus `NoRod`/`RodNotEquipped`, `src/ai_gather/fisherman.rs:134,147,175`). Reste petit : une règle `keepX`. |
| 80 | RenderHelper | core/compatibility/jei | 62 | client hors SPEC | Rendu GUI pour JEI : « JEI GUI rendering utility helpers » (`core/compatibility/jei/RenderHelper.java:16-18`), `renderBlock(PoseStack, …)` (`:32`) via `RenderSystem`/`Minecraft.getBlockRenderer()` (`:50-55`). Intégration d'un autre mod + rendu client : `projects/port-horizon/SPEC.md:28`. Le port ne garde de JEI que les données (`src/compatibility/recipes.rs:5`). |
| 81 | ItemBlockHut | api/items | 62 | client hors SPEC | L'enregistrement de l'item-forme est porté en contenu (`src/blocks/huts.rs:50`, `BLOCKS` ; inventaire `src/items/RAPPORT.md:46`) ; le seul code propre de la classe est le tooltip (`api/items/ItemBlockHut.java:44-59`, `appendHoverText` lisant `TAG_OTHER_LEVEL`/`TAG_COLONY_ID` au NBT), rendu client : `projects/port-horizon/SPEC.md:28`. |
| 82 | ColonyPlayer | api/colony/permissions | 62 | API manquante | Record Java `id`/`name`/`rank` (`api/colony/permissions/ColonyPlayer.java:10-12`) ; le port n'a que `id -> rank` (`Members`) et le nom est bloqué par l'absence de résolution profile-cache dans le SDK : `src/permissions_api/MANQUANT.md:33-35` (§2) et `:43-44` (« que le SDK n'expose pas »). Même ligne que T-0116 n°3. |
| 83 | AbstractDOCraftingBuildingModule | core/colony/buildings/modules | 61 | client hors SPEC | Module de recettes du cutter de Domum Ornamentum : Java `:17` (javadoc), `:33` (`ModCraftingTypes.ARCHITECTS_CUTTER`), `:41` (namespace `domum_ornamentum` vérifié sur l'output). Intégration d'un autre mod : `projects/port-horizon/SPEC.md:28` (comme T-0116 n°39) ; le Rust ne garde que l'id du type, hors namespace du mod (`src/crafting/kinds.rs:536-537`, `:556`). |
| 84 | Configuration | api/configuration | 61 | API manquante | Wrapper Java qui construit et enregistre trois `ForgeConfigSpec` (CLIENT/SERVER/COMMON) : `api/configuration/Configuration.java:33-39`. Le SDK n'offre aucune lecture de configuration serveur pour un mod : `src/entity_pathfinding/MANQUANT.md:205-206` (« ni `ForgeConfigSpec` ni l'équivalent d'un réglage serveur au mod ») ; repli actuel par arguments (`src/api_impl/MANQUANT.md:37-50`, M-2). |
| 85 | NBTUtils | api/util | 61 | portee ailleurs | Trois adaptateurs de flux sur `ListTag` (Java `:18-38`) sans objet en Rust : `Tag`/`Compound` sont l'arbre `mod_api` (`src/blueprint/nbt.rs:14-15`, `use mod_api::{Compound, Tag}` `:45`), une liste est un `Vec<Tag>` qu'on itère et filtre ; audit du module : « déjà — `blueprint::nbt` lit les `ListTag` » (`src/util_api/RAPPORT.md:39`, `src/util_api/MANQUANT.md:139`). |

## Totaux par verdict (rangs 71-85)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| `a porter` | 5 | 325 | n° 71, 73, 75, 78, 79 |
| `portee ailleurs` | 4 | 256 | n° 72, 74, 77, 85 |
| `client hors SPEC` | 4 | 248 | n° 76, 80, 81, 83 |
| `API manquante` | 2 | 123 | n° 82, 84 |
| **Total** | **15** | **952** | |

- Contrôle de somme : `a porter` 69+67+64+63+62 = 325 (le total `a porter` de la
  tranche) ; `portee ailleurs` 67+65+63+61 = 256 ; `client hors SPEC` 63+62+62+61 =
  248 ; `API manquante` 62+61 = 123. Total : 325+256+248+123 = **952**, les 15 classes
  de la tranche.
- Rappel du total général (mesure T-0125 recopiée, non remesurée) : `1849/2062`
  citées, **213 jamais citées** ; cette tranche (rangs 71-85) en porte 952.
