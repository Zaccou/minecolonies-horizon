# Ce que les vues de modules ne portent pas

Le dossier Java est `core/colony/buildings/moduleviews/` — 35 fichiers, 3 022 lignes.
`src/moduleviews/CLASSES` dit, fichier par fichier, où chacun est allé. Ce fichier dit
ce qui **n'est pas** dans le port, et ce que ça coûte.

## 1. Le paquet : `serializeToView` / `deserialize`

**Ce qui manque.** Les 35 vues lisent un `FriendlyByteBuf`, et l'ordre des champs de ces
35 paquets n'est nulle part. C'est la moitié « transport » de chaque vue : 6 champs pour
`WorkerBuildingModuleView.java:91-109`, 5 pour `BuildingResourcesModuleView.java:44-64`,
5 pour `CraftingModuleView.java:77-129` (dont deux listes de NBT), 3 pour
`GraveyardManagementModuleView.java:43-66`.

**Ce que ça coûte.** Rien tant que le port n'a pas de second côté : un mod wasm n'envoie
pas de paquet, et les valeurs arrivent par le compound de la hutte
(`crate::building::nbt`). Le jour où un client parlera au serveur du port, l'ordre des
champs sera à relever dans Java — il n'est pas à deviner.

**Ce qui est porté à la place.** Les règles que ces paquets alimentent : combien de
sièges, qui est accepté, ce que la liste garde, ce que l'onglet liste. Une vue dont le
seul contenu est un champ et un getter (`EnchanterStationsModuleView`,
`WarehouseOptionsModuleView`, `ToolModuleView`) n'a que ce champ.

## 2. `DOCraftingModuleView` : le prédicat vient du producteur

`DOCraftingModuleView.java:13-35` étend `CraftingModuleView` et ajoute un
`Supplier<OptionalPredicate<ItemStack>>` : le cutter de l'architecte n'accepte que les
ingrédients que la **fabrique du module** déclare valides. Le producteur est un
`ModuleProducer` du registre des bâtiments, et `mod_api` n'expose aucun appel de registre
pour le lui demander (`crate::colony_buildings::catalog` porte la **liste** des modules
d'une hutte, pas les lambdas qu'ils capturent).

Ce qui manquerait pour le porter : un appel de registre qui rende le producteur, ou la
liste des ingrédients acceptés écrite en données. Aucun des deux n'existe ; un prédicat
inventé serait une règle sans source.

## 3. Les fenêtres, les icônes et les clés de langue

`getWindow()` rend un `BOWindow` (`ItemListModuleView.java:142-145`), `getIcon…` une
`ResourceLocation` (`:147-151`), `getDesc()` un `Component.translatable`
(`WorkerBuildingModuleView.java:118-121`). Les trois sont hors du port : la table des 24
fenêtres est `crate::client_gui::modules`, les icônes n'ont pas d'équivalent, et les clés
de langue vivent dans `assets/minecolonies/lang/`, qu'aucun module de code ne possède.

Trois classes sont **entièrement** cela et n'ont donc rien à porter —
`ColonyConnectionModuleView`, `UniversityResearchModuleView`,
`MinerGuardAssignModuleView` : elles ne désérialisent rien et ne calculent rien.

## 4. `EnchanterStationsModuleView` : la vue est une `List`, le module une `Map`

La vue tient une `List<BlockPos>` (`:25`, `:53-57`) et son `addWorker` ajoute sans
vérifier (`:55`) : deux clics sur la même station font deux entrées. Le module serveur,
lui, tient une `Map<BlockPos, Boolean>` (`EnchanterStationsModule.java:34`), donc une
seule. Rien dans la vue ne dédoublonne, et `removeWorker` retire la **première**
occurrence (`:66`).

Le port ne suit pas la vue : la sélection des stations est
`crate::ai_work_12::facts` (le module), qui ne peut pas contenir deux fois la même
position. C'est un écart de la vue Java, pas une règle à imiter — et il n'est pas
réparable côté port, qui n'a qu'un côté.

## 5. `.distinct()` est une identité d'objet, le port dédoublonne par position

`FieldsModuleView.java:119` et `:142` appellent `.distinct()` sur un flux
d'`IBuildingExtension`. En Java c'est `equals`, donc l'identité de l'objet : deux
extensions distinctes à la même position resteraient deux. Le port
(`lists::Fields::listed`) dédoublonne par position, parce qu'une extension **est**
identifiée par sa position des deux côtés (le module serveur les range dans une `Map`
par `BlockPos`). Aucun cas réel ne diffère : deux extensions à la même position ne
peuvent pas exister dans la colonie.

## 6. Ce que les tests de `fields` laissent à l'appelant

- `canAssignFieldOverride` — la seconde moitié de `canAssignField` — n'est pas une règle
  de la vue : chaque bâtiment l'implémente. Pour la plantation c'est
  `crate::plantation_specific::field::may_assign` (un nombre de champs **et** un nombre
  de cultures) ; pour le fermier il n'y a rien. `lists::Fields::has_room` porte la
  première moitié seule, dans l'ordre de Java (`&&`).
- `getSqDistance(buildingView)` demande les deux positions ; le port reçoit la distance
  déjà calculée dans `lists::Field::distance`.

## 7. `getResearchRequirement` : la recherche n'est pas dans la vue

`WorkerBuildingModuleView.java:204-207` rend une `ResourceLocation` que le paquet a
portée (`:105-108`), et la fenêtre grise le bouton tant qu'elle n'est pas satisfaite
(`crate::ui_window_03::hire::Module::research_done` la reçoit déjà évaluée). Qui
l'évalue est `IResearchEffectManager` — `crate::research`. Rien à porter ici.

## 8. Les vues qui n'ont pas de moitié serveur

Huit clés de module existent **uniquement** en tant que vues
(`crate::colony_buildings::key::ModuleKey::is_view_only` : `craft_task_view`,
`courier_task_view`, `work_order_view`, `university_research`, `miner_guard_assign`, les
trois sceptres). Trois d'entre elles portent une règle et sont ici : les deux onglets de
tâches (`tasks`) et les outils (`panels::TOOLS`). Les cinq autres ne calculent rien.
