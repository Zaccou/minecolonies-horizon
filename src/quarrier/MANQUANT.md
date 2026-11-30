# Ce qui manque à la carrière, et pourquoi

Le module porte la table et la descente ; ce fichier nomme ce qui reste dehors, avec
la ligne qui le décide. Rien ici n'est un second parcours.

## 1. La table de structure du parent

`structureStep` (`AbstractEntityAIStructure.java:334-535`) fait la pose et le
dégagement cellule par cellule, `walkToConstructionSite` déplace le citoyen
(`EntityAIQuarrier.java:657-685`), `checkForExtraBuildingActions`, `pickUpMaterial`
et `loadStructure` (`EntityAIQuarrier.java:211-247`) chargent et tournent le
blueprint. Tout cela est `src/ai_build` (T-0075/T-0062) et `src/ai_gather/miner.rs`
(`src/_audit/METIERS.md:98`). La machine de la carrière enveloppe ces états
([`QuarrierState::Base`](super::QuarrierState::Base)) et attend
`QuarrierFacts::step_finished` ; elle ne les rejoue pas.

Conséquence de contrat : `EntityAIQuarrier.structureStep` remet l'itérateur au `y` de
la progression **avant** d'appeler le parent (`:258-273`). Notre tick vient après
l'étape du parent, donc l'appelant doit lire `Scene::memory.layer` et poser
l'itérateur dessus avant de faire tourner `ai_build` ; le `y` de
`progress_pos` que le module relit sert de contrôle, pas de réparation.

## 2. Le test du bedrock est inatteignable avec les trois étapes de la carrière

`:303-309` ne s'exécute que si `super.goToNextStage(result)` a rendu vrai **et** que
l'étape est `CLEAR`. Or le handler de la carrière n'a que `{BUILD_SOLID, DECORATE,
CLEAR}` (`:230`) : après `CLEAR`, `nextStage()` rend faux
(`BuildingStructureHandler.java:144-147`) et la première branche (`currentLayer == 0`)
décide. `next_layer` garde le paramètre `at_bedrock` et le module le lui passe
(`QuarrierFacts::at_bedrock`), mais avec cette liste d'étapes la branche ne peut pas
se déclencher. C'est un fait de la source, pas un manque du port.

## 3. Les écritures de la hutte, non modélisées comme `Act`

`building.setTotalStages(3)` (`:301`), `structurePlacer.getB().setStage(BUILD_SOLID)`
(`:302`), `building.nextStage()` (parent `:471`), `building.setStatusPosition(null)`
(`:490`) et `worker.setRenderMetadata` (`:547`) restent à l'appelant. Elles se
déduisent de l'état rendu (`QuarrierState::BuildSolid`, `Clear`, `Complete`) et ne
décident rien ; les modéliser aurait ajouté des `Act` sans règle derrière.

## 4. Le rendu client

`updateRenderMetaData` (`:521-549`), `RENDER_META_TORCH`/`RENDER_META_STONE`
(`:63-64`) et `RENDER_META_PICKAXE`/`RENDER_META_SHOVEL` (`:53-54`) ne sont pas
portés : ils choisissent ce que le modèle du citoyen tient dans la main.

## 5. `getTotalAmount` sans la moitié du parent

`EntityAIQuarrier.getTotalAmount` (`:601-612`) prend le maximum entre
`super.getTotalAmount(stack)` et une demi-pile. Le calcul du parent (hutte plus
inventaire) n'est pas porté ici : `total_amount(super_amount, max_stack_size)` le
reçoit en argument.

## 6. La navigation du carrier

`walkToRandomPosAround(worker, currentBlock, 5, 1.0)` et `walkToSafePos(workFrom)`
(`:661`, `:673`) sont l'API de déplacement (`src/pathfinding_api`). Le module porte la
distance (`within_work_range`, `:668`, `:678`) et le champ `work_from`
(`QuarrierMemory::work_from`, `:658`) ; c'est l'appelant qui marche et qui met le
champ à jour.

## 7. `START_BUILDING` n'est atteint que par la reprise

Deux chemins mènent à la construction, et un seul passe par `START_BUILDING`.

- **Chargement initial.** Quand le work order est demandé, le parent appelle
  `afterStructureLoading()` (`AbstractEntityAIStructureWithWorkOrder.java:163-165`).
  Sa version rend `START_BUILDING` (`AbstractEntityAIStructure.java:306-309`, cible
  `:178`), mais la carrière surcharge la méthode et rend `BUILDING_STEP`
  (`EntityAIQuarrier.java:614-619`). Le port suit la surcharge : `load_requirements`
  va de `LOAD_STRUCTURE` à `QuarrierState::BuildSolid`.
- **Reprise.** `startWorkingAtOwnBuilding` rend la réponse du parent
  (`AbstractEntityAIStructure.java:207-213`) et ne mappe que `IDLE` vers
  `LOAD_STRUCTURE` (`EntityAIQuarrier.java:120-126`). Or le parent rend
  `START_BUILDING` dès qu'un blueprint et un work order sont chargés
  (`isThereAStructureToBuild`, `:1055-1062`) — ce qui est le cas après un vidage
  d'inventaire (`:348`, `afterDump`). `startBuilding` rend alors `BUILDING_STEP`
  (`:292-299`) et la carrière reprend la couche et l'étape sauvegardées
  (`EntityAIQuarrier.java:258-273`), sans remettre la couche au sommet.

Le port porte donc la réponse du parent comme fait
([`QuarrierFacts::has_structure_to_build`](super::QuarrierFacts)) et la transition
`Base(WorkerState::StartBuilding)` → `start_building` → l'étape de couche sauvegardée.

