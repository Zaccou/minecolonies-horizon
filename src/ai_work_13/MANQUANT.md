# T-0088 — ce que le SDK ne permet pas, et ce que le port fait à la place

Chaque ligne ci-dessous est un appel du Java que le port ne peut pas exécuter : il
devient une **observation** de [`facts::ConcreteFacts`] (ce que le monde a répondu) ou
une **écriture** de [`facts::ConcreteAct`] (ce que l'appelant doit faire), jamais une
API inventée.

| Java | Ligne | Dans le port |
| --- | --- | --- |
| `building.getBlockToPlace()` | `:66` | `ConcreteFacts::block_to_place` |
| `building.getBlockToMine()` (début) | `:106` | `ConcreteFacts::block_to_mine` |
| `building.getBlockToMine()` (après minage) | `:127` | `ConcreteFacts::block_to_mine_after` |
| `building.getMaxConcretePlaced()` | `:185` | `ConcreteFacts::max_concrete_placed` |
| `currentRecipeStorage.getCleanedInput().get(0)` | `:147` | `ConcreteFacts::recipe_input` |
| `currentRecipeStorage.getPrimaryOutput()` | `:123`, `:173` | `ConcreteFacts::recipe_output`, `ConcreteFacts::primary_output` |
| `findFirstSlotInItemHandlerWith(…, compare(input))` | `:150` | `ConcreteFacts::recipe_powder_slot` |
| `findFirstSlotInItemHandlerWith(inv, CONCRETE)` | `:156` | `ConcreteFacts::first_powder_slot` |
| `InventoryUtils.getCountFromBuilding(building, CONCRETE)` | `:75` | `ConcreteFacts::powder_in_building` |
| `walkToWorkPos(pos)` | `:84`, `:113` | `ConcreteFacts::at_work_pos` ; l'ordre de marche va dans `Scene::memory.walk_to` |
| `getStackInSlot(slot).getItem().getBlock()` | `:89-90` | `ConcreteFacts::slot_block` |
| `attemptReduceStackInItemHandler(…, 1)` | `:91` | `ConcreteFacts::powder_reduced` |
| `world.getBlockState(posToMine)` | `:118` | `ConcreteFacts::mined_block` |
| `mineBlock(posToMine)` | `:119` | `ConcreteFacts::mine_succeeded` |
| `world.setBlock(posToPlace, …, UPDATE_FLAG)` | `:93` | `ConcreteAct::PlacedPowder { pos, slot, block }` |
| `resetActionsDone()` | `:109` | `ConcreteAct::ResetActionsDone` |
| `StatsUtil.trackStatByName(…, ITEMS_CRAFTED_DETAIL, …)` | `:121` | `ConcreteAct::CountedCrafted { block }` |
| `currentRequest.addDelivery(…)` | `:125` | `ConcreteAct::Delivered { block }` |
| `job.setCraftCounter(job.getCraftCounter() + 1)` | `:126` | `ConcreteAct::CraftCounterIncremented { to }` |
| `finalizeCraftingTask()` | `:129` | `ConcreteAct::Finalized` + retour `InventoryFull` (l'`afterDump` de `AbstractEntityAIBasic.java:1213-1222` est celui du parent) |
| `needsCurrently = new Tuple<>(CONCRETE, STACKSIZE)` | `:77` | `ConcreteAct::NeedsPowder { count }` + `Scene::memory.need` |
| `BlockItem` / `ConcretePowderBlock` | `:34-37`, `:90`, `:174` | `HeldItem` + [`facts::is_concrete`] |
| `world.setBlock(...updateShape(Direction.DOWN, …))` | `:93` | l'acte ne porte que le bloc ; la forme est le travail de l'appelant (même limite que `crate::ai_build::crafter` sur l'établi) |

**Ce qui n'est pas dans ce fichier.** La table du parent (`IDLE`, `START_WORKING`,
`QUERY_ITEMS`, `GET_RECIPE`, `CRAFT`, `INVENTORY_FULL`,
`GATHERING_REQUIRED_MATERIALS`) et ses écritures sont déjà portées par
`crate::ai_build::crafter` : ce module enveloppe ses états et lui rend la main
(`Scene::parent_answer`), il ne les redit pas.
