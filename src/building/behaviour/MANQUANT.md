# MANQUANT — ce que `src/building/behaviour` demande et que ce module ne peut pas fournir

Écrit par l'agent qui a porté la pose, l'amélioration, la casse et la table des modules ;
mis à jour par l'agent de l'audit de fidélité. Tout ce qui suit est un manque **mesuré**, pas une
supposition : chaque entrée dit ce qui échoue aujourd'hui, où, et le changement exact qui le débloque.

## 1. La déclaration du module — **résolu**

`src/building/mod.rs` déclare désormais `pub mod behaviour;` (ligne 41) et réexporte les deux refus,
les trois transitions et la table des modules. Le module est compilé et testé avec le reste du crate.
Le module n'ajoute **aucune** dépendance et n'appelle **aucune** API du SDK : `mod_api` n'est pas
même importé. Il se sert de `crate::building` (`Standing`, `Building`, `Footprint`, `Kind`,
`Site`, `Rules`, `Refusal`), de `crate::colony` (`Colony`, `WorkType`), de `crate::founding`
(`plan`, `Ground`, `Rules`, `Refusal`, `Placed`), de `crate::jobs` (`Job`, `employ`, `EMPLOYMENTS`)
et, depuis l'audit, de `crate::colony_buildings` (`ModuleKey`, `staff_pool`, `StaffPool`) pour ne pas
écrire une deuxième fois la règle du pool d'embauche.

## 2. Ce que la casse ne peut pas rendre : l'inventaire plein

`Refusal::InventoryFull` existe et n'est jamais levée. Java refuse le ramassage quand le joueur n'a
pas de place (`AbstractBuilding.java:849-852`, `WARNING_BUILDING_PICKUP_PLAYER_INVENTORY_FULL`) ;
le port a un `crate::inventory::Inventory`, mais pas le lien entre une `ItemName` et une place
libre chez un joueur. `casse::pickup` refuse donc **seulement** la hutte imbriquée et laisse le
plein à l'appelant.

## 3. Le prestige n'est pas calculable

`Recalculated::Prestige` nomme l'étape, rien ne la fait : Java lit une note de coût sur le
blueprint (`SchemAnalyzerUtil.analyzeSchematic(blueprint).costScore`,
`AbstractBuilding.java:979-991`), c'est-à-dire une analyse de structure que `port-blueprint` sait
lire mais que `src/building` n'expose pas encore. Tant que ce n'est pas là, `Step` ne porte pas de
champ prestige.

## 4. Le recensement des citoyens compte une tête par bâtiment

Java somme `getAllAssignedCitizen().size()` module par module (`CitizenManager.java:433-438`) ;
`building::Building` ne tient **qu'un** travailleur pour tout le bâtiment (`instance.rs`, *one
worker per building*). Conséquence mesurée : une école de niveau 3 avec un professeur et six
élèves compte 1 tête ici et 7 là-bas, et une caserne de niveau 3 avec trois gardes compte 1 au lieu
de 3 — le plafond d'une caserne est le **total du bâtiment**, pas cinq modules fois le niveau
(`GuardBuildingModule.java:77-80`). Ce n'est pas un bug du recensement, c'est la limite du modèle
en dessous.

## 5. Le mode d'embauche n'existe pas sur un bâtiment

Le recensement Java traite une résidence `HiringMode.LOCKED` différemment des autres
(`CitizenManager.java:442-450` : elle compte ses habitants *assignés*, pas sa capacité).
`network::buildings::HiringMode` existe, mais `building::Building` ne porte pas ce champ, donc
`amelioration::census` compte toujours la capacité d'un `living`.

## 6. Pas d'arbre de recherche

`amelioration::Research` est une valeur que l'appelant fournit : `has_effect` (l'arbre connaît-il
cette hutte) et `strength` (jusqu'à quel niveau). Java les lit dans la colonie
(`AbstractBuilding.java:786-798`). Le port n'a pas de `ResearchManager`, donc
`Research::none()` est le seul défaut sûr — et c'est exactement le comportement de Java pour une
hutte que l'arbre ne cite pas.

## 7. Pas de retrait sur `Standing`

`Standing` sait `insert` et `at`, pas `remove` (`src/building/requirements.rs`). La casse planifie
donc sur un `&Standing` et applique sur un `&mut Colony` : `casse::demolish` retire le record et
les enfants, `Standing` ne bouge pas. Un `Standing::remove(at)` rendrait `demolish` inutile et
permettrait de recalculer le recensement après coup.

## 8. La boîte d'un bâtiment n'est pas sur le bâtiment

`casse::plan` prend `plot: Footprint` en argument : `building::Building` ne garde pas les coins de
son schéma (Java les recalcule depuis le block entity,
`AbstractSchematicProvider.java:266-286`). L'appelant les tient de `founding::Placed::footprint`
ou du blueprint.

## 9. Le chantier (construction tape) est du contenu absent

`casse::Tape` calcule l'anneau à balayer (`ConstructionTapeHelper.java:192-202`) mais
`minecolonies:blockconstructiontape` fait partie des 143 items que `MANQUANTS.md` (racine) liste
comme absents du port. Poser et retirer la bande est donc un appel au monde, pas une écriture de ce
module.

## 10. Une incohérence de nom relevée en passant

`colony::Building` stocke le type dans un `String` et `src/colony/colonie.rs` le remplit avec un
nom de **bloc** (`"minecolonies:blockhutbuilder"`) dans ses propres tests, alors que Java y met le
nom d'**entrée** (`ModBuildings.BUILDER_ID`, donc `minecolonies:builder`) et que
`building::Building::to_compound` écrit bien le chemin d'entrée. `founding::hut_of` et
`behaviour::pose` attendent le chemin d'entrée : un enregistrement au nom de bloc est refusé en
`UnknownKind`. Ce n'est pas corrigé ici (le fichier n'est pas à moi) ; c'est signalé parce qu'un
test de colonie qui passerait par `hut_of` échouerait pour cette raison.

## 11. Ce qu'une embauche et un renvoi ne font pas

`Building::hire` et `Building::fire` ne touchent qu'un identifiant. Java fait deux chaînes :

- **embaucher** — `assignCitizen` refuse si le citoyen est déjà là, si le module est plein ou s'il
  est nul, puis crée le métier s'il n'en a pas, demande `job.assignTo(module)` et ajoute au module
  (`WorkerBuildingModule.java:98-118`, `AbstractAssignedCitizenModule.java:54-73`) ;
- **renvoyer** — `removeCitizen` retire de la liste, appelle `onRemoval`, qui annule le métier
  (`WorkerBuildingModule.java:217-226`) et libère le lit pour un travailleur qui dort sur place
  (`WorkAtHomeBuildingModule.java:78-81`).

Le port n'a ni citoyen, ni métier, ni lit : `hire` dit seulement *cette hutte est libre et
construite*, `fire` rend l'identifiant. L'appelant doit faire le reste — c'est le prix du modèle
« un enregistrement, pas une entité ». Le refus nommé, lui, est fidèle : `Occupied` recouvre le
« déjà assigné » et le « plein » de Java, qui sont le même cas tant qu'une hutte n'a qu'un siège.

## 12. La liste d'entités de garde : la vue, le message et le registre restent à brancher

`entity_list` porte le contenu du module `guard_entity_list` (`EntityListModule.java`,
tag `newmoblist`, identifiant `hostiles`) que quatre huttes portent
(`modules.rs:339,357,360,380`). Il reste, mesuré :

- **La vue et sa GUI.** `serializeToView` (`EntityListModule.java:115-122` : taille puis
  identifiants de registre) alimente `EntityListModuleView` (`BuildingModules.java:60`), le
  producteur de vue de `GUARD_ENTITY_LIST`. Ni la vue ni l'écran qui coche les mobs ne sont
  portés : c'est la couche GUI, un autre ticket — le même §3 que `item_list` pose pour
  `serializeToView`.
- **Le dispatch du message.** `AssignFilterableEntity` existe (`src/network/buildings.rs:183`,
  `assign` + `entity` + `id` de module), et Java répond par
  `building.getModule(id) instanceof EntityListModule` puis `addEntity`/`removeEntity`
  (`AssignFilterableEntityMessage.java:86-95`). Le destinataire existe désormais —
  `EntityList`, retrouvé par `Family::EntityList` dans un `colony_modules::Container`
  sous la clé `guard_entity_list` — mais aucun handler ne branche le message dessus :
  `network/buildings.rs` était hors du périmètre de T-0182.
- **Le registre des entités est fourni par l'appelant.** Java jette à la lecture une entrée
  que `ForgeRegistries.ENTITY_TYPES` ne connaît pas (`:64`) ; le port n'a pas de registre
  vivant à interroger (cf. `colony_buildings/MANQUANT.md` §10.3), donc `EntityList::restore`
  prend un prédicat `known`. Le jour où un registre vivant le remplace, le prédicat devient
  son `containsKey` sans changer la sémantique (jetée, pas refusée).
- **Pas de `markDirty`** : `addEntity`/`removeEntity` salissent le bâtiment en Java
  (`:86`, `:99`) ; `EntityList` est une valeur pure sans bâtiment derrière, comme `item_list`.
- **La descente par clé de producteur est à la couche bâtiment.** `AbstractBuilding`
  (`:351-365`) passe à chaque module persistant le sous-compound rangé sous sa clé
  (`guard_entity_list`) ; `restore` ne fait que la descente par identifiant de liste
  (`hostiles`, `:55-58`), comme `item_list`. Tant que la persistance d'un bâtiment ne
  range pas ses modules par clé, un aller-retour complet hutte → NBT reste à écrire.
