//! Le chargement seul : ce qu'un ouvrier fait d'une structure qu'il ne construit
//! pas — il la lit.
//!
//! Référence Java : `core/entity/ai/workers/util/WorkerLoadOnlyStructureHandler.java`
//! (54 lignes), `api/util/LoadOnlyStructureHandler.java` (73 lignes qu'il hérite)
//! et `com.ldtteam.structurize.placement.structure.CreativeStructureHandler`
//! (127 lignes en dessous).
//!
//! # Pourquoi ce handler existe
//!
//! Un constructeur demande ses matériaux **avant** de poser quoi que ce soit : il
//! doit parcourir le blueprint et calculer ce qu'il coûte. Il ne peut pas le faire
//! avec le handler qui pose, puisque celui-ci lit le monde et écrit des blocs. D'où
//! une seconde instance, en lecture seule : `LoadOnlyStructureHandler`, dont
//! `requestMaterials` fait une copie jetable à chaque passage
//! (`AbstractEntityAIStructureWithWorkOrder.java:236-240`,
//! `EntityAIQuarrier.java:361-362`).
//!
//! # Les quatre réponses qui font la lecture seule
//!
//! | question Java | réponse | où |
//! | --- | --- | --- |
//! | `isCreative()` | **faux** — ce n'est pas un placement créatif | `LoadOnlyStructureHandler.java:59-62` |
//! | `triggerSuccess(pos, items, placement)` | **rien du tout** | `:53-56` |
//! | `isStackFree(stack)` | vrai pour un vide, des feuilles, et le bloc de décoration | `:65-71` |
//! | `getSolidBlockForPos(pos)` | le **réglage** de la hutte, pas le monde | `WorkerLoadOnlyStructureHandler.java:44-53` |
//!
//! Le reste vient du handler créatif, et le port le reprend tel quel :
//! `allowReplace()` est **vrai** (`CreativeStructureHandler.java:88-91`),
//! `hasRequiredItems(...)` est **vrai** (`:105-108`), `getInventory()` est `null`
//! (`:59-63`), `fancyPlacement` est **vrai** — passé au constructeur
//! (`LoadOnlyStructureHandler.java:47`) — donc `Mode::Fancy`, et le mode
//! « complet » des handlers de pose est faux (`InfestedBlocksPlacementHandler.java:41`).
//!
//! # Ce que ce handler ne lit pas, et c'est le plus intéressant
//!
//! `getSolidSubstitution(BlockPos ignored)` **ignore sa position**
//! (`AbstractEntityAIStructure.java:1149-1155`) : il rend le réglage `FILL_BLOCK`
//! de la hutte, `.defaultBlockState()`. Un constructeur demande donc « quel bloc
//! plein pour cette cellule ? » et reçoit **le même** bloc pour les 950 cellules de
//! la maison. Le carrier va plus loin et lit `getMainFillBlock()`
//! (`EntityAIQuarrier.java:596-599`, `:688-691`), qui est la même clé.
//!
//! **Et ce réglage n'est déclaré que par la hutte de mineur**
//! (`BuildingModules.java:439` : `BlockSetting((BlockItem) Items.DIRT)`, la
//! terre). `getSetting` rend `null` pour une clé non déclarée
//! (`SettingsModule.java:35-38`) et `AbstractBuilding.getSetting` délègue
//! (`AbstractBuilding.java:1184-1187`) : un constructeur qui appellerait
//! `getSolidSubstitution` obtiendrait un `NullPointerException` sur `.getValue()`,
//! pas la terre. Le port reçoit donc le bloc de remplissage comme un **fait
//! d'appelant** et refuse nommément quand il manque ([`Refusal::NoFillBlock`]),
//! au lieu de deviner.
//!
//! # Ce que le port ajoute
//!
//! - [`LoadOnly::world_pos`] : `IStructureHandler.getProgressPosInWorld`
//!   (`:182-185`), `centre - primaryOffset + local`, avec la pose de
//!   [`crate::structures::Placing`] au lieu d'un blueprint déjà tourné. Java
//!   tourne le blueprint avant de le lire (`Blueprint.setRotationMirror`), le port
//!   tourne la cellule — les deux donnent la même boîte, et le test le vérifie
//!   contre `Placing::boxed`.
//! - [`LoadOnly::read`] : les deux réponses ci-dessus réunies — *où* et *quoi* —
//!   ce qui est tout ce que le passage de matériaux consomme à une cellule.

use crate::ai::Pos as WorldPos;
use crate::blueprint::{BlockState, Pos};
use crate::placement::Mode;
use crate::structures::Placing;

use super::Refusal;

/// La hutte de décoration, dont l'item est « libre » pour un constructeur.
///
/// `LoadOnlyStructureHandler.java:70` : `new ItemStack(ModBlocks.blockDecorationPlaceholder, 1)`,
/// dont le bloc est `BlockDecorationController`, enregistré sous
/// `"decorationcontroller"` (`core/blocks/BlockDecorationController.java:61`, `:98-101`).
pub const DECORATION_PLACEHOLDER: &str = "minecolonies:decorationcontroller";

/// Ce qu'un constructeur peut poser sans le demander — `isStackFree` (`:65-71`).
///
/// Java reçoit un `ItemStack` et lui pose **deux** questions qu'un port ne peut pas
/// poser sans le registre d'items : `isEmpty()`, et `is(ItemTags.LEAVES)` — un tag
/// d'**items**, alors que l'API n'expose que les tags de blocs
/// (`host/tags.rs:21`, pas d'équivalent `item_in_tag`). L'appelant classe donc la
/// pile, et le port répond la règle des trois cas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois cas que isStackFree distingue, et le reste
pub enum Stack {
    /// `ItemStack.EMPTY` — un emplacement vide (`:67`).
    Empty,
    /// Une pile dans `ItemTags.LEAVES` (`:69`) : les feuilles ne se demandent pas,
    /// elles se cassent.
    Leaves,
    /// L'item du bloc de décoration ([`DECORATION_PLACEHOLDER`], `:70`).
    DecorationPlaceholder,
    /// Tout le reste : c'est un matériau, et il faut le demander.
    Material,
}

/// Ce qu'une cellule donne à lire : où elle tombe, et quel bloc plein la remplace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading<'a> {
    /// La cellule dans le monde.
    pub at: WorldPos,
    /// Le bloc « solide » que la hutte demande pour cette cellule — le même pour
    /// toutes les cellules (`AbstractEntityAIStructure.java:1149-1155`).
    pub solid: &'a BlockState,
    /// Le mode de pose : toujours [`Mode::Fancy`] (`LoadOnlyStructureHandler.java:47`).
    pub mode: Mode,
}

impl Reading<'_> {
    /// Une lecture n'écrit rien — c'est le handler entier
    /// (`LoadOnlyStructureHandler.java:53-56`).
    pub fn writes(&self) -> bool {
        false
    }
}

/// Le handler de chargement seul, en données.
///
/// Il porte ce que la classe Java tient de son constructeur : la pose
/// (`worldPos`, `settings`), la taille du blueprint, et le bloc de remplissage que
/// l'IA répond. Il ne porte ni monde ni inventaire : les deux sont `null` côté
/// créatif (`CreativeStructureHandler.java:59-63`) et absents ici.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadOnly {
    placing: Placing,
    size: [u32; 3],
    per_call: u32,
    fill: Option<BlockState>,
}

impl LoadOnly {
    /// Un handler de lecture sur une pose, une taille et un budget.
    ///
    /// `per_call` est `getMaxBlocksCheckedPerCall()` **et** `getStepsPerCall()` :
    /// le handler créatif leur rend la même valeur, la configuration du serveur de
    /// Structurize (`CreativeStructureHandler.java:70-73`, `:112-115`). Le
    /// constructeur, lui, répond `1` pas et `10000` cellules
    /// (`BuildingStructureHandler.java:294-303`) — c'est pourquoi c'est un
    /// paramètre et non une constante.
    pub fn new(placing: Placing, size: [u32; 3], per_call: u32) -> LoadOnly {
        LoadOnly {
            placing,
            size,
            per_call,
            fill: None,
        }
    }

    /// Le bloc de remplissage de la hutte — la réponse de `getSolidSubstitution`.
    pub fn with_fill(mut self, fill: BlockState) -> LoadOnly {
        self.fill = Some(fill);
        self
    }

    /// La pose lue.
    pub fn placing(&self) -> &Placing {
        &self.placing
    }

    /// Les dimensions du blueprint lu.
    pub fn size(&self) -> [u32; 3] {
        self.size
    }

    /// `getStepsPerCall()` et `getMaxBlocksCheckedPerCall()` : la même valeur,
    /// comme dans le handler créatif (`CreativeStructureHandler.java:70-73`,
    /// `:112-115`).
    pub fn per_call(&self) -> u32 {
        self.per_call
    }

    /// `isCreative()` (`:59-62`) : **faux**.
    ///
    /// C'est la seule méthode que `LoadOnlyStructureHandler` change en « non »,
    /// et elle décide de tout ce qui lit le monde : `StructurePlacer` ne casse
    /// rien quand `isCreative()` est faux (`StructurePlacer.java:171-175`).
    pub fn is_creative(&self) -> bool {
        false
    }

    /// `fancyPlacement()` — **vrai**, passé au constructeur parent
    /// (`LoadOnlyStructureHandler.java:47`).
    pub fn fancy_placement(&self) -> bool {
        true
    }

    /// Le mode de pose que `fancyPlacement() == true` donne à `crate::placement`.
    pub fn mode(&self) -> Mode {
        Mode::Fancy
    }

    /// `allowReplace()` — **vrai**, hérité du créatif (`CreativeStructureHandler.java:88-91`).
    ///
    /// Le constructeur, lui, répond `stage != CLEAR` (`BuildingStructureHandler.java:317`) :
    /// c'est une des choses que ce handler-ci ne fait pas.
    pub fn allow_replace(&self) -> bool {
        true
    }

    /// `hasRequiredItems(...)` — **vrai**, hérité du créatif (`:105-108`) : une
    /// lecture ne manque jamais de matériaux.
    pub fn has_required_items(&self) -> bool {
        true
    }

    /// `getInventory()` — `null` (`:59-63`) : la lecture n'a pas d'inventaire.
    pub fn inventory(&self) -> Option<()> {
        None
    }

    /// `isStackFree(stack)` (`:65-71`) : trois cas libres, le reste est un matériau.
    pub fn is_stack_free(&self, stack: Stack) -> bool {
        matches!(
            stack,
            Stack::Empty | Stack::Leaves | Stack::DecorationPlaceholder
        )
    }

    /// `triggerSuccess(pos, items, placement)` — **rien** (`:53-56`).
    ///
    /// Le handler parent écrirait le chemin et le pack du blueprint dans l'entité
    /// de bloc du monde (`AbstractStructureHandler.java:94-107`) ; celui-ci
    /// n'écrit rien, et c'est pour cela qu'il peut parcourir une structure sur
    /// laquelle un autre ouvrier travaille.
    pub fn trigger_success(&self) {}

    /// Où tombe une cellule du blueprint — `IStructureHandler.getProgressPosInWorld`
    /// (`:182-185`), `centre - primaryOffset + local`.
    ///
    /// La rotation est appliquée à la cellule ([`crate::structures::Orientation`]),
    /// pas au blueprint : Java la plie dans le blueprint avant de le lire
    /// (`Blueprint.setRotationMirror`), le port la garde dans la pose. La preuve
    /// que les deux tombent au même endroit est que toute cellule rendue est dans
    /// la boîte de `Placing::boxed` — c'est un test.
    pub fn world_pos(&self, local: Pos) -> Result<WorldPos, Refusal> {
        self.check(local)?;
        let anchor = self.placing.orientation.transform(self.placing.anchor);
        let cell = self
            .placing
            .orientation
            .transform([local.x, local.y, local.z]);
        Ok(WorldPos::new(
            self.placing.at.x - anchor[0] + cell[0],
            self.placing.at.y - anchor[1] + cell[1],
            self.placing.at.z - anchor[2] + cell[2],
        ))
    }

    /// Le bloc plein que la hutte demande pour cette cellule.
    ///
    /// `WorkerLoadOnlyStructureHandler.java:43-47` appelle
    /// `structureAI.getSolidSubstitution(blockPos)`, et cette méthode **ignore son
    /// argument** (`AbstractEntityAIStructure.java:1152-1155`) : le port vérifie
    /// les bornes — un appelant qui demande une cellule qui n'existe pas s'est
    /// trompé — puis rend le même bloc pour toutes.
    pub fn solid_at(&self, local: Pos) -> Result<&BlockState, Refusal> {
        self.check(local)?;
        self.fill.as_ref().ok_or(Refusal::NoFillBlock)
    }

    /// La seconde surcharge, qui **jette aussi** la vue virtuelle.
    ///
    /// `WorkerLoadOnlyStructureHandler.java:49-53` : le paramètre
    /// `Function<BlockPos, BlockState> virtualBlocks` est accepté et jamais
    /// appelé. Le handler créatif, lui, le passe à
    /// `BlockUtils.getSubstitutionBlockAtWorld` (`CreativeStructureHandler.java:119-127`) :
    /// une structure en lecture seule ne voit donc pas les blocs qu'un autre
    /// ouvrier est en train de poser. Le port garde ce trou et le nomme.
    pub fn solid_at_ignoring(
        &self,
        local: Pos,
        _virtual_blocks: &dyn Fn(WorldPos) -> Option<BlockState>,
    ) -> Result<&BlockState, Refusal> {
        self.solid_at(local)
    }

    /// Ce qu'un ouvrier lit à cette cellule : où elle tombe, et quel bloc il
    /// demanderait à la place.
    pub fn read(&self, local: Pos) -> Result<Reading<'_>, Refusal> {
        Ok(Reading {
            at: self.world_pos(local)?,
            solid: self.solid_at(local)?,
            mode: self.mode(),
        })
    }

    /// La cellule est-elle dans le blueprint ?
    ///
    /// Java ne vérifie pas : `getBluePrintPositionInfo` rend un `BlockInfo` `null`
    /// et le premier `getState()` lève (`Blueprint.java:894-899`). Le port refuse.
    fn check(&self, local: Pos) -> Result<(), Refusal> {
        let size = [
            u16::try_from(self.size[0]).unwrap_or(u16::MAX),
            u16::try_from(self.size[1]).unwrap_or(u16::MAX),
            u16::try_from(self.size[2]).unwrap_or(u16::MAX),
        ];
        super::inside(local, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Pos as WorldPos;
    use crate::blueprint_iterators::fixtures::state;
    use crate::structures::{Mirror, Turn};

    fn placing() -> Placing {
        // `SurvivalHandler.java:100-101`: the hut block's own position, which the
        // handler calls `worldPos`/`getCenterPos`.
        Placing::new(
            "minecolonies:original/craftsmanship/builder1",
            WorldPos::new(100, 70, -20),
        )
    }

    fn load_only(size: [u32; 3]) -> LoadOnly {
        LoadOnly::new(placing(), size, 128).with_fill(state("minecraft:dirt"))
    }

    fn at(x: i32, y: i32, z: i32) -> Pos {
        Pos::new(x, y, z)
    }

    #[test]
    fn a_load_only_handler_is_not_creative() {
        // `LoadOnlyStructureHandler.java:59-62` is the class' whole reason to exist
        // next to `CreativeStructureHandler`, which answers true
        // (`CreativeStructureHandler.java:83-86`).
        assert!(!load_only([4, 4, 4]).is_creative());
    }

    #[test]
    fn the_pose_is_fancy_because_the_parent_constructor_says_so() {
        // `LoadOnlyStructureHandler.java:47`: `super(..., true)`.
        let handler = load_only([4, 4, 4]);
        assert!(handler.fancy_placement());
        assert_eq!(handler.mode(), Mode::Fancy);
        assert!(
            !handler.mode().complete(),
            "fancy means the handlers may substitute"
        );
    }

    #[test]
    fn everything_the_creative_parent_answers_is_answered_the_same_way() {
        // `CreativeStructureHandler.java:88-91` (`allowReplace`), `:105-108`
        // (`hasRequiredItems`), `:59-63` (`getInventory`).
        let handler = load_only([4, 4, 4]);
        assert!(handler.allow_replace());
        assert!(handler.has_required_items());
        assert_eq!(handler.inventory(), None);
    }

    #[test]
    fn the_steps_and_the_checked_cells_are_one_number() {
        // `CreativeStructureHandler.java:70-73` and `:112-115` return the same
        // server setting; the port carries it once.
        assert_eq!(load_only([4, 4, 4]).per_call(), 128);
    }

    #[test]
    fn an_empty_stack_leaves_and_the_placeholder_are_free() {
        // `:65-71`, in the order Java tests them.
        let handler = load_only([4, 4, 4]);
        assert!(handler.is_stack_free(Stack::Empty));
        assert!(handler.is_stack_free(Stack::Leaves));
        assert!(handler.is_stack_free(Stack::DecorationPlaceholder));
        assert!(!handler.is_stack_free(Stack::Material));
        assert_eq!(DECORATION_PLACEHOLDER, "minecolonies:decorationcontroller");
    }

    #[test]
    fn a_reading_writes_nothing() {
        // `:53-56`: `triggerSuccess` is empty. A structure can therefore be walked
        // while another worker builds it.
        let handler = load_only([2, 2, 2]);
        handler.trigger_success();
        let reading = handler.read(at(0, 0, 0)).expect("inside");
        assert!(!reading.writes());
    }

    #[test]
    fn the_solid_block_is_the_huts_setting_not_the_world() {
        // `AbstractEntityAIStructure.java:1152-1155`: the position is `ignored`, so
        // every cell of a house gets the same block.
        let handler = load_only([5, 5, 5]);
        let first = handler.solid_at(at(0, 0, 0)).expect("inside");
        let last = handler.solid_at(at(4, 4, 4)).expect("inside");
        assert_eq!(first.name, "minecraft:dirt");
        assert_eq!(first, last, "one setting, one block, for the whole house");
    }

    #[test]
    fn the_virtual_block_view_is_deliberately_not_consulted() {
        // `WorkerLoadOnlyStructureHandler.java:49-53` accepts the function and never
        // calls it; the creative parent would pass it to the substitution
        // (`CreativeStructureHandler.java:119-127`).
        let handler = load_only([2, 2, 2]);
        let virtual_blocks = |_: WorldPos| Some(state("minecraft:stone"));
        let read = handler
            .solid_at_ignoring(at(1, 1, 1), &virtual_blocks)
            .expect("inside");
        assert_eq!(read.name, "minecraft:dirt", "not the virtual stone");
    }

    #[test]
    fn a_hut_without_a_fill_setting_is_refused_not_guessed() {
        // `getSetting` answers null for a key the hut does not declare
        // (`SettingsModule.java:35-38`), and only the miner declares FILL_BLOCK
        // (`BuildingModules.java:439`): Java throws on `.getValue()`, the port names
        // the gap.
        let handler = LoadOnly::new(placing(), [2, 2, 2], 128);
        assert_eq!(handler.solid_at(at(0, 0, 0)), Err(Refusal::NoFillBlock));
        assert_eq!(handler.read(at(0, 0, 0)), Err(Refusal::NoFillBlock));
    }

    #[test]
    fn a_cell_outside_the_blueprint_is_refused() {
        let handler = load_only([2, 3, 2]);
        assert!(handler.world_pos(at(0, 0, 0)).is_ok());
        assert_eq!(
            handler.world_pos(at(2, 0, 0)),
            Err(Refusal::NotInStructure {
                at: at(2, 0, 0),
                size: [2, 3, 2]
            })
        );
        assert!(handler.solid_at(at(0, -1, 0)).is_err());
    }

    #[test]
    fn the_world_position_is_the_centre_minus_the_anchor_plus_the_cell() {
        // `IStructureHandler.java:182-185`, with the anchor at the template's corner:
        // `centre - (0,0,0) + local`.
        let handler = LoadOnly::new(placing(), [4, 4, 4], 128);
        assert_eq!(
            handler.world_pos(at(0, 0, 0)),
            Ok(WorldPos::new(100, 70, -20)),
            "cell (0,0,0) lands on the hut block"
        );
        assert_eq!(
            handler.world_pos(at(1, 2, 3)),
            Ok(WorldPos::new(101, 72, -17))
        );
    }

    #[test]
    fn an_anchor_that_is_not_the_corner_moves_the_whole_structure() {
        // The anchor is a cell of the template (`primary_offset`), so the origin is
        // `centre - anchor` and the hut block sits where the blueprint says.
        let handler = LoadOnly::new(placing().with_anchor([2, 1, 3]), [8, 6, 10], 128);
        assert_eq!(
            handler.world_pos(at(2, 1, 3)),
            Ok(WorldPos::new(100, 70, -20)),
            "the anchor cell lands on the hut block"
        );
    }

    #[test]
    fn a_turned_paste_lands_inside_the_pose_box() {
        // Java bakes the turn into the blueprint and `getProgressPosInWorld` stays
        // linear (`AbstractStructureHandler`); the port turns the cell. The two
        // agree exactly when every cell lands in the box `Placing::boxed` covers —
        // which is what the terrain survey checks against.
        let size = [5u32, 3, 7];
        for turn in [Turn::None, Turn::Cw90, Turn::Cw180, Turn::Ccw90] {
            for mirror in [Mirror::None, Mirror::FrontBack] {
                let pose = placing()
                    .with_anchor([2, 0, 3])
                    .with_turn(turn)
                    .with_mirror(mirror);
                let handler = LoadOnly::new(pose.clone(), size, 128);
                let boxed = pose.boxed(size);
                for y in 0..size[1] as i32 {
                    for z in 0..size[2] as i32 {
                        for x in 0..size[0] as i32 {
                            let world = handler.world_pos(at(x, y, z)).expect("inside");
                            assert!(
                                boxed.low()[0] <= world.x
                                    && world.x <= boxed.high()[0]
                                    && boxed.low()[1] <= world.y
                                    && world.y <= boxed.high()[1]
                                    && boxed.low()[2] <= world.z
                                    && world.z <= boxed.high()[2],
                                "{turn:?}/{mirror:?}: {world} outside {:?}..{:?}",
                                boxed.low(),
                                boxed.high()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_turn_swaps_the_two_horizontal_axes_of_a_cell() {
        // `structures::Orientation::transform`, the same one `Placing::boxed` uses:
        // a quarter turn sends (x, y, z) to (-z, y, x).
        let handler = LoadOnly::new(placing().with_turn(Turn::Cw90), [4, 4, 4], 128);
        assert_eq!(
            handler.world_pos(at(1, 2, 3)),
            Ok(WorldPos::new(100 - 3, 70 + 2, -20 + 1))
        );
    }

    #[test]
    fn the_size_is_the_one_handed_in_not_the_poses() {
        let handler = load_only([3, 2, 9]);
        assert_eq!(handler.size(), [3, 2, 9]);
    }
}
