# ORPHELINS — les onze modules que personne n'appelle, cartographiés un par un

Audit daté du **12/12/2026**, base mesurée `27541d2e`
(`git rev-parse --short HEAD` → `27541d2e` dans ce worktree).
Ticket T-0310. Aucun code touché, aucune compilation : mesures et lectures seules.

## Méthode, et ce qui n'a pas pu être mesuré ici

- **Taille re-mesurée** par `wc -l` sur le dossier du module, tests comptés en
  `#[test]` (même convention que la page `/port`). Total des onze, re-mesuré :
  **24 907 lignes / 588 tests**, contre 24 962 / 588 affichés par la page `/port`
  du ticket : les tests concordent, il y a **55 lignes d'écart** de comptage —
  signalées, pas recopiées.
- **« Zéro appel »** : occurrence du mot entier du module hors de son dossier sur
  tout `src/**/*.rs` (Python pur, le `grep` BusyBox d'ici n'a pas `--include`),
  chaque occurrence classée déclaration `lib.rs` / commentaire / chaîne / code réel.
  Pour les onze, il reste exactement la déclaration `pub mod` — 0 appel réel.
- **Java** lu dans `/workspace/minecolonies-src/src/main/java/com/minecolonies/`
  (lecture seule) : plus grosse classe du paquet source et consommateur cherchés
  par nom de classe sur tout l'arbre Java.
- **SDK non re-vérifié dans ce conteneur** : `.horizon` est un lien vers un chemin
  absent ici (`ls .horizon/sdk` échoue). Les absences d'API citées ci-dessous sont
  celles que les `MANQUANT.md` des modules ont mesurées à leur portage, croisées
  avec `src/_audit/CABLAGE2.md` (T-0175, base `d3f334d3`), sans les recopier.
- **`SPEC.md` absent de l'arbre** (déjà mesuré par CABLAGE2 §5 : 0 fichier) : le
  verdict `client seul` ne peut donc citer aucune ligne de SPEC ; il est prouvé
  par le paquet Java et la doc du module, et dit comme tel à chaque fois.

## Le tableau — onze modules, un verdict chacun

| module | lignes / tests (`src/lib.rs`) | verdict | preuve décisive (`fichier:ligne`) |
| --- | --- | --- | --- |
| `network_messages` | 3545 / 110 (`src/lib.rs:128`) | `bloque par l API` | `src/network_messages/MANQUANT.md:134` §6 `ScreenData` |
| `entity_other` | 2813 / 47 (`src/lib.rs:195`) | `bloque par l API` | `src/entity_other/MANQUANT.md:85` M-4 `leftOwner` |
| `entity_mobs_api` | 2653 / 69 (`src/lib.rs:138`) | `bloque par l API` | `src/entity_mobs_api/MANQUANT.md:11` M-1, `:40` M-2 |
| `client_models` | 2393 / 41 (`src/lib.rs:171`) | `client seul` | `src/client_models/mod.rs:3` (paquet `core/client/model`) |
| `manager_views` | 2353 / 37 (`src/lib.rs:173`) | `mort par construction` | `src/manager_views/mod.rs:14` (pas d'objet gestionnaire) |
| `jei_transfer` | 2352 / 66 (`src/lib.rs:146`) | `client seul` | `src/jei_transfer/MANQUANT.md:88` §3 (ouverture écran) |
| `misc_behaviour` | 2125 / 44 (`src/lib.rs:198`) | `bloque par l API` | `src/misc_behaviour/MANQUANT.md:11` M-1 |
| `recipe_utils` | 2080 / 74 (`src/lib.rs:196`) | `portable maintenant` | `src/crafting_api/recipes.rs:561` (champ absent) |
| `building_events_api` | 1611 / 38 (`src/lib.rs:161`) | `mort par construction` | `src/building_events_api/mod.rs:40` (« table, not a machine ») |
| `settings_factories` | 1575 / 25 (`src/lib.rs:174`) | `bloque par l API` | `src/settings_factories/MANQUANT.md:8` §1, `:46` §3 |
| `pathfinding_api` | 1407 / 37 (`src/lib.rs:184`) | `mort par construction` | `src/pathfinding_api/MANQUANT.md:100` §4 (`recalc`) |

Compte : `bloque par l API` **5**, `mort par construction` **3**, `client seul`
**2**, `portable maintenant` **1**. Le détail suit, module par module, dans le
même ordre que le ticket.

## 1. `network_messages` — 3545 lignes, 110 tests — `bloque par l API`

- **Ce qu'il porte** : l'index des 128 messages réseau (134 lignes catalogue :
  côté, champs, verbe, bornes du récepteur, capacités requises) et le
  réassemblage des paquets fragmentés — sans encoder ni exécuter
  (`src/network_messages/mod.rs:1`).
- **Paquet Java** : `core/network/messages/` ; plus grosse classe
  `PermissionsMessage.java:35` (724 lignes).
- **Consommateur Java absent du port** :
  `core/client/gui/townhall/WindowPermissionsPage.java:207`
  (`sendToServer(new PermissionsMessage.AddPlayerOrFakePlayer(…))`, et 23 autres
  occurrences hors paquet mesurées).
- **Sous un autre nom dans le port** : les *codecs de champs* vivent dans
  `crate::network` — le module le dit lui-même (`src/network_messages/mod.rs:13`) —
  mais ni le côté, ni le verbe, ni les bornes n'ont d'appelant : les symboles
  proprement `network_messages` (verdicts, findings) font **0** occurrence de code
  hors dossier (mesuré).
- **Plus petit raccordement** : un dispatcher dans `crate::network` qui enregistre
  les payloads et applique les bornes (19 fonctions pures dans
  `src/network_messages/bounds.rs:124` et suivantes) — mais 5 capacités sont
  absentes et 3 partielles (`src/network_messages/MANQUANT.md:14`), dont §6
  `ScreenData` (`:134`) : ouvrir une fenêtre *avec ses données* n'a pas de
  poignée SDK. Non chiffrable avant le dispatcher et la résolution du §6.

## 2. `entity_other` — 2813 lignes, 47 tests — `bloque par l API`

- **Ce qu'il porte** : les décisions pures des trois entités d'effet du mod —
  flèche personnalisée, flèche enflammée, potion du druide — qui rendent des
  `Blow`/`Shot`/`Answer` et n'exécutent rien (`src/entity_other/mod.rs:1` ;
  `src/entity_other/arrow.rs:337`, `src/entity_other/potion.rs:790`).
- **Paquet Java** : `core/entity/other/` ; plus grosse classe du paquet
  `CavalryHorseEntity.java:83` (1182 lignes) — que ce module ne porte pas : il
  porte `CustomArrowEntity` (191), `DruidPotionEntity` (177), `FireArrowEntity`
  (36) (`src/entity_other/mod.rs:4`).
- **Consommateur Java absent du port** : `DruidPotionEntity.throwPotionAt` est
  appelé par `core/entity/ai/workers/guard/DruidCombatAI.java:162` ;
  `CustomArrowEntity` est testé par `RangeCombatAI.java:289` et
  `RaiderRangedAI.java:107`.
- **Sous un autre nom dans le port** : non. `throw_at`/`Shot` font 0 occurrence
  hors module (mesuré) ; les listes de potions du druide existent comme constantes
  dans `src/jobs/kinds/militaire.rs:212`, sans aucun jet de potion.
- **Plus petit raccordement** : brancher `potion::resolve`
  (`src/entity_other/potion.rs:647`) dans l'IA druide — bloqué par M-4
  (`src/entity_other/MANQUANT.md:85`) : pas de lecture `leftOwner` au SDK, la
  flèche peut frapper son lanceur ; et M-6 (`:127`) `shoot(…)`. Non chiffrable
  avant ces deux poignées.

## 3. `entity_mobs_api` — 2653 lignes, 69 tests — `bloque par l API`

- **Ce qu'il porte** : les *déclarations* des 36 types d'entités du mod — kind,
  catégorie, attributs de base, boîte, sons, loot — lues dans 43 fichiers Java
  (`src/entity_mobs_api/mod.rs:1`).
- **Paquet Java** : `api/entity/mobs/` ; plus grosse classe
  `AbstractEntityMinecoloniesRaider.java:44` (551 lignes).
- **Consommateur Java absent du port** : `core/MineColonies.java:222`
  (`event.put(ModEntities.BARBARIAN, AbstractEntityMinecoloniesRaider.getDefaultAttributes().build())`).
- **Sous un autre nom dans le port** : oui, partiellement — la table des 36 types
  enregistrés vit dans `src/entity_mobs/types.rs:698` (références
  `EntityInitializer.java:99-103` et suivantes) et les constantes raiders dans
  `src/entity_mobs/constants.rs:263`. Mais les déclarations proprement dites
  (`TypeShape`, `AttributeRow`…) font 0 occurrence hors module (mesuré).
- **Plus petit raccordement** : faire des déclarations la source de
  l'enregistrement dans `entity_mobs` — bloqué par M-1
  (`src/entity_mobs_api/MANQUANT.md:11` : ni `width` ni `height` déclarables) et
  M-2 (`:40` : `GeneralEntityCategory` n'a que `Misc`). Les attributs seuls
  passeraient ; la boîte et la catégorie, non.

## 4. `client_models` — 2393 lignes, 41 tests — `client seul`

- **Ce qu'il porte** : les 85 modèles d'entités restants (82 modèles de citoyens,
  mercenaire, épouvantail, lance) après les deux tranches déjà vivantes
  (`src/client_models/mod.rs:3`).
- **Paquet Java** : `core/client/model/` (95 fichiers, 9168 lignes) ; plus grosse
  classe `raiders/ModelChiefNorsemen.java:9` (220 lignes) ; plus grosse classe de
  cette tranche-ci `FemaleAristocratModel.java:17` (150 lignes).
- **Consommateur Java absent du port** :
  `core/event/ClientRegistryHandler.java:173`
  (`registerLayerDefinition(NORSEMEN_CHIEF, ModelChiefNorsemen::createMesh)`).
- **Sous un autre nom dans le port** : oui pour les tranches voisines — le registre
  des types de citoyen (`src/model_registry/mod.rs:1`, 42 lignes) et les modèles
  raiders (`src/raider_models/mod.rs:204`, `layer_definition`). Ce module-ci est
  le reste, jamais branché au renderer.
- **Verdict** : rendu client, hors périmètre jouable. Aucune ligne de SPEC à citer
  (SPEC.md absent de l'arbre, cf. méthode) ; le manque est dans la couche de rendu
  (`src/client_models/MANQUANT.md:13` §1, `:71` §3). Pas de raccordement chiffrable
  dans le périmètre actuel.

## 5. `manager_views` — 2353 lignes, 37 tests — `mort par construction`

- **Ce qu'il porte** : la table de correspondance des 17 interfaces de
  gestionnaires de colonie (209 membres) vers les symboles du port qui les portent
  (`src/manager_views/mod.rs:1` ; `ask` dans `src/manager_views/wiring.rs:371`).
- **Paquet Java** : `api/colony/managers/interfaces/` ; plus grosse classe
  `IRegisteredStructureManager.java:31` (286 lignes).
- **Consommateur Java absent du port** :
  `core/colony/buildings/AbstractBuilding.java:1739`
  (`colony.getCitizenManager().getCivilian(citizenId)`).
- **Sous un autre nom dans le port** : oui — les règles vivent dans les modules
  `manager_01` à `manager_07`, et `ask` ne fait que rendre leurs symboles.
  155 membres sur 209 ont une réponse, 44 ni réponse ni refus nommé
  (`src/manager_views/MANQUANT.md:3`).
- **Mort par construction** : le module dit lui-même que « le port ne rend pas
  d'objet gestionnaire — il n'en a pas, et il n'en veut pas »
  (`src/manager_views/mod.rs:14`). Sans objet `Colony.getCitizenManager()`, aucun
  appelant ne viendra : le raccordement exigerait de porter cet objet, contre le
  design énoncé. Les 44 membres sans réponse relèvent en outre pour l'essentiel
  d'un câblage monde/entité (§3, `src/manager_views/MANQUANT.md:61`).

## 6. `jei_transfer` — 2352 lignes, 66 tests — `client seul`

- **Ce qu'il porte** : le raccordement des recettes du lecteur de recettes (JEI)
  aux cases d'une fenêtre — catégories, grille, fenêtre, refus nommés
  (`src/jei_transfer/mod.rs:1`).
- **Paquet Java** : `core/compatibility/jei/transfer/` ; plus grosse classe
  `PrivateCraftingTeachingTransferHandler.java:31` (140 lignes).
- **Consommateur Java absent du port** : `core/compatibility/jei/JEIPlugin.java:217`
  (`addRecipeTransferHandler(new PrivateCraftingTeachingTransferHandler(…), RecipeTypes.CRAFTING)`,
  + `:218`, `:219`).
- **Sous un autre nom dans le port** : non — seule la constante de préfixe de clés
  JEI (`src/compatibility/recipes.rs:72`) existe hors module ; aucun handler,
  aucune catégorie enregistrée (mesuré : 0 symbole du module hors dossier).
- **Verdict** : écran client du lecteur de recettes. Le clic est porté, l'ouverture
  de catégorie n'existe pas côté SDK (`src/jei_transfer/MANQUANT.md:88` §3) ;
  SPEC.md absent de l'arbre, donc pas de ligne SPEC citable — l'exclusion se prouve
  par le paquet Java (`core/compatibility/jei/`) et la doc du module.

## 7. `misc_behaviour` — 2125 lignes, 44 tests — `bloque par l API`

- **Ce qu'il porte** : trois sujets sans rapport — la phrase de mort d'un citoyen
  (`death_message`), la taille d'un navire pirate (`ship_size`), la boîte
  surlignée temporaire (`timed_box`) (`src/misc_behaviour/mod.rs:52`).
- **Paquet Java** : trois sources — `CitizenCombatTracker.java:18` (124 lignes,
  `core/entity/citizen/`), `ShipSize.java:8` (93, `…/raid/pirateEvent/`),
  `TimedBoxRenderData.java:18` (93, `…/highlightmanager/`).
- **Consommateur Java absent du port** : `EntityCitizen.java:1591`
  (`getCombatTracker().getDeathMessage()`) ; `RaidManager.java:372`
  (`ShipSize.getShipForRaiderAmount(amount)`, aussi `:385`, `:397`) ;
  `WindowHutAllInventory.java:141` et `WindowSupplies.java:188`
  (`new TimedBoxRenderData(…)`).
- **Sous un autre nom dans le port** : partiellement — le gestionnaire de surbrillance
  vit dans `src/manager_01/highlight.rs:134` (la boîte s'y branche,
  `src/misc_behaviour/timed_box.rs:11`) et deux constantes de horde sont déjà
  réutilisées (`src/manager_03/raid.rs:124`, `:127`). Mais
  `ship_for_raider_amount` (`src/misc_behaviour/ship_size.rs:242`) fait 0 appel :
  les raids navires ne sont pas dans l'échelle du port
  (`src/manager_03/raid.rs:163`).
- **Plus petit raccordement** : l'appel `ship_for_raider_amount` est pur et prêt
  (~10 lignes au site de création d'un raid navire) — mais ce site n'existe pas
  encore. Le sujet principal reste bloqué par M-1
  (`src/misc_behaviour/MANQUANT.md:11` : aucune requête « ce type de dégâts est-il
  dans ce tag ? »), M-3 (`:109`, dessin de la boîte) et M-4 (`:163`, blueprint de
  navire). Verdict global : `bloque par l API`.

## 8. `recipe_utils` — 2080 lignes, 74 tests — `portable maintenant`

- **Ce qu'il porte** : `GenericRecipeUtils.create`/`filterInputs`, le calcul des
  restrictions de recherche d'une recette, et les types qui les portent
  (`src/recipe_utils/generic.rs:130`, `:84`).
- **Paquet Java** : `core/colony/crafting/` ; classe
  `GenericRecipeUtils.java:28` (152 lignes).
- **Consommateur Java absent du port** : `RecipeAnalyzer.java:74`
  (`GenericRecipeUtils.filterInputs(recipe, crafting.getIngredientValidator())`).
- **Sous un autre nom dans le port** : le type existe mais amputé —
  `GenericRecipe` (`src/crafting_api/recipes.rs:561`) n'a pas le champ
  `restrictions`, et sa conversion `RecipeStorage::generic()` (`:196`) passe par
  `from_storage` seul, sans le `CrafterRecipe` ni l'arbre que `create` exige
  (`src/recipe_utils/generic.rs:134`).
- **Plus petit raccordement** : ajouter le champ `restrictions` à `GenericRecipe`
  (`src/crafting_api/recipes.rs:561`, avec sa plomberie constructeur/`from_storage`)
  et faire passer `generic()` (`:196`) par `recipe_utils::create`
  (`src/recipe_utils/generic.rs:130`) en lui donnant le `CrafterRecipe` du port
  (`src/crafting/mod.rs:54`) et l'arbre de recherche. Aucune entrée SDK ne manque
  (le MANQUANT du module le dit : « ce n'est pas une demande d'API nouvelle »,
  `src/recipe_utils/MANQUANT.md:46` §2). **Diff estimé : ~40 lignes**, tests compris.

## 9. `building_events_api` — 1611 lignes, 38 tests — `mort par construction`

- **Ce qu'il porte** : le *contrat* des événements de bâtiment — les 7 classes
  (4 descriptions + 3 événements bus), ce que chacune porte, qui les écrit, dans
  quel ordre (`src/building_events_api/mod.rs:94`, `Classe`).
- **Paquet Java** : `core/colony/eventhooks/buildingEvents/` —
  `AbstractBuildingEvent.java:17` (124 lignes) — et
  `api/eventbus/events/colony/buildings/` — `BuildingConstructionModEvent.java:9`.
- **Consommateur Java absent du port** :
  `core/entity/ai/workers/AbstractEntityAIStructureWithWorkOrder.java:456`
  (`post(new BuildingConstructionModEvent(building, workOrderBuilding))`) ;
  enregistrement des descriptions dans
  `ModColonyEventDescriptionTypeInitializer.java:33`.
- **Sous un autre nom dans le port** : oui, entièrement — l'écrivain vit déjà dans
  `manager_04::building_events::complete` (`src/manager_04/building_events/complete.rs:252`)
  et la livraison dans `events::bus`. Le module le dit lui-même : « It is a
  **table**, not a machine […] `manager_04::building_events::complete` already does
  the writing » (`src/building_events_api/mod.rs:40`).
- **Mort par construction** : un second contrat pour un écrivain déjà porté —
  « le module est un contrat (table), pas un écrivain », aucun site réel
  (`src/manager_04/building_events/MANQUANT.md:252` §12). Câbler la table dans
  `complete` ne produirait qu'un `assert` creux. Le seul « raccordement » sensé est
  un ticket de retrait du doublon (cf. paragraphe final).

## 10. `settings_factories` — 1575 lignes, 25 tests — `bloque par l API`

- **Ce qu'il porte** : les 13 implémentations de `SettingsFactories` et les
  5 interfaces de fabriques de réglages — ce qu'une fabrique accepte, ce qu'elle
  sème, ce qu'elle refuse (`src/settings_factories/mod.rs:3` ;
  table `src/settings_factories/family.rs:349`, `seed` `:321`).
- **Paquet Java** : `core/colony/buildings/modules/settings/` —
  `SettingsFactories.java:28` (671 lignes).
- **Consommateur Java absent du port** :
  `core/colony/requestsystem/init/StandardFactoryControllerInitializer.java:84`
  (`registerNewFactory(new SettingsFactories.BoolSettingFactory())`, treize
  enregistrements jusqu'à `:96`).
- **Sous un autre nom dans le port** : les *noms* seulement — les 12 noms sont
  dans `DECLARED` (`src/rs_factory/init.rs:105`) avec leurs ids vérifiés (`:202`),
  mais `install_in_scope` (`:250`) n'enregistre que les 7 factories codées en dur
  du module `rs_factory` (12 lignes `OWNED`, `:127`). Aucun adaptateur ne relie
  les réglages au trait `Factory` (`src/rs_factory/factory.rs:50`, 7 méthodes sur
  `Tag`/`Compound`).
- **Plus petit raccordement** : un adaptateur générique au-dessus de `TABLE`/`seed`
  pour les familles Bool/Int/String, enregistré dans `install_in_scope` — partiel
  honnête : Block reste bloqué par §1 (`src/settings_factories/MANQUANT.md:8`,
  un `BlockItem` est un nom de registre) et Recipe par §3 (`:46`,
  `IRecipeStorage`/`IBuilding`), la moitié réseau par §6 (`:86`). **Diff estimé :
  ~100 lignes** pour le partiel.

## 11. `pathfinding_api` — 1407 lignes, 37 tests — `mort par construction`

- **Ce qu'il porte** : le contrat des 7 interfaces de
  `api/entity/pathfinding/` — ce qu'un job promet, ce qu'un navigator répond, ce
  qu'un stuck handler peut faire (`src/pathfinding_api/mod.rs:4`).
- **Paquet Java** : `api/entity/pathfinding/` ; plus grosse classe
  `proxy/IWalkToProxy.java:14` (103 lignes) ; 7 fichiers, 288 lignes,
  **toutes des interfaces** (`src/pathfinding_api/mod.rs:6`).
- **Consommateur Java absent du port** :
  `core/commands/citizencommands/CommandCitizenInfo.java:126`
  (`getStuckHandler().getStuckLevel()`) ; implémentation
  `MinecoloniesAdvancedPathNavigate.java:1286`.
- **Sous un autre nom dans le port** : oui — les implémentations vivent déjà dans
  `entity_pathfinding`, `navigation`, `pathfinding_proxy` et `registries`
  (`src/pathfinding_api/mod.rs:7`) ; `Installed`
  (`src/pathfinding_api/navigator.rs:163`) délègue à `entity_pathfinding` sans
  appelant de production hors tests.
- **Mort par construction** : `recalc()` « n'a pas de place dans ce port » — le
  contrat du port est un chemin fini remis au moteur
  (`src/pathfinding_api/MANQUANT.md:100` §4), et 4 membres sur 7 d'`IPathJob`
  n'ont aucun équivalent direct (§1, `:16`). Une interface dont les
  implémentations sont ailleurs et dont le membre central est explicitement sans
  objet ici n'aura pas d'appelant : il faudrait porter un navigateur persistant,
  ce que le port refuse par construction.

## Modules morts que la mesure rate

La mesure du ticket retire la déclaration `lib.rs` mais pas les commentaires :
les modules ci-dessous n'ont **aucun** appel réel hors de leur dossier — leur nom
n'y apparaît qu'en déclaration, en commentaire ou en chaîne littérale. Mesure
refaite par la méthode de la section « Méthode » (0 occurrence `<module>::` en
code, chaînes retirées) : ce ne sont pas les 11 du ticket, la liste est neuve.

| module | lignes / tests (`src/lib.rs`) | mentions hors dossier | appels réels | preuves hors dossier |
| --- | ---: | ---: | ---: | --- |
| `items_scrolls` | 2590 / 63 (`src/lib.rs:192`) | 2 | **0** | déclaration + doc `src/entity_other/potion.rs:217` ; pack vide : `ls data/*/item/*.json \| grep -iE 'scroll\|sign'` → 0 |
| `ui_window_09` | 3218 / 46 (`src/lib.rs:111`) | 4 | **0** | commentaires `src/client_gui/containers.rs:11`, `src/jei_transfer/mod.rs:176`, `src/jei_transfer/window.rs:49` |
| `ui_window_16` | 3363 / 42 (`src/lib.rs:118`) | 7 | **0** | commentaires `src/moduleviews/mod.rs:41`, `:114`, `:160`, `src/settings_factories/mod.rs:62`, `:65`, `:72` |
| `ui_window_17` | 2449 / 30 (`src/lib.rs:119`) | 5 | **0** | commentaires `src/client_gui/mod.rs:6`, `src/manager_07/building_requester/save.rs:71`, `:72`, `src/network_messages/effects.rs:458` |
| `job_views` | 1924 / 42 (`src/lib.rs:154`) | 2 | **0** | commentaire `src/manager_views/api.rs:391` |
| `path_results` | 1463 / 33 (`src/lib.rs:179`) | 7 | **0** | commentaires dans le module mort voisin : `src/pathfinding_api/job.rs:8`, `:17`, `src/pathfinding_api/mod.rs:28`, `:29`, `src/pathfinding_api/navigator.rs:19`, `:31` |
| `compat_journeymap` | 3435 / 75 (`src/lib.rs:185`) | 3 | **0** | commentaires `src/graves/mod.rs:35`, `:57` |
| `pathfinding_proxy` | 2120 / 46 (`src/lib.rs:144`) | 16 | **0** | 15 commentaires, dont `src/navigation/mod.rs:7` — cité comme « implémentation » par `pathfinding_api` (`src/pathfinding_api/mod.rs:9`), lui-même mort : le contrat et son implémentation se citent l'un l'autre sans qu'aucun des deux soit appelé |
| `combat_threat` | 2266 / 57 (`src/lib.rs:158`) | 5 | **0** | commentaires `src/entity_other/potion.rs:636`, `src/permissions_api/mod.rs:38`, `src/permissions_api/policy.rs:35`, `src/wire_tick/mod.rs:145` |
| `worldgen` | 2722 / 43 (`src/lib.rs:100`) | 21 | **0** | commentaires et chaînes de tags seulement, ex. `src/generation/constants.rs:202` (`"worldgen/biome"`) |
| `widgets` | 2807 / 55 (`src/lib.rs:102`) | 7 | **0** | commentaires, ex. `src/ui/mod.rs:69` (les widgets du SDK, pas ce module) |
| `crafter_recipes` | 2385 / 34 (`src/lib.rs:201`) | 2 + homonyme | **0** vers ce module | `src/data_listeners/mod.rs:52` déclare un *homonyme* (`data_listeners/crafter_recipes.rs`) ; commentaire `src/data_listeners/mod.rs:19` |

Total de cette section, hors `crafter_recipes` (homonyme) : **28 357 lignes**
mortes que le comptage du ticket ne voit pas — plus que les onze modules du
tableau. Deux exclusions mesurées, pour ne pas surcompter :

- `loops` (581 lignes) ferait partie de la liste à cette mesure, mais il est
  **vivant hors de `src/`** : `horizon-mod.toml:25`
  (`helper = "src/loops/hut_tick.rs"`, boucle native publiée par le jeu). La mesure
  rate dans les deux sens.
- Les **homonymes** qui simulent des appels : `graves` (2299 lignes,
  `src/lib.rs:188`) n'a aucun appel vers son propre dossier — les chemins existants
  visent `manager_05::graves` (`src/manager_05/mod.rs:82`) ; `cavalry` (4194
  lignes, `src/lib.rs:186`) de même — les chemins visent `entity_ai::cavalry`
  (`src/entity_ai/tests.rs:11`). Ces deux-là sont morts aussi, mais leur nom
  apparaît en code, donc hors du critère strict ci-dessus.

## Les trois raccordements les moins chers à écrire en tickets

Dans l'ordre de coût estimé — un seul est un câblage complet, les deux autres
sont dits pour ce qu'ils sont :

1. **`building_events_api` — ticket de retrait du doublon (~15 lignes).** Le
   consommateur vit déjà sous un autre nom :
   `manager_04::building_events::complete` (`src/manager_04/building_events/complete.rs:252`)
   écrit, `events::bus` livre, et le module avoue être une table
   (`src/building_events_api/mod.rs:40`). Le ticket retire le `pub mod`
   (`src/lib.rs:161`) et laisse un renvoi de documentation dans
   `manager_04::building_events` ; les 38 tests du contrat restent utiles comme
   census du contrat ou disparaissent avec lui — décision à y écrire.
2. **`recipe_utils` vers `crafting_api` (~40 lignes, le seul `portable maintenant`
   complet).** Appelant : `src/crafting_api/recipes.rs:196` (`generic()`), champ à
   ajouter : `restrictions` sur `GenericRecipe` (`:561`), fonction à brancher :
   `recipe_utils::create` (`src/recipe_utils/generic.rs:130`) avec le
   `CrafterRecipe` de `src/crafting/mod.rs:54`. Aucune entrée SDK manquante
   (`src/recipe_utils/MANQUANT.md:46`).
3. **`settings_factories` — ticket partiel Bool/Int/String (~100 lignes).**
   Appelant : `install_in_scope` (`src/rs_factory/init.rs:250`) ; adaptateur à
   écrire sur le trait `Factory` (`src/rs_factory/factory.rs:50`) au-dessus de
   `TABLE`/`seed` (`src/settings_factories/family.rs:349` / `:321`). Les familles
   Block et Recipe restent bloquées (§1/§3 du MANQUANT du module) : le ticket doit
   le dire dans son titre, pas le découvrir.

Non retenu, à un appel près : `ship_for_raider_amount` coûte ~10 lignes
(`src/misc_behaviour/ship_size.rs:242`), mais aucun site d'appel n'existe tant que
les raids navires ne sont pas portés (`src/manager_03/raid.rs:163`) — ce ticket
appartient au port des raids navires, pas à celui-ci.
