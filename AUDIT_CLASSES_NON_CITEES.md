# Audit — les 40 classes Java les plus lourdes jamais citées (arbre fusionné)

**Verdict général : mesuré, pas opiné.** Chaque ligne du tableau porte un compteur
(lignes Java, formule ci-dessous) ou un `fichier:ligne` vérifiable sur l'arbre mesuré.
Ce document ne porte aucune classe : c'est une carte pour les tickets suivants.

## Mesure (reproductible)

- **SHA mesuré** : `174a8bcfca9574546bf5782ab32f3f50b04d9b34`
  (`bureau/integration`, commit du 2026-12-10 01:28:09 +0100,
  « fusion T-0105: add_target des deux modules d'IA n'est plus recopie »).
  Le ticket citait `fb06d3b9` comme sommet au 10/12 : c'est la base de cette branche ;
  `bureau/integration` avait avancé au moment de la mesure, donc c'est `174a8bcf`
  qui est mesuré et cité partout ci-dessous.
- **Extraction et comptage exacts** (depuis le worktree du ticket, sur l'hôte `deb`) :

  ```sh
  git archive bureau/integration src | tar -x -C /tmp/arbre-audit-T0116
  ~/bin/port-etat.py --repo /tmp/arbre-audit-T0116 --json /tmp/etat-T0116.json --out /tmp/ETAT-T0116.md
  ```

- **Résultat** : `1849/2062 classes citées, 213 jamais citées`
  (contre `1831/2062`, 231 jamais citées dans `ETAT.md` du 10/12 00:18, mesuré sur
  `master` (`3c84be50`) : l'arbre fusionné a **18 classes citées de plus**).

## Méthode

- « Citée » = définition de `port-etat.py` (`audit_java`) : le nom de la classe suivi de
  `.java` (`\b<Classe>\.java\b`) apparaît dans un `*.rs` de `src/`. Une classe portée sans
  que son `.java` soit jamais écrit dans le Rust est donc « jamais citée » par construction —
  c'est exactement ce que le verdict `portee ailleurs` doit prouver autrement.
- Lignes Java = compte de `port-etat.py` : nombre de `\n` du fichier **+ 1**.
  Les 213 jamais citées totalisent **15 217 lignes** ainsi comptées ; les 40 ci-dessous, **8 000**.
- Tri décroissant des lignes, 40 premières. **Pas d'égalité au seuil** : la 40e
  (`SleepingParticle`, 115) précède la 41e (`DefaultRecruitmentItemsProvider`, 114).
  Égalités internes : 173 (n°19/20), 163 (n°25/26), 152 (n°28/29), 119 (n°37/38), 115 (n°39/40) —
  l'ordre entre égales suit le tri de `port-etat.py`, donc l'ordre `rglob`.
- Collisions de nom court : 2 105 fichiers `.java`, 2 062 noms de classes distincts,
  10 noms en double dont un seul parmi les jamais citées (`package-info`, hors top 40).
  Aucune des 40 n'est un nom en double : chaque ligne désigne un seul fichier.
- **Règle de verdict, appliquée dans cet ordre :**
  1. `portee ailleurs` seulement si une implémentation Rust du comportement existe
     (type, fonction) — une ligne de catalogue ou un nom dans une table ne suffit pas ;
  2. `API manquante` si un `MANQUANT.md` de l'arbre mesuré nomme un primitif SDK/outillage
     absent qui bloque la classe (ligne citée) ;
  3. `client hors SPEC` si la nature Java est GUI, rendu/particules, ou intégration d'un
     autre mod — `projects/port-horizon/SPEC.md:28` : « les parties client (GUI, rendu)
     tant que l'API native ne les expose pas » ;
  4. `a porter` sinon (résiduel : pas d'implémentation, pas de primitif nommé manquant).
- **Vérifier une preuve** : les chemins Rust/Markdown sont ceux de l'arbre extrait
  (`/tmp/arbre-audit-T0116/src/...` ci-dessus), ou, sans extraction :
  `git show 174a8bcfca9574546bf5782ab32f3f50b04d9b34:<path> | sed -n '<n>p'`.
  Les chemins Java sont relatifs à la racine Java
  (`minecolonies-src/src/main/java/com/minecolonies/...`).

## Les 40 classes

| # | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 1 | MinecoloniesMinecart | com.minecolonies.api.entity.other | 411 | API manquante | `src/navigation/MANQUANT.md:100` (« Aucun verbe qui crée une entité d'un type donné », wagonnet §4) ; nom à `:96` |
| 2 | CombinedItemHandler | com.minecolonies.api.inventory.api | 377 | API manquante | `src/tile_entities/MANQUANT.md:182` (§15 « Manque ») ; en-tête du fichier `:4` (« toutes sont une API absente du SDK ») |
| 3 | PermissionsView | com.minecolonies.core.colony.permissions | 375 | API manquante | `src/permissions_api/MANQUANT.md:33` (`ColonyPlayer` porte `id,name,rank` ; le port n'a que `id→rank`) et `:37` (`getOwnerName` sans source). Homonyme à ne pas confondre : `src/network/permissions.rs:100` est le struct du *message* `PermissionsMessage`, pas cette classe cliente (`Map<UUID,ColonyPlayer>` en Java `:30`) |
| 4 | ICraftingBuildingModule | com.minecolonies.api.colony.buildings.modules | 338 | a porter | `src/main/java/com/minecolonies/api/colony/buildings/modules/ICraftingBuildingModule.java` ; seul écho Rust : l'étiquette `src/colony_modules/container.rs:44` ; l'état « liste de recettes » de l'impl est absent (`src/colony_buildings/MANQUANT.md:22`) |
| 5 | BuildingHospital | com.minecolonies.core.colony.buildings.workerbuildings | 330 | a porter | `src/main/java/com/minecolonies/core/colony/buildings/workerbuildings/BuildingHospital.java` ; la ligne de catalogue `src/colony_buildings/catalog.rs:141` ne porte que le kind et ses modules : `bedMap`/`patients`/`registerPatient`/`getRequiredItemsAndAmount` n'ont pas de type Rust — les lits arrivent en fait (`src/entity_ai/facts.rs:493`), le patient en drapeau (`src/entity_ai/sick.rs:82`) |
| 6 | ChunkCache | com.minecolonies.core.entity.pathfinding.world | 312 | a porter | `src/main/java/com/minecolonies/core/entity/pathfinding/world/ChunkCache.java` ; `src/entity_pathfinding/MANQUANT.md:136` (« `ChunkCache` reste à porter si ce coût se mesure ») — différé rédactionnel, le remplaçant `WorldView` existe (`:130`) |
| 7 | BuildingCook | com.minecolonies.core.colony.buildings.workerbuildings | 298 | a porter | `src/main/java/com/minecolonies/core/colony/buildings/workerbuildings/BuildingCook.java` ; kind seul en `src/colony_buildings/catalog.rs:110` ; ni `customers` ni `storeCustomer` dans `src/entity_ai` (grep : 0), la position assise est un fait fourni (`src/entity_ai/facts.rs:469`) |
| 8 | InventoryFunctions | com.minecolonies.api.util | 250 | portee ailleurs | `src/inventory/slots.rs:109` (`insert` ; aussi `:84` `count`, `:95` `first_slot_of`, `:166` `extract`) ; l'audit du module conclut « déjà — `inventory::slots`/`engine` » (`src/util_api/RAPPORT.md:35`) |
| 9 | ICompatibilityManager | com.minecolonies.api.compatibility | 249 | API manquante | `src/tile_entities/MANQUANT.md:96` (« Manque : `ICompatibilityManager.getCreativeTab` ») ; sérialisation non portée, tables écran seulement (`src/network/MANQUANT.md:31`). Pas un autre mod : `src/compat_mods/RAPPORT.md:55` |
| 10 | PlantationFieldsModuleWindow | com.minecolonies.core.client.gui.modules.building | 244 | client hors SPEC | `src/main/java/com/minecolonies/core/client/gui/modules/building/PlantationFieldsModuleWindow.java:33` (`extends AbstractModuleWindow`) ; seule trace Rust : la ligne de catalogue de données `src/client_gui/modules.rs:371` (resources/vue/règle), pas la fenêtre |
| 11 | DefaultStoriesProvider | com.minecolonies.core.generation.defaults | 234 | API manquante | Table des providers `src/game_events/gather_data.rs:57` (Half::Client) ; branche `GatherDataHandler` 41 providers sans outil : `src/game_events/MANQUANT.md:180`, primitif exact `:187` (`cargo horizon-mod datagen` absent) |
| 12 | CitizenArmorLayer | com.minecolonies.core.client.render | 215 | client hors SPEC | `src/main/java/com/minecolonies/core/client/render/CitizenArmorLayer.java:43` (`extends HumanoidArmorLayer`) ; « non porté… appartiennent au jeu » (`src/render/MANQUANT.md:182`) |
| 13 | ICivilianData | com.minecolonies.api.colony | 212 | a porter | `src/main/java/com/minecolonies/api/colony/ICivilianData.java` (27 méthodes) ; aucun type Rust ne répond à l'interface : le record colonie est une tranche (`src/colony/colonie.rs:120`, doc `:116`), la saturation est en fonctions (`src/visitors/stay.rs:125`) |
| 14 | IPermissions | com.minecolonies.api.colony.permissions | 192 | portee ailleurs | Masque : `src/colony/permissions.rs:26` (`Rank`, + `Members` `:237`) ; résolution : `src/permissions_api/policy.rs:400` (`Rules::may`). Reste nommé manquant : 3 méthodes + noms (`src/permissions_api/MANQUANT.md:12`) |
| 15 | StandardRequestSystemCrafterJobDataStore | com.minecolonies.core.colony.requestsystem.data | 188 | a porter | `src/main/java/com/minecolonies/core/colony/requestsystem/data/StandardRequestSystemCrafterJobDataStore.java` ; « rien — M-1 » (`src/rs_management/RAPPORT.md:73`) : doit devenir des champs de la structure du job, pas un type magasin (`src/rs_management/MANQUANT.md:20`) |
| 16 | CachingBlockLookup | com.minecolonies.core.entity.pathfinding.world | 187 | a porter | `src/main/java/com/minecolonies/core/entity/pathfinding/world/CachingBlockLookup.java` ; même §5 que n°6 (`src/entity_pathfinding/MANQUANT.md:121`, conclusion `:136`) |
| 17 | IResolverHandler | com.minecolonies.api.colony.requestsystem.management | 183 | portee ailleurs | `src/colony_requests/assignment.rs:58` (`Assignment`, le livre) + `src/rs_management/resolver.rs:116` (`on_colony_update`) ; « porté ailleurs » dit par le module (`src/rs_management/RAPPORT.md:57`) |
| 18 | DefaultSoundProvider | com.minecolonies.core.generation.defaults | 176 | API manquante | `src/game_events/gather_data.rs:54` ; même primitif datagen absent (`src/game_events/MANQUANT.md:187`) |
| 19 | StandardRequestableTypeRequestResolverAssignmentDataStore | com.minecolonies.core.colony.requestsystem.data | 173 | portee ailleurs | `src/rs_management/store.rs:431` (`Body::Types`, enum `:425`) |
| 20 | StandardRequestResolversIdentitiesDataStore | com.minecolonies.core.colony.requestsystem.data | 173 | portee ailleurs | `src/colony_requests/chain.rs:264` (`Chain`) ; « porté ailleurs : `colony_requests::Chain` » (`src/rs_management/RAPPORT.md:71`) |
| 21 | StandardProviderRequestResolverAssignmentDataStore | com.minecolonies.core.colony.requestsystem.data | 170 | portee ailleurs | `src/rs_management/store.rs:428` (`Body::Providers`, enum `:425`) |
| 22 | RecipeAnalyzer | com.minecolonies.core.colony.crafting | 169 | a porter | `src/main/java/com/minecolonies/core/colony/crafting/RecipeAnalyzer.java` ; seul le record de sortie existe (`src/compatibility/recipes.rs:472`, en-tête `:51`), construit seulement en tests (`:1028`) — les fonctions d'analyse (grep `pub fn analyze` : 0) sont absentes |
| 23 | AbstractCivilianEntity | com.minecolonies.api.entity.citizen | 169 | a porter | `src/main/java/com/minecolonies/api/entity/citizen/AbstractCivilianEntity.java` ; aucun `queue_sound`/`setCivilianData` implémenté (grep `src/` : seuls commentaires, ex. `src/entity/visitor/mod.rs:58`) ; fragment : clé UUID de la carte de sons `src/manager_01/sound.rs:7` |
| 24 | QuestTranslationProvider | com.minecolonies.core.generation.defaults | 165 | API manquante | `src/game_events/gather_data.rs:59` (Half::Both) ; même primitif datagen absent (`src/game_events/MANQUANT.md:187`) |
| 25 | ItemListModule | com.minecolonies.core.colony.buildings.modules | 163 | a porter | `src/main/java/com/minecolonies/core/colony/buildings/modules/ItemListModule.java` ; les listes existent comme lignes (`src/building/behaviour/modules.rs:171`) mais leur contenu est absent (`src/colony_buildings/MANQUANT.md:25`) et l'appartenance est un fait fourni (`src/ai_work_04/facts.rs:185`) |
| 26 | StandardRequestSystemDeliveryManJobDataStore | com.minecolonies.core.colony.requestsystem.data | 163 | a porter | `src/main/java/com/minecolonies/core/colony/requestsystem/data/StandardRequestSystemDeliveryManJobDataStore.java` ; « rien — M-1 » (`src/rs_management/RAPPORT.md:74`, jumeau livreur décrit en `src/rs_management/MANQUANT.md:10`) |
| 27 | GraveyardManagementWindow | com.minecolonies.core.client.gui.modules.building | 154 | client hors SPEC | `src/main/java/com/minecolonies/core/client/gui/modules/building/GraveyardManagementWindow.java:22` (`extends AbstractModuleWindow`) ; ligne de catalogue seulement (`src/client_gui/modules.rs:377`) |
| 28 | DefaultEntityIconProvider | com.minecolonies.core.generation.defaults | 152 | API manquante | `src/game_events/gather_data.rs:56` ; même primitif datagen absent (`src/game_events/MANQUANT.md:187`) — génération au build, pas du rendu runtime |
| 29 | IAnimalData | com.minecolonies.api.colony | 152 | portee ailleurs | `src/manager_03/animal.rs:87` (`Entry`) ; la table des méthodes mappe `IAnimalData` vers ce type (`src/manager_views/wiring.rs:126`) |
| 30 | IRequestHandler | com.minecolonies.api.colony.requestsystem.management | 152 | portee ailleurs | `src/requests/queue.rs:44` (`Queue`) + table des transitions `src/colony_requests/transition.rs:118` (`Move`) ; « porté ailleurs » (`src/rs_management/RAPPORT.md:56`) |
| 31 | IBuildingExtension | com.minecolonies.api.colony.buildingextensions | 151 | portee ailleurs | `src/manager_02/building_extension.rs:398` (`Extension` ; `:400` rattache `kind` à `getBuildingExtensionType`). Hors portée ici : forme réseau et registre client par position (`src/ui_window_09/MANQUANT.md:86`) |
| 32 | IChunkmanagerCapability | com.minecolonies.api.colony | 146 | API manquante | Pas de moment « attache une capacité » (`src/game_events/MANQUANT.md:24`, fichiers capabilityproviders sans remplaçant exact `:26`) ; la file des chunks non chargés n'existe pas (`src/colony_commands/MANQUANT.md:13`) |
| 33 | EnchanterStationModuleWindow | com.minecolonies.core.client.gui.modules.building | 132 | client hors SPEC | `src/main/java/com/minecolonies/core/client/gui/modules/building/EnchanterStationModuleWindow.java:29` (`extends AbstractModuleWindow`) ; zéro occurrence du nom dans `src/` (grep, voir Méthode) |
| 34 | EntityListModule | com.minecolonies.core.colony.buildings.modules | 130 | a porter | `src/main/java/com/minecolonies/core/colony/buildings/modules/EntityListModule.java` ; ligne de catalogue `src/building/behaviour/modules.rs:168` seulement : l'appartenance arrive en booléen (`src/combat_threat/MANQUANT.md:102`) |
| 35 | RenderTypes | com.minecolonies.core.client.render.worldevent | 125 | client hors SPEC | `src/main/java/com/minecolonies/core/client/render/worldevent/RenderTypes.java` (`RenderType.create`, `GL_ALWAYS`) ; « aucun équivalent… Horizon dessine, un mod décrit » (`src/render/MANQUANT.md:82`, §4 `:74`) |
| 36 | IBuilderWorkOrder | com.minecolonies.api.colony.workorders | 122 | portee ailleurs | `src/colony/ordre.rs:115` (`WorkOrder`, réexporté `src/ai/facts.rs:645` avec le mapping `:633`) ; `requested` en `src/ai/facts.rs:791`, montant calculé en `src/ai_build/materials.rs:365`. Limite dite par le port : 4 clés non sauvées (`src/workorders_core/MANQUANT.md:46`) |
| 37 | Suppression | com.minecolonies.api.util.constant | 119 | a porter | `src/main/java/com/minecolonies/api/util/constant/Suppression.java` ; constantes de noms Sonar seulement (`src/util_api/MANQUANT.md:136`, ex. `UNCHECKED` Java ligne 16) — résiduel sans comportement |
| 38 | PrivateCrafting | com.minecolonies.api.colony.requestsystem.requestable.crafting | 119 | a porter | `src/main/java/com/minecolonies/api/colony/requestsystem/requestable/crafting/PrivateCrafting.java` (champs `stack/count/minCount/recipeToken`, Java `:33`) ; seul le vocabulaire de type existe (`src/colony_requests/chain.rs:82`) et le test exige qu'aucune factory crafting ne soit portée (`src/colony_requests/factories/mod.rs:1074`) |
| 39 | DomumOrnamentumUtils | com.minecolonies.core.util | 115 | client hors SPEC | Intégration d'un autre mod : imports `com.ldtteam.domumornamentum...` (Java lignes 3-5) ; le SDK « n'exporte aucun type d'un autre mod » (`src/util/MANQUANT.md:37`) |
| 40 | SleepingParticle | com.minecolonies.core.client.particles | 115 | client hors SPEC | `src/main/java/com/minecolonies/core/client/particles/SleepingParticle.java:12` (`extends TextureSheetParticle`) ; l'homonyme Rust `src/network/particles.rs:204` est le message réseau (`:201`), pas la particule |

## Totaux

| Verdict | Classes | Détail |
|---|---|---|
| portee ailleurs | 10 | n° 8, 14, 17, 19, 20, 21, 29, 30, 31, 36 |
| client hors SPEC | 7 | n° 10, 12, 27, 33, 35, 39, 40 |
| API manquante | 9 | n° 1, 2, 3, 9, 11, 18, 24, 28, 32 |
| a porter | 14 | n° 4, 5, 6, 7, 13, 15, 16, 22, 23, 25, 26, 34, 37, 38 |

- **Total des lignes Java classées `a porter` : 2 897 lignes** (14 classes ;
  somme vérifiée classe par classe : 338+330+312+298+212+188+187+169+169+163+163+130+119+119).
  Dont 119 lignes de constantes Sonar sans comportement (n°37) et 499 lignes
  de cache de cheminement explicitement différées « si ce coût se mesure » (n°6+16).
- **Total des classes jamais citées sur l'arbre fusionné mesuré : 213**
  (1849/2062 citées), soit 15 217 lignes Java ; le top 40 en représente 8 000 (53 %).
- Ce que « citée » ne dit pas (rappel de `port-etat.py`) : une classe citée n'est pas
  prouvée fidèle, et une classe `portee ailleurs` ici l'est au sens « le comportement a un
  propriétaire Rust cité », pas au sens d'une fidélité ligne à ligne — celle-ci reste
  l'affaire des audits de modules, pas de ce comptage.
