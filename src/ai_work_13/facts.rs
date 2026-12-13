//! Ce que le bétonnier a le droit de lire, et rien d'autre.
//!
//! Java référence : `core/entity/ai/workers/crafting/EntityAIConcreteMixer.java`.
//! `placePowder` lit `building.getBlockToPlace()` (`:66`), la poudre de la recette
//! (`:72`, `:143-158`), le compte de poudre de la hutte (`:75`), la position de
//! travail (`:84`), la pile de l'emplacement (`:89-90`) et l'acceptation du retrait
//! d'une unité (`:91`). `harvestConcrete` lit `building.getBlockToMine()` deux fois
//! (`:106`, `:127`), la position de travail (`:113`), l'état du bloc (`:118`), le
//! résultat du minage (`:119`) et les trois valeurs de la requête (`:123-127`).
//! `executeCraftingAction` lit la recette courante et sa sortie (`:169-174`), et
//! `getActionsDoneUntilDumping` le maximum de béton posé (`:185`).
//!
//! **Pourquoi des observations et pas des appels.** Rien ici ne peut lire un bloc,
//! écrire un bloc, miner, déplacer une pile ou incrémenter le compteur d'un métier :
//! le SDK du port n'expose aucune de ces écritures. L'appelant les fait une fois et
//! inscrit la réponse ; la décision devient une fonction pure de cette structure, et
//! les scénarios de [`super::tests`] tournent sans monde.
//!
//! **Ce qui est réutilisé au lieu d'être redit.** La moitié « atelier » du métier —
//! `job.getCurrentTask()`, `currentRecipeStorage`, `job.getCraftCounter()`,
//! `job.getMaxCraftingCount()`, la recette en cours — est exactement
//! [`crate::ai_build::crafter::CraftFacts`], déjà portée et testée. [`ConcreteFacts::craft`]
//! l'embarque ; ce fichier n'en recopie aucun champ.

use crate::ai::Pos;
use crate::ai::facts::WorldFacts;
use crate::ai::worker::Memory;
use crate::ai_build::crafter::{CraftFacts, CraftState};

/// Un bloc, nommé par l'identifiant que le monde lui donne.
///
/// Le port n'a pas de type de bloc (`BlockState`, `Block`, `ItemStack` sont des
/// classes du jeu) : une observation de bloc est donc une chaîne, et deux blocs sont
/// le même quand les chaînes sont égales — c'est la comparaison de
/// `EntityAIConcreteMixer.java:123` (`blockToMine.getBlock().asItem().equals(...)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct BlockKind(pub &'static str);

impl BlockKind {
    /// Le bloc que nomme `name`.
    pub const fn new(name: &'static str) -> BlockKind {
        BlockKind(name)
    }
}

impl core::fmt::Display for BlockKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.0)
    }
}

/// Une pile telle que Java la teste : vide ou pas, objet de bloc ou pas, et de quel
/// bloc.
///
/// C'est le prédicat `CONCRETE` de `EntityAIConcreteMixer.java:34-37` réduit à ses
/// trois questions : `!stack.isEmpty()`, `stack.getItem() instanceof BlockItem`, et
/// `((BlockItem) stack.getItem()).getBlock() instanceof ConcretePowderBlock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HeldItem {
    /// `stack.isEmpty()`.
    pub empty: bool,
    /// `stack.getItem() instanceof BlockItem`.
    pub block_item: bool,
    /// `((BlockItem) stack.getItem()).getBlock() instanceof ConcretePowderBlock`.
    pub concrete_powder_block: bool,
}

impl HeldItem {
    /// La pile vide (`ItemStack.EMPTY`).
    pub const fn empty() -> HeldItem {
        HeldItem {
            empty: true,
            block_item: false,
            concrete_powder_block: false,
        }
    }

    /// Une poudre de béton : un objet de bloc dont le bloc est un `ConcretePowderBlock`.
    pub const fn powder() -> HeldItem {
        HeldItem {
            empty: false,
            block_item: true,
            concrete_powder_block: true,
        }
    }

    /// Un objet de bloc qui n'est pas une poudre (la pierre, la terre cuite…).
    pub const fn block() -> HeldItem {
        HeldItem {
            empty: false,
            block_item: true,
            concrete_powder_block: false,
        }
    }

    /// Un objet qui n'est pas un bloc (un outil, un seau…).
    pub const fn item() -> HeldItem {
        HeldItem {
            empty: false,
            block_item: false,
            concrete_powder_block: false,
        }
    }
}

impl Default for HeldItem {
    /// La pile vide, comme un emplacement d'inventaire jamais rempli.
    fn default() -> HeldItem {
        HeldItem::empty()
    }
}

/// `CONCRETE` (`EntityAIConcreteMixer.java:34-37`) : vide, non-bloc ou bloc non-poudre
/// sont trois refus, et il faut les trois pour être une poudre de béton.
pub fn is_concrete(item: &HeldItem) -> bool {
    !item.empty && item.block_item && item.concrete_powder_block
}

/// Ce qui manque à [`super::concrete_mixer`] pour décider, plus le monde tel qu'il
/// est.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConcreteFacts {
    /// La moitié de l'atelier : tâche, recette, compteur, sortie. Réutilisée telle
    /// quelle de `crate::ai_build::crafter` (`AbstractEntityAICrafting.java:261-317`,
    /// `:511-646`), jamais recopiée.
    pub craft: CraftFacts,
    /// `building.getBlockToPlace()` (`:66`) : le bloc de poudre à poser au bout du
    /// courant. `None` est le `null` de `:67`.
    pub block_to_place: Option<Pos>,
    /// `building.getBlockToMine()` lu au début de `harvestConcrete` (`:106`).
    pub block_to_mine: Option<Pos>,
    /// `building.getBlockToMine()` **relu** après le minage (`:127`). C'est la seconde
    /// lecture qui décide de la fin de tâche : le bloc qui vient d'être cassé peut
    /// avoir été le dernier, et la hutte répond alors `null`.
    pub block_to_mine_after: Option<Pos>,
    /// `currentRecipeStorage.getCleanedInput().get(0).getItemStack()` (`:147`).
    /// `None` pour une recette sans entrée — Java lèverait, le port nomme l'absence.
    pub recipe_input: Option<HeldItem>,
    /// `currentRecipeStorage.getPrimaryOutput()` (`:173`), la pile que
    /// `executeCraftingAction` teste.
    pub recipe_output: HeldItem,
    /// `InventoryUtils.findFirstSlotInItemHandlerWith(inv, s ->
    /// compareItemStacksIgnoreStackSize(s, inputStack))` (`:150`) : l'emplacement de
    /// la poudre **de la recette**, quand il y en a un.
    pub recipe_powder_slot: Option<u32>,
    /// `InventoryUtils.findFirstSlotInItemHandlerWith(inv, CONCRETE)` (`:156`) :
    /// n'importe quelle poudre de béton.
    pub first_powder_slot: Option<u32>,
    /// `InventoryUtils.getCountFromBuilding(building, CONCRETE)` (`:75`).
    pub powder_in_building: u32,
    /// `walkToWorkPos(pos)` (`:84`, `:113`) : le citoyen est arrivé à la position.
    pub at_work_pos: bool,
    /// `((BlockItem) stack.getItem()).getBlock()` (`:90`) : le bloc de la pile de
    /// l'emplacement retenu, celui que `world.setBlock` posera.
    pub slot_block: BlockKind,
    /// `InventoryUtils.attemptReduceStackInItemHandler(inv, stack, 1)` (`:91`) : le
    /// retrait d'une unité a été accepté. C'est **lui** qui autorise l'écriture du
    /// bloc (`:91-94`), pas la simple présence de la pile.
    pub powder_reduced: bool,
    /// `world.getBlockState(posToMine)` (`:118`), le bloc que le minage a visé.
    pub mined_block: Option<BlockKind>,
    /// `mineBlock(posToMine)` (`:119`) : le bloc a été cassé. Une observation du
    /// résultat, pas un appel du port.
    pub mine_succeeded: bool,
    /// `currentRecipeStorage.getPrimaryOutput().getItem()` (`:123`), comparé au bloc
    /// miné pour décider de la livraison.
    pub primary_output: Option<BlockKind>,
    /// `building.getMaxConcretePlaced()` (`:185`) : le nombre de poses après lequel
    /// l'atelier vide ses poches.
    pub max_concrete_placed: u32,
}

impl Default for ConcreteFacts {
    /// Un bétonnier embauché, dans sa hutte, sans recette, sans poudre, sans bloc à
    /// poser ni à miner, et arrivé à sa position de travail.
    fn default() -> ConcreteFacts {
        ConcreteFacts {
            craft: CraftFacts::default(),
            block_to_place: None,
            block_to_mine: None,
            block_to_mine_after: None,
            recipe_input: None,
            recipe_output: HeldItem::empty(),
            recipe_powder_slot: None,
            first_powder_slot: None,
            powder_in_building: 0,
            at_work_pos: true,
            slot_block: BlockKind::default(),
            powder_reduced: false,
            mined_block: None,
            mine_succeeded: false,
            primary_output: None,
            max_concrete_placed: 0,
        }
    }
}

impl ConcreteFacts {
    /// Les faits du bétonnier pour `world` — ce que [`WorldFacts`] porte déjà, et
    /// le défaut partout ailleurs.
    ///
    /// Extraits, chacun avec sa source Java :
    ///
    /// - `craft.building_exists` ← `building.exists`
    ///   (`citizenData.getWorkBuilding() != null`) ;
    /// - `craft.at_building` ← `worker.at` à [`crate::ai::worker::BUILDING_REACH_DIST`]
    ///   de `building.position`, inclusif (`walkToBuilding`) ;
    /// - `craft.navigation_done` ← `worker.navigation_done`
    ///   (`getNavigation().isDone()`) ;
    /// - `craft.actions_done` ← `inventory.actions_done` (`job.getActionsDone()`) ;
    /// - `craft.craft_speed_level` ← le niveau de la compétence primaire du
    ///   bétonnier (`Stamina`, `src/jobs/employment.rs:353`), borné à `0..=99` :
    ///   `getCraftSpeedSkill()` vaut la compétence primaire par défaut
    ///   (`CraftingWorkerBuildingModule.java:43`), lue dans
    ///   `AbstractEntityAICrafting.java:736`.
    ///
    /// Tout le reste reste au défaut, faute de source dans `WorldFacts` — rien
    /// n'est inventé : `block_to_place` / `block_to_mine` / `block_to_mine_after` /
    /// `max_concrete_placed` dérivent de la liste `waterPos` de la hutte
    /// (`BuildingConcreteMixer.java:51`, remplie aux positions d'eau coulante
    /// d'épaisseur ≤ 5, `:66-77`) relue contre l'état des blocs (`:154`, `:170`,
    /// `:193`), que ni `Blocks` (aucune énumération) ni la production ne portent ;
    /// `powder_in_building`, les emplacements de poudre et `slot_block` exigent le
    /// contenu des piles, que `InventoryFacts` ne porte pas (son `dump` ne donne
    /// qu'index, compte et voulu) ; recette, requête, sortie et résultat du minage
    /// n'ont aucun producteur. Détail dans `.bureau/questions.md`.
    pub fn from_world(world: &WorldFacts) -> ConcreteFacts {
        let craft_speed_level = crate::jobs::kinds::skills_of(crate::jobs::Job::ConcreteMixer)
            .map(|(primary, _)| {
                world.worker.skill_levels[crate::entity::data::Skills::index(primary)]
                    .clamp(0, crate::jobs::MAX_CITIZEN_LEVEL)
            })
            .unwrap_or(0);
        ConcreteFacts {
            craft: CraftFacts {
                building_exists: world.building.exists,
                at_building: world.worker.at.is_within_reach(
                    world.building.position,
                    crate::ai::worker::BUILDING_REACH_DIST,
                ),
                navigation_done: world.worker.navigation_done,
                actions_done: world.inventory.actions_done,
                craft_speed_level,
                ..CraftFacts::default()
            },
            ..ConcreteFacts::default()
        }
    }
}

/// Une écriture que le SDK ne permet pas, nommée pour que l'appelant l'applique.
///
/// Chaque variante porte la ligne Java dont elle est la traduction littérale ; rien
/// ici n'est une décision, c'est le compte rendu de ce que la décision a demandé au
/// monde.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: one variant per world write `EntityAIConcreteMixer` performs
pub enum ConcreteAct {
    /// `world.setBlock(posToPlace, block, UPDATE_FLAG)` (`:93`) : poser le bloc de la
    /// poudre de l'emplacement `slot`.
    PlacedPowder {
        /// La position écrite (`:93`).
        pos: Pos,
        /// L'emplacement d'inventaire décrémenté (`:89-91`).
        slot: u32,
        /// Le bloc posé (`:90`).
        block: BlockKind,
    },
    /// `this.resetActionsDone()` (`:109`) : la hutte n'a plus de bloc à miner.
    ResetActionsDone,
    /// `mineBlock(posToMine)` a cassé le bloc (`:119`).
    MinedBlock {
        /// La position minée.
        pos: Pos,
    },
    /// `StatsUtil.trackStatByName(building, ITEMS_CRAFTED_DETAIL, …)` (`:121`).
    CountedCrafted {
        /// Le bloc dont la statistique porte le nom.
        block: BlockKind,
    },
    /// `currentRequest.addDelivery(new ItemStack(blockToMine.getBlock(), 1))` (`:125`).
    Delivered {
        /// Le bloc livré.
        block: BlockKind,
    },
    /// `job.setCraftCounter(job.getCraftCounter() + 1)` (`:126`), valeur d'arrivée.
    CraftCounterIncremented {
        /// Le compteur après l'incrément.
        to: u32,
    },
    /// `finalizeCraftingTask()` (`:129`) : la tâche est finie, les poches se vident
    /// (`AbstractEntityAICrafting.java:636-646`).
    Finalized,
    /// `needsCurrently = new Tuple<>(CONCRETE, STACKSIZE)` (`:77`) : demander de la
    /// poudre à l'atelier.
    NeedsPowder {
        /// `STACKSIZE` (`Constants.java:23`, lu à `:77`).
        count: u32,
    },
}

/// La scène d'un tick : les faits, la mémoire du citoyen, le refus, les écritures
/// demandées et la réponse de la table du parent.
///
/// Même forme qu'`crate::ai_work_04::Scene<F>` : un `Machine` lit et écrit cette seule
/// valeur, donc un test remplit la scène, fait tourner la machine et relit les deux.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    /// Ce que l'appelant a observé.
    pub facts: ConcreteFacts,
    /// Ce que l'IA retient : `walkTo` (`AbstractEntityAIBasic.java:161`) et
    /// `needsCurrently` (`:156`), pris dans la mémoire de base.
    pub memory: Memory,
    /// Pourquoi le tick n'a pas pu avancer, quand il y a une raison.
    pub refusal: Option<super::concrete_mixer::Refusal>,
    /// Les écritures que la décision demande à l'appelant.
    pub acts: Vec<ConcreteAct>,
    /// La réponse de la table du parent (`crate::ai_build::crafter`) quand la machine
    /// est dans un état traversé. C'est le pont de `super::concrete_mixer::TRAVERSED` :
    /// le parent décide, l'appelant dépose sa réponse, cette machine reprend.
    pub parent_answer: Option<CraftState>,
}

impl Scene {
    /// Une scène sur `facts`, mémoire vide, aucun refus, aucune écriture, aucune
    /// réponse du parent.
    pub fn new(facts: ConcreteFacts) -> Scene {
        Scene {
            facts,
            memory: Memory::default(),
            refusal: None,
            acts: Vec::new(),
            parent_answer: None,
        }
    }

    /// Noter pourquoi le tick n'a pas avancé. Le dernier gagne : Java n'a qu'une
    /// branche en vol.
    pub fn refuse(&mut self, refusal: super::concrete_mixer::Refusal) {
        self.refusal = Some(refusal);
    }

    /// La raison notée, s'il y en a une.
    pub fn why_not(&self) -> Option<super::concrete_mixer::Refusal> {
        self.refusal
    }

    /// Déposer la réponse de la table du parent — le `super.decide()` de la machine
    /// de base, vu d'ici.
    pub fn parent_said(&mut self, state: CraftState) {
        self.parent_answer = Some(state);
    }
}
