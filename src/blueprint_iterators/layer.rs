//! La couche : à quel `y` on travaille, dans quel ordre, et quand c'est fini.
//!
//! Référence Java : `core/entity/ai/workers/util/LayerBlueprintIterator.java`
//! (393 lignes, dont 240 de délégation à `IStructureHandler`), la tranche qu'il
//! fabrique (`:215-246`), et les deux endroits qui le pilotent :
//! `production/EntityAIQuarrier.java` (`setStructurePlacer` `:496-502`,
//! `structureStep` `:258-273`, `goToNextStage` `:289-333`, le passage de
//! matériaux `:355-450`) et `AbstractEntityAIStructure.java:396` pour l'étape
//! non découpée.
//!
//! # Ce que fait réellement `LayerBlueprintIterator`
//!
//! Il **enveloppe** un itérateur de Structurize et lui ment sur la taille du
//! blueprint : il construit une copie d'une seule couche (`setLayerBlueprint`,
//! `:215-246`) — `sizeX × 1 × sizeZ`, la rangée `structure[layer]`, et les tags de
//! la couche recopiés avec `y = 0` (`:237-240`) — puis laisse l'itérateur délégué
//! la parcourir. Tout ce qui sort de l'itérateur est ensuite **rehaussé** à `y =
//! layer` (`getProgressPos`, `:106-115`), et tout ce qui y entre est **aplati** à
//! `y = 0` (`setProgressPos`, `:93-104`). C'est toute la mécanique : un `y` qui
//! change au passage, et une boîte de hauteur 1 pour l'ordre de visite.
//!
//! Quatre règles en découlent, et chacune a son test :
//!
//! 1. `setLayer` remet **toujours** la progression à `NULL_POS` (`:81`), même sur
//!    la couche où l'on est déjà — le cache de tranche, lui, n'est refait que si
//!    la couche change (`:75-80`).
//! 2. La taille rendue reste celle du **blueprint entier** (`:135-140`) ; c'est
//!    elle que `EntityAIQuarrier.goToNextStage` compare (`:317`) pour savoir
//!    qu'il n'y a pas de couche au-dessus.
//! 3. Une cellule hors bornes lève côté Java (`structure[layer]`, `:228`) : le
//!    port refuse.
//! 4. Une couche vide n'est pas sautée. Java la balaie cellule par cellule et
//!    chacune est sautée par `skipBuilding` ; 20 094 couches du corpus (14 %) sont
//!    dans ce cas et **aucun** fichier ne les évite.
//!
//! # Ce qui manque de la classe Java, et pourquoi
//!
//! Les 240 lignes de `StructureHandlerWrapper` (`:152-392`) recopient 25 méthodes
//! d'`IStructureHandler` vers le handler d'origine. Elles n'ont pas d'objet ici :
//! le port n'a pas de handler à envelopper — la position monde est
//! [`crate::structures::Placing`], l'écriture est [`crate::colony_world`], et la
//! seule méthode que le wrapper ne délègue pas est
//! `shouldBlocksBeConsideredEqual` qui répond **toujours faux** (`:357-361`), ce
//! qui veut dire « compare l'état complet, jamais le bloc seul » — un fait que
//! `crate::placement` porte déjà (`Here::state` contre `Cell::state`).
//!
//! # La descente du carrier (`EntityAIQuarrier`)
//!
//! Une carrière creuse de haut en bas, une couche à la fois, et l'ordre n'est pas
//! « −1 à chaque fois » : le passage de matériaux lit une couche **et celle du
//! dessus** (pour savoir de quoi tiennent les rails et les torches), donc la
//! couche demandée monte d'un cran puis redescend de deux. [`RequestLadder`] est
//! cette échelle, et [`next_layer`] la descente de la construction elle-même.

use crate::ai::Stage;
use crate::blueprint::{BlockState, Blueprint, Pos, Size};

use super::order::{DefaultOrder, Order};
use super::{Advance, Refusal, Step, walk};

/// Une couche d'un blueprint, telle que `setLayerBlueprint` la fabrique.
///
/// `LayerBlueprintIterator.java:215-246` : une boîte de **hauteur 1**, la rangée
/// `structure[layer]` de la palette, une palette partagée avec l'original
/// (`Arrays.asList(blueprint.getPalette())`, `:245` — donc les mêmes indices que
/// le blueprint, ce qui compte pour `getBlockState`), et les tags de la couche
/// recopiés avec `y = 0` pour que l'itérateur délégué les retrouve à sa hauteur 0.
///
/// L'ordre des cellules est celui du blueprint : `y` majeur, puis `z`, puis `x`
/// (`format.rs:362`), donc une couche se lit `z` puis `x` — et c'est l'ordre dans
/// lequel Java recopie les tags (`:231-243`, boucle `i` sur `sizeZ`, `j` sur
/// `sizeX`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerSlice<'a> {
    /// La couche, en coordonnées du blueprint.
    pub layer: i32,
    /// Les dimensions de la tranche : `sizeX × 1 × sizeZ`.
    pub size: Size,
    /// Les états, dans l'ordre `z` puis `x`.
    pub cells: Vec<&'a BlockState>,
    /// Les positions des tags de la couche, `y` forcé à 0 (`:237-240`).
    pub tags: Vec<Pos>,
}

impl<'a> LayerSlice<'a> {
    /// L'état d'une cellule de la tranche, ou `None` hors bornes.
    ///
    /// `x` et `z` sont ceux du blueprint, `y` doit valoir 0 : c'est la hauteur de
    /// la tranche, pas celle de la couche.
    pub fn at(&self, x: u16, y: u16, z: u16) -> Option<&'a BlockState> {
        if y != 0 || x >= self.size.x || z >= self.size.z {
            return None;
        }
        let index = usize::from(z) * usize::from(self.size.x) + usize::from(x);
        self.cells.get(index).copied()
    }

    /// La couche ne porte rien : toutes ses cellules sont de l'air.
    ///
    /// C'est un fait, pas une raison de sauter la couche — Java ne saute jamais
    /// (`AbstractEntityAIStructure.structureStep` n'a pas de branche « couche
    /// vide »). Le port l'expose pour que l'appelant puisse le dire dans son
    /// journal, comme le sien le fait déjà bloc par bloc.
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|state| state.is_air())
    }
}

/// L'itérateur de couche, sans le handler.
///
/// L'état est celui de `LayerBlueprintIterator` : une couche, un ordre, un
/// curseur. Le `y` du curseur est toujours 0 — la tranche a une hauteur de 1 —
/// et [`Layer::progress`] le rehausse à la couche, exactement comme `:106-115`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    size: Size,
    order: Order,
    cursor: DefaultOrder,
    layer: i32,
}

impl Layer {
    /// Un itérateur de couche sur un blueprint de cette taille.
    ///
    /// Java ne valide rien à la construction : `setLayer` est ce qui indexe
    /// (`:228`). Le port refuse une boîte à un axe nul ici, parce que le modulo de
    /// `setProgressPos` diviserait par zéro avant même le premier `setLayer`
    /// (`AbstractBlueprintIterator.java:131-133`) — et parce qu'aucun des 9 515
    /// fichiers du corpus n'en a (le minimum mesuré est 1 sur les trois axes).
    pub fn new(order: Order, size: Size) -> Result<Layer, Refusal> {
        if size.x == 0 || size.y == 0 || size.z == 0 {
            return Err(Refusal::EmptyStructure {
                size: [size.x, size.y, size.z],
            });
        }
        Ok(Layer {
            size,
            order,
            cursor: order.cursor(),
            layer: 0,
        })
    }

    /// `setLayer` (`:73-82`).
    ///
    /// Deux effets, et le second est celui qu'on oublie :
    ///
    /// - si la couche change, le cache de tranche est invalidé (`:75-80`) — le
    ///   port ne cache rien, donc il n'y a rien à jeter ;
    /// - **dans tous les cas** la progression repart de `NULL_POS` (`:81`). Un
    ///   appelant qui change de couche sans vouloir repartir de la première
    ///   cellule doit appeler [`Layer::set_progress`], ce que le placeur fait à
    ///   chaque pas (`StructurePlacer.java:138`).
    pub fn set_layer(&mut self, layer: i32) -> Result<(), Refusal> {
        if layer < 0 || layer >= i32::from(self.size.y) {
            return Err(Refusal::LayerOutOfRange {
                layer,
                height: self.size.y,
            });
        }
        self.layer = layer;
        self.cursor.set_progress(None, self.slice_size());
        Ok(())
    }

    /// La couche courante — `getLayer` (`:88-91`).
    pub fn layer(&self) -> i32 {
        self.layer
    }

    /// La taille du **blueprint**, pas de la tranche (`:135-140`).
    ///
    /// `EntityAIQuarrier.goToNextStage` s'en sert pour refuser de monter au-dessus
    /// du dernier étage (`:317`).
    pub fn size(&self) -> Size {
        self.size
    }

    /// L'ordre que cet itérateur suit.
    pub fn order(&self) -> Order {
        self.order
    }

    /// Où l'on en est, avec le `y` de la couche — `getProgressPos` (`:106-115`).
    pub fn progress(&self) -> Option<Pos> {
        self.cursor.progress().map(|pos| pos_at(pos, self.layer))
    }

    /// La cellule d'avant, rehaussée de la même façon (`:117-126`).
    pub fn prev(&self) -> Option<Pos> {
        self.cursor.prev().map(|pos| pos_at(pos, self.layer))
    }

    /// Poser la progression, en **ignorant le `y`** — `setProgressPos` (`:93-104`).
    ///
    /// `delegate.setProgressPos(localPosition.atY(0))` : une position venue d'une
    /// sauvegarde porte le `y` de sa couche, et c'est justement celui qu'on vient
    /// de choisir par `setLayer`. Le délégué applique ensuite son modulo
    /// (`AbstractBlueprintIterator.java:131-133`), donc une position hors bornes
    /// revient **dans** la couche au lieu d'être refusée : c'est le comportement de
    /// Java et il est testé.
    pub fn set_progress(&mut self, at: Option<Pos>) {
        let flat = at.map(|pos| Pos::new(pos.x, 0, pos.z));
        self.cursor.set_progress(flat, self.slice_size());
    }

    /// Un pas du curseur, en coordonnées du blueprint (`advance`).
    ///
    /// C'est `delegate.increment()` — toujours vers l'avant : le curseur d'une
    /// tranche a `sizeY = 1`, donc `up` n'a pas de sens et `decrement` d'une
    /// couche (`EntityAIQuarrier.java:397-400`) est un `increment` de fait, comme
    /// `BlueprintIteratorDefault.iterate(boolean)` le fait déjà (`:32-37`).
    pub fn advance(&mut self) -> Advance {
        match self.cursor.step(self.slice_size(), true) {
            Some(pos) => Advance::Cell(pos_at(pos, self.layer)),
            None => Advance::AtEnd,
        }
    }

    /// La cellule suivante à traiter — `increment(TriPredicate)`.
    ///
    /// Le saut et le budget sont ceux de [`walk`] ; ce qui change d'une couche à
    /// l'autre est uniquement le curseur.
    pub fn next(&mut self, skip: &mut dyn FnMut(Pos) -> bool) -> Step {
        walk(&mut || self.advance(), skip)
    }

    /// La tranche de la couche courante — `setLayerBlueprint` (`:215-246`).
    ///
    /// Refusée hors bornes, là où Java lèverait (`structure[layer]`, `:228`).
    pub fn slice<'a>(&self, blueprint: &'a Blueprint) -> Result<LayerSlice<'a>, Refusal> {
        if self.layer < 0 || self.layer >= i32::from(self.size.y) {
            return Err(Refusal::LayerOutOfRange {
                layer: self.layer,
                height: self.size.y,
            });
        }
        // The slice is one block high: the cells are the row at `layer`, and the
        // tags are the same row with their `y` written as 0 (`:226`, `:239`).
        let y = u16::try_from(self.layer).unwrap_or(0);
        let mut cells = Vec::with_capacity(usize::from(self.size.x) * usize::from(self.size.z));
        let mut tags = Vec::new();
        for z in 0..self.size.z {
            for x in 0..self.size.x {
                let state = blueprint.state_at(x, y, z).ok_or(Refusal::NotInStructure {
                    at: Pos::new(i32::from(x), i32::from(y), i32::from(z)),
                    size: [self.size.x, self.size.y, self.size.z],
                })?;
                cells.push(state);
                // `:235-241`: a tag is copied when the cell **has** a block
                // entity — `tags[layer][i][j] != null` — not when that entity
                // carries anything in particular.
                if blueprint.block_entity_at(x, y, z).is_some() {
                    tags.push(Pos::new(i32::from(x), 0, i32::from(z)));
                }
            }
        }
        Ok(LayerSlice {
            layer: self.layer,
            size: Size {
                x: self.size.x,
                y: 1,
                z: self.size.z,
            },
            cells,
            tags,
        })
    }

    /// La taille que le délégué voit : `sizeX × 1 × sizeZ` (`:222-224`).
    fn slice_size(&self) -> (u16, u16, u16) {
        (self.size.x, 1, self.size.z)
    }
}

/// Une position de tranche remise à la hauteur de sa couche (`atY(layer)`).
fn pos_at(pos: Pos, layer: i32) -> Pos {
    Pos::new(pos.x, layer, pos.z)
}

/// Où mène la fin d'une étape — `EntityAIQuarrier.goToNextStage` (`:289-333`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois issues de goToNextStage
pub enum LayerTurn {
    /// La dernière étape de la liste s'est terminée sur la couche 0 : la carrière
    /// est finie (`:294-299`).
    Finished,
    /// Passer à cette couche. Peut être la couche courante : l'étape suivante ne
    /// change pas d'étage (`:326-332`, la branche `default`).
    To(i32),
    /// La couche au-dessus de la dernière n'existe pas : l'étape de décoration est
    /// sautée et la carrière reste où elle est (`:317-324`).
    SkipDecoration,
}

/// La couche suivante d'une carrière.
///
/// Java (`:289-333`) :
///
/// ```text
/// current = iterator.getLayer()
/// if (!super.goToNextStage(result)) {          // there is no stage after this one
///     if (current == 0) return false           // done
///     setLayer(current - 1); stage = BUILD_SOLID
/// } else if (stage == CLEAR && worldPos.y <= minBuildHeight) {
///     return false                             // hit bedrock: done
/// } else {
///     new = stage == DECORATE ? current + 1 : stage == CLEAR ? current - 1 : current
///     if (new >= sizeY) { skip the stage; setLayer(current) } else setLayer(new)
/// }
/// ```
///
/// `stage` est celle du placeur **après** que `super.goToNextStage` l'a avancée
/// (`AbstractEntityAIStructure.java:590-593` appelle `nextStage()` avant de
/// rendre son booléen) — l'ordre des deux appels est ce qui rend la fonction
/// lisible, et l'inverser changerait la couche.
///
/// La décoration se fait **au-dessus** de la couche pleine (les rails et les
/// torches tiennent sur les blocs qu'on vient de poser, `:313-315`) et le
/// dégagement **en dessous** (`:315-316`).
///
/// Les deux issues que Java n'écrit pas sont des refus ici : une couche hors
/// bornes (`LayerOutOfRange`), et `CLEAR` sur la couche 0 quand le monde ne dit
/// pas qu'on est au fond — Java appellerait `setLayer(-1)` et indexerait
/// `structure[-1]` (`:316` puis `:228`), parce que seule la garde du bedrock
/// (`:305-309`) l'en empêche.
pub fn next_layer(
    current: i32,
    height: u16,
    had_next_stage: bool,
    at_bedrock: bool,
    stage: Stage,
) -> Result<LayerTurn, Refusal> {
    if current < 0 || current >= i32::from(height) {
        return Err(Refusal::LayerOutOfRange {
            layer: current,
            height,
        });
    }
    if !had_next_stage {
        if current == 0 {
            return Ok(LayerTurn::Finished);
        }
        return Ok(LayerTurn::To(current - 1));
    }
    if stage == Stage::Clear && at_bedrock {
        return Ok(LayerTurn::Finished);
    }
    let next = match stage {
        Stage::Decorate => current + 1,
        Stage::Clear => current - 1,
        _ => current,
    };
    if next >= i32::from(height) {
        return Ok(LayerTurn::SkipDecoration);
    }
    if next < 0 {
        return Err(Refusal::LayerOutOfRange {
            layer: next,
            height,
        });
    }
    Ok(LayerTurn::To(next))
}

/// Le stade du passage de matériaux — `EntityAIQuarrier.requestMaterials` (`:355-450`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustif : les deux passes que la carrière demande
pub enum RequestStage {
    /// Les blocs pleins de la couche (`:390-421`).
    #[default]
    Solid,
    /// La décoration de la couche **au-dessus** (`:424-446`).
    Decorate,
}

/// L'échelle des couches d'un passage de matériaux.
///
/// Java part de la couche du haut (`:375-380`, `requestLayer = sizeY - 1`) et
/// alterne : une passe pleine sur la couche `L`, puis la décoration de `L + 1`,
/// puis la couche pleine `L - 1`. La couche du haut n'a pas de décoration
/// au-dessus d'elle, donc elle est sautée (`:407-412`) ; après une décoration on
/// redescend de **deux** (`:440-443`) parce que la passe pleine de `L` a déjà été
/// faite.
///
/// La fin n'est pas décidée ici : Java teste `requestLayer < 0` **au début** de
/// l'appel suivant (`:382-387`), avant de toucher à l'itérateur. [`RequestLadder::done`]
/// est ce test, et le laisser à l'appelant garde la même séquence d'appels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestLadder {
    layer: i32,
    height: i32,
    stage: RequestStage,
}

impl RequestLadder {
    /// L'échelle d'une carrière de cette hauteur, prête à demander la couche du
    /// haut (`:375-380`).
    ///
    /// Une hauteur nulle n'a pas de couche : Java partirait de `-1` et
    /// répondrait « fini » au premier appel. Le port garde la même réponse, par
    /// [`RequestLadder::done`].
    pub fn new(height: u16) -> RequestLadder {
        RequestLadder {
            layer: i32::from(height) - 1,
            height: i32::from(height),
            stage: RequestStage::Solid,
        }
    }

    /// La couche à demander.
    pub fn layer(&self) -> i32 {
        self.layer
    }

    /// La passe en cours.
    pub fn stage(&self) -> RequestStage {
        self.stage
    }

    /// `requestLayer < 0` : le passage de matériaux a tout vu (`:383-387`).
    pub fn done(&self) -> bool {
        self.layer < 0
    }

    /// Une passe vient de rendre `FINISHED` ; voici la suivante.
    ///
    /// `FINISHED` seulement : une passe interrompue par `LIMIT_REACHED` garde sa
    /// couche (`:417-420`, `:443-446`), et c'est l'appelant qui la repose.
    pub fn pass_finished(&mut self) {
        match self.stage {
            RequestStage::Solid => {
                if self.layer + 1 >= self.height {
                    // The top layer has no decoration above it (`:407-412`).
                    self.layer -= 1;
                } else {
                    self.layer += 1;
                    self.stage = RequestStage::Decorate;
                }
            }
            RequestStage::Decorate => {
                // Back to SOLID, two layers below the decorated one (`:440-443`).
                self.stage = RequestStage::Solid;
                self.layer -= 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blueprint::{BlockState, Pos};
    use crate::blueprint_iterators::fixtures::{blueprint, compound};

    fn size(x: u16, y: u16, z: u16) -> Size {
        Size { x, y, z }
    }

    fn layer_of(x: u16, y: u16, z: u16) -> Layer {
        Layer::new(Order::Default, size(x, y, z)).expect("a non-empty box")
    }

    /// A stone box with one tagged cell, so the slice reports exactly one tag.
    fn tagged(size: (u16, u16, u16), at: (i32, i32, i32)) -> Blueprint {
        blueprint(
            size,
            "minecraft:stone",
            Some((
                Pos::new(at.0, at.1, at.2),
                "structurize:tag_substitution",
                compound(&["blueprintDataProvider"]),
            )),
        )
    }

    #[test]
    fn a_zero_axis_is_refused_before_any_modulo() {
        // Java would divide by zero in `setProgressPos` (`:131-133`); no corpus
        // file has a zero axis (measured minimum is 1 on all three).
        assert_eq!(
            Layer::new(Order::Default, size(0, 4, 4)),
            Err(Refusal::EmptyStructure { size: [0, 4, 4] })
        );
        assert!(Layer::new(Order::Default, size(4, 0, 4)).is_err());
        assert!(Layer::new(Order::Default, size(4, 4, 0)).is_err());
    }

    #[test]
    fn a_layer_below_zero_or_above_the_box_is_refused() {
        let mut layer = layer_of(4, 3, 4);
        assert_eq!(
            layer.set_layer(-1),
            Err(Refusal::LayerOutOfRange {
                layer: -1,
                height: 3
            })
        );
        assert_eq!(
            layer.set_layer(3),
            Err(Refusal::LayerOutOfRange {
                layer: 3,
                height: 3
            })
        );
        assert!(layer.set_layer(2).is_ok(), "the last layer is height - 1");
        assert_eq!(layer.layer(), 2);
    }

    #[test]
    fn setting_the_same_layer_still_restarts_it() {
        // `:81` is outside the `if`: the progress is reset even when the layer does
        // not change. The placer restores it from the saved position every step
        // (`StructurePlacer.java:138`), so this is safe — and it is load-bearing.
        let mut layer = layer_of(2, 2, 2);
        layer.set_layer(0).expect("layer 0");
        assert_eq!(layer.advance(), Advance::Cell(Pos::new(0, 0, 0)));
        assert_eq!(layer.advance(), Advance::Cell(Pos::new(1, 0, 0)));
        assert_eq!(layer.progress(), Some(Pos::new(1, 0, 0)));
        layer.set_layer(0).expect("same layer");
        assert_eq!(layer.progress(), None, "the layer restarted");
        assert_eq!(layer.advance(), Advance::Cell(Pos::new(0, 0, 0)));
    }

    #[test]
    fn the_size_is_the_blueprints_not_the_slices() {
        // `:135-140`: `getSize()` reads the original blueprint, which is what the
        // quarrier compares against to decide there is no layer above (`:317`).
        let layer = layer_of(5, 9, 7);
        assert_eq!(layer.size(), size(5, 9, 7));
        assert_eq!(layer.size().y, 9);
    }

    #[test]
    fn the_progress_is_raised_to_the_layer_and_lowered_back_on_input() {
        let mut layer = layer_of(3, 4, 3);
        layer.set_layer(2).expect("layer 2");
        assert_eq!(layer.advance(), Advance::Cell(Pos::new(0, 2, 0)));
        assert_eq!(layer.progress(), Some(Pos::new(0, 2, 0)));
        // Feeding that position back drops the y (`:102`).
        layer.set_progress(Some(Pos::new(0, 2, 0)));
        assert_eq!(layer.progress(), Some(Pos::new(0, 2, 0)));
        assert_eq!(layer.advance(), Advance::Cell(Pos::new(1, 2, 0)));
    }

    #[test]
    fn a_position_from_another_layer_is_flattened_into_this_one() {
        // The slice is one block high, so the delegate rewrites y as 0 and then
        // `getProgressPos` puts the current layer back: a saved y is discarded,
        // never trusted. Java does the same (`atY(0)` at `:102`).
        let mut layer = layer_of(4, 4, 4);
        layer.set_layer(3).expect("layer 3");
        layer.set_progress(Some(Pos::new(2, 0, 1)));
        assert_eq!(layer.progress(), Some(Pos::new(2, 3, 1)));
    }

    #[test]
    fn an_out_of_range_position_wraps_instead_of_being_refused() {
        // `setProgressPos` applies a modulo of each axis against the slice's size
        // (`AbstractBlueprintIterator.java:131-133`): x = 9 on a 4-wide slice is
        // x = 1, not a refusal. This is how a saved position is replayed.
        let mut layer = layer_of(4, 2, 4);
        layer.set_layer(1).expect("layer 1");
        layer.set_progress(Some(Pos::new(9, 1, 5)));
        assert_eq!(layer.progress(), Some(Pos::new(1, 1, 1)));
    }

    #[test]
    fn a_layer_walks_its_rows_in_a_snake_and_then_finishes() {
        let mut layer = layer_of(2, 1, 2);
        layer.set_layer(0).expect("layer 0");
        let mut never = |_: Pos| false;
        let mut seen = Vec::new();
        loop {
            match layer.next(&mut never) {
                Step::Cell(at) => seen.push(at),
                Step::Finished => break,
                Step::ConfigLimit => panic!("a 4-cell layer cannot hit the budget"),
            }
        }
        assert_eq!(
            seen,
            vec![
                Pos::new(0, 0, 0),
                Pos::new(1, 0, 0),
                Pos::new(1, 0, 1),
                Pos::new(0, 0, 1),
            ]
        );
        // AT_END resets the delegate (`:58-62`), and the wrapper reports NULL_POS.
        assert_eq!(layer.progress(), None);
    }

    #[test]
    fn the_walk_never_leaves_the_layer() {
        // Every cell of every layer of a 3x4x2 box is on the layer being walked.
        let mut layer = layer_of(3, 4, 2);
        let mut never = |_: Pos| false;
        for expected in 0..4 {
            layer.set_layer(expected).expect("in range");
            loop {
                match layer.next(&mut never) {
                    Step::Cell(at) => assert_eq!(at.y, expected),
                    Step::Finished => break,
                    Step::ConfigLimit => panic!("6 cells cannot hit the budget"),
                }
            }
        }
    }

    #[test]
    fn a_skipped_cell_is_not_returned() {
        let mut layer = layer_of(3, 1, 1);
        layer.set_layer(0).expect("layer 0");
        let mut skip = |pos: Pos| pos.x == 0;
        assert_eq!(layer.next(&mut skip), Step::Cell(Pos::new(1, 0, 0)));
    }

    #[test]
    fn an_empty_layer_is_still_walked_cell_by_cell() {
        // 20 094 of the corpus' 143 417 layers hold nothing but air (14.0 %, 4 491
        // files). Java does not skip them: `structureStep` has no such branch, and
        // every cell is skipped by `skipBuilding` instead. The port must not
        // invent the shortcut — a builder that skipped would report a different
        // progress and a different number of steps.
        let empty = blueprint((3, 1, 3), "minecraft:air", None);
        let mut layer = layer_of(3, 1, 3);
        layer.set_layer(0).expect("layer 0");
        let slice = layer.slice(&empty).expect("in range");
        assert!(slice.is_empty(), "the slice is air");
        let mut air = |pos: Pos| {
            slice
                .at(pos.x as u16, 0, pos.z as u16)
                .is_none_or(|state| state.is_air())
        };
        // Nine cells, all skipped: the walk answers Finished, not a shortcut.
        assert_eq!(layer.next(&mut air), Step::Finished);
    }

    #[test]
    fn a_slice_is_one_block_high_and_keeps_the_blueprint_palette_order() {
        let plan = blueprint((4, 3, 2), "minecraft:stone", None);
        let mut layer = layer_of(4, 3, 2);
        layer.set_layer(1).expect("layer 1");
        let slice = layer.slice(&plan).expect("in range");
        assert_eq!(slice.layer, 1);
        assert_eq!(slice.size, size(4, 1, 2));
        assert_eq!(slice.cells.len(), 8, "4 x 1 x 2");
        // The slice reads z then x, the blueprint's own row order.
        assert_eq!(
            slice.at(0, 0, 0).map(ToString::to_string),
            Some(String::from("minecraft:stone"))
        );
        assert!(slice.at(0, 1, 0).is_none(), "the slice has no y = 1");
        assert!(slice.at(4, 0, 0).is_none(), "x is bounded by the blueprint");
    }

    #[test]
    fn the_slices_tags_are_the_layers_tags_with_y_zero() {
        // `:237-240`: the anchor payload's positions are copied with `y = 0` so the
        // delegate finds them at its own height. None of them keeps the layer's y.
        let plan = tagged((4, 3, 2), (1, 1, 1));
        let mut layer = layer_of(4, 3, 2);
        layer.set_layer(1).expect("layer 1");
        let slice = layer.slice(&plan).expect("in range");
        assert_eq!(slice.tags, vec![Pos::new(1, 0, 1)]);
        // And a layer with nothing tagged reports no tag at all.
        layer.set_layer(0).expect("layer 0");
        let other = layer.slice(&plan).expect("in range");
        assert!(other.tags.is_empty());
    }

    #[test]
    fn a_slice_out_of_the_box_is_refused_not_panicked() {
        // Java indexes `structure[layer]` and throws (`:228`).
        let plan = blueprint((2, 2, 2), "minecraft:stone", None);
        let mut layer = layer_of(2, 2, 2);
        // `set_layer` refuses first, so reach the slice through a layer the
        // blueprint does not have: the iterator's own size is the guard.
        assert!(layer.set_layer(2).is_err());
        // A blueprint smaller than the iterator is what a caller mistake looks
        // like; the slice refuses with the cell it could not read.
        let smaller = blueprint((2, 1, 2), "minecraft:stone", None);
        layer.set_layer(1).expect("iterator says 2 layers");
        assert_eq!(
            layer.slice(&smaller),
            Err(Refusal::NotInStructure {
                at: Pos::new(0, 1, 0),
                size: [2, 2, 2]
            })
        );
        assert!(layer.slice(&plan).is_ok());
    }

    #[test]
    fn the_last_stage_on_the_first_layer_finishes_the_quarry() {
        assert_eq!(
            next_layer(0, 4, false, false, Stage::BuildSolid),
            Ok(LayerTurn::Finished)
        );
    }

    #[test]
    fn a_finished_stage_list_descends_one_layer_and_starts_over_above() {
        // `:294-303`: there is no stage left, so the quarry goes one layer down
        // and starts the solid stage again.
        assert_eq!(
            next_layer(3, 4, false, false, Stage::Spawn),
            Ok(LayerTurn::To(2))
        );
    }

    #[test]
    fn decorating_moves_up_one_layer_and_clearing_down_one() {
        // `:313-316`.
        assert_eq!(
            next_layer(2, 5, true, false, Stage::Decorate),
            Ok(LayerTurn::To(3))
        );
        assert_eq!(
            next_layer(2, 5, true, false, Stage::Clear),
            Ok(LayerTurn::To(1))
        );
        // Every other stage keeps the layer.
        for stage in [Stage::BuildSolid, Stage::WeakSolid, Stage::Spawn] {
            assert_eq!(next_layer(2, 5, true, false, stage), Ok(LayerTurn::To(2)));
        }
    }

    #[test]
    fn the_top_layer_skips_its_decoration() {
        // `:317-324`: there is no layer above the last one, so the decoration pass
        // is dropped and the same layer is walked again.
        assert_eq!(
            next_layer(4, 5, true, false, Stage::Decorate),
            Ok(LayerTurn::SkipDecoration)
        );
    }

    #[test]
    fn clearing_at_the_bottom_of_the_world_ends_the_quarry() {
        // `:305-309`: the bedrock guard. Without it, `CLEAR` on layer 0 would ask
        // for layer -1.
        assert_eq!(
            next_layer(0, 5, true, true, Stage::Clear),
            Ok(LayerTurn::Finished)
        );
        // And a CLEAR on layer 0 away from bedrock is the crash Java's guard
        // prevents: `setLayer(-1)` then `structure[-1]`.
        assert_eq!(
            next_layer(0, 5, true, false, Stage::Clear),
            Err(Refusal::LayerOutOfRange {
                layer: -1,
                height: 5
            })
        );
    }

    #[test]
    fn a_layer_outside_the_box_is_refused_by_the_turn() {
        assert!(next_layer(5, 5, false, false, Stage::Spawn).is_err());
        assert!(next_layer(-2, 5, false, false, Stage::Spawn).is_err());
    }

    #[test]
    fn the_request_ladder_starts_at_the_top_layer() {
        let ladder = RequestLadder::new(4);
        assert_eq!(ladder.layer(), 3);
        assert_eq!(ladder.stage(), RequestStage::Solid);
        assert!(!ladder.done());
    }

    #[test]
    fn the_top_layer_has_no_decoration_above_it() {
        // `:407-412`: `requestLayer + 1 >= sizeY` → one layer down, still SOLID.
        let mut ladder = RequestLadder::new(3);
        assert_eq!(ladder.layer(), 2);
        ladder.pass_finished();
        assert_eq!(ladder.layer(), 1);
        assert_eq!(ladder.stage(), RequestStage::Solid);
    }

    #[test]
    fn a_lower_layer_is_followed_by_the_decoration_of_the_one_above() {
        // `:413-416` then `:440-443`: SOLID L, DECO L+1, SOLID L-1.
        let mut ladder = RequestLadder::new(4);
        ladder.pass_finished(); // top layer, no decoration
        assert_eq!((ladder.layer(), ladder.stage()), (2, RequestStage::Solid));
        ladder.pass_finished();
        assert_eq!(
            (ladder.layer(), ladder.stage()),
            (3, RequestStage::Decorate)
        );
        ladder.pass_finished();
        assert_eq!((ladder.layer(), ladder.stage()), (1, RequestStage::Solid));
    }

    #[test]
    fn the_ladder_climbs_down_to_the_bottom_and_then_says_done() {
        let mut ladder = RequestLadder::new(2);
        // 1 SOLID -> 0 SOLID -> 1 DECO -> -1
        ladder.pass_finished();
        assert_eq!(ladder.layer(), 0);
        assert!(!ladder.done());
        ladder.pass_finished();
        assert_eq!(
            (ladder.layer(), ladder.stage()),
            (1, RequestStage::Decorate)
        );
        ladder.pass_finished();
        assert_eq!(ladder.layer(), -1);
        assert!(
            ladder.done(),
            "Java checks < 0 at the next call (`:382-387`)"
        );
    }

    #[test]
    fn a_quarry_one_layer_high_asks_for_that_layer_only() {
        let mut ladder = RequestLadder::new(1);
        assert_eq!(ladder.layer(), 0);
        ladder.pass_finished();
        assert_eq!(ladder.layer(), -1);
        assert!(ladder.done());
    }

    #[test]
    fn an_empty_quarry_is_done_before_it_starts() {
        let ladder = RequestLadder::new(0);
        assert!(ladder.done());
    }

    #[test]
    fn every_layer_of_a_quarry_is_requested_once() {
        // Height 4: SOLID 3, SOLID 2, DECO 3, SOLID 1, DECO 2, SOLID 0, DECO 1, done.
        let mut ladder = RequestLadder::new(4);
        let mut asked = Vec::new();
        while !ladder.done() {
            asked.push((ladder.layer(), ladder.stage()));
            ladder.pass_finished();
        }
        assert_eq!(
            asked,
            vec![
                (3, RequestStage::Solid),
                (2, RequestStage::Solid),
                (3, RequestStage::Decorate),
                (1, RequestStage::Solid),
                (2, RequestStage::Decorate),
                (0, RequestStage::Solid),
                (1, RequestStage::Decorate),
            ]
        );
    }

    #[test]
    fn the_layer_type_is_the_blueprints_palette_type() {
        // A guard against two `BlockState` types (blueprint vs placement) drifting
        // apart: the slice answers the blueprint's own type.
        fn same(block_state: &BlockState) -> &BlockState {
            block_state
        }
        let plan = blueprint((1, 1, 1), "minecraft:stone", None);
        let mut layer = layer_of(1, 1, 1);
        layer.set_layer(0).expect("layer 0");
        let slice = layer.slice(&plan).expect("in range");
        let state = slice.at(0, 0, 0).expect("the only cell");
        assert_eq!(same(state).name, "minecraft:stone");
    }
}
