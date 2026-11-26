//! Les trois parcours d'un blueprint : **la couche**, **les cadres**, et **le
//! chargement seul**.
//!
//! Référence Java : `core/entity/ai/workers/util/` — `LayerBlueprintIterator`
//! (393 lignes), `BlueprintFrameIterator` (129), `WorkerLoadOnlyStructureHandler`
//! (54). Trois classes, deux questions : *dans quel ordre un constructeur visite
//! les cellules*, et *que fait un ouvrier d'une structure qu'il ne construit pas*.
//!
//! # Ce que chaque fichier répond
//!
//! | Fichier | Question |
//! | --- | --- |
//! | [`layer`] | à quel `y` on travaille, dans quel ordre on balaie cette couche, et quand elle est finie |
//! | [`order`] | l'ordre de visite d'une couche (ou d'un volume) : `default`, le serpentin de Structurize |
//! | [`frame`] | l'échafaudage : la liste **ordonnée** tirée des tags `hframe`/`vframe` |
//! | [`load_only`] | lire une structure sans jamais y écrire : ce que l'ouvrier voit |
//!
//! # Les trois parcours, et leurs bornes
//!
//! **La couche** (`LayerBlueprintIterator.java:28-115`). L'itérateur ne balaie pas
//! un volume : il balaie **une** tranche et laisse une stratégie nommée faire le
//! parcours. `setLayer` (`:73-82`) est le seul endroit où le `y` change, et il
//! remet **toujours** la progression à `NULL_POS` — même quand la couche ne
//! change pas. C'est sans dommage parce que le placeur réécrit la position au
//! début de chaque pas (`StructurePlacer.java:138`), et c'est un contrat qu'un
//! port doit dire : `set_layer` seul remet la couche à son début.
//!
//! **Les cadres** (`BlueprintFrameIterator.java:29-75`). La liste se construit en
//! deux temps : d'abord, pour chaque `vframe`, la colonne **du bas du blueprint
//! jusqu'au tag** (`:35-38` — pas en dessous, pas au-dessus) ; ensuite, pour
//! chaque **paire** de `hframe`, la ligne droite entre les deux si elles
//! partagent `y` et `x`, ou `y` et `z` (`:42-72`). Puis un tri **stable** par `y`
//! (`:74`). Rien n'exige que deux `hframe` soient voisins : deux tags à dix
//! blocs sur la même ligne produisent les dix blocs.
//!
//! **Le chargement seul** (`WorkerLoadOnlyStructureHandler.java:19-54`). Le
//! handler hérite du « créatif » de Structurize (`LoadOnlyStructureHandler.java:
//! 36-46` : `fancyPlacement = true`), puis annule tout ce qui écrit :
//! `triggerSuccess` ne fait rien (`:53-56`), `isCreative()` est **faux**
//! (`:59-62`), et le bloc « solide » n'est pas lu dans le monde mais dans le
//! **réglage** de la hutte (`:44-53` → `AbstractEntityAIStructure.java:1152-1155`).
//!
//! # Ce qui arrête une boucle
//!
//! Une seule chose, et elle est dans `AbstractBlueprintIterator.java:91-119` :
//! le test de saut tourne au plus `getMaxBlocksCheckedPerCall()` **+ 1** fois
//! (`count++ < max`, un `do … while`), puis rend `CONFIG_LIMIT`. Le nombre est
//! `10000` pour un constructeur (`BuildingStructureHandler.java:300-303`) et la
//! valeur de la configuration de Structurize pour un handler créatif
//! (`CreativeStructureHandler.java:70-73`), donc c'est un fait d'appelant ici :
//! [`MAX_BLOCKS_CHECKED_PER_CALL`] est la constante du constructeur, et
//! [`LoadOnly::per_call`] porte l'autre.
//!
//! # Ce que ce module ne fait pas
//!
//! - **Aucun appel au monde.** Les trois parcours sont des positions et des
//!   dimensions : une cellule « déjà correcte » ou « à casser » est une décision
//!   de monde, que le port exprime par le prédicat de saut
//!   ([`walk`]) — l'appelant y met ce qu'il a lu.
//! - **Aucune rotation.** Java tourne le *blueprint* (`Blueprint.setRotationMirror`)
//!   avant de le lire ; le port garde les coordonnées telles que scannées et
//!   laisse [`crate::structures::Placing`] porter la pose.
//! - **Sept ordres sur huit.** `inwardcircle`, `inwardcircleheight1` à `4`,
//!   `hilbert`, `random` sont enregistrés par Structurize
//!   (`StructureIterators.java:24-34`) et ne sont portés nulle part : [`Order::named`]
//!   les refuse nommément au lieu de retomber sur `default` en silence.
//!
//! # Mesures sur le corpus (23/11/2026)
//!
//! 9 515 `.blueprint`, 143 417 couches, 68 de haut au plus
//! (`pagoda/mystic/enchanter1`), 2 809 cellules de couche au plus (53 × 53,
//! `birch/decorations/parks/hedgemaze`). **20 094 couches (14,0 %) sont
//! entièrement d'air**, dans 4 491 fichiers (47,2 %) — et Java les balaie
//! quand même, cellule par cellule, chacune sautée par `skipBuilding`. Aucun
//! fichier n'a d'axe de taille 0.
//!
//! Sur les cadres : 81 fichiers contiennent un `hframe`, 102 un `vframe`, 80 les
//! deux, **aucun `hframe` seul** ; 18 fichiers ont des `hframe` à des hauteurs
//! différentes et 29 un `hframe` qui n'est pas aussi un `vframe`. 7 982 fichiers
//! portent le `blueprintDataProvider` d'ancre sur exactement une cellule, 314 sur
//! plusieurs, 1 219 aucun — et 264 posent une cellule du bloc d'ancre, dont 261 en
//! plus d'une charge : ces 261 perdent leur ancre (deux candidates, donc repli sur
//! le centre, `Blueprint.java:591-604`). **99 fichiers** seulement ont donc une
//! étape `BUILD_FRAME`, dont la liste va de 16 cadres (`cowboy1`) à 532
//! (`florist1`) ; trois fichiers en portent les tags sans que Java puisse les lire
//! (`frame.rs` §4).
//!
//! Chaque mesure est reprise dans le test qui la nomme, avec son fichier.

use crate::blueprint::Pos;

pub mod frame;
pub mod layer;
pub mod load_only;
pub mod order;

pub use frame::{
    Anchor, AnchorSource, FrameTags, Frames, Tag, anchor_of, frame_tags, frames_of, tags_of,
};
pub use layer::{Layer, LayerSlice, LayerTurn, RequestLadder, RequestStage, next_layer};
pub use load_only::{LoadOnly, Reading, Stack};
pub use order::{DefaultOrder, JAVA_ORDERS, Order};

/// Le nombre de cellules qu'un constructeur examine au plus par pas.
///
/// `BuildingStructureHandler.java:300-303` : `getMaxBlocksCheckedPerCall()` rend
/// `10000`. Ce n'est pas un budget de pose — c'est le nombre de cellules qu'un
/// `increment(prédicat)` peut **sauter** avant de rendre `CONFIG_LIMIT`
/// (`AbstractBlueprintIterator.java:116`). Le handler créatif, lui, lit la
/// configuration du serveur de Structurize (`CreativeStructureHandler.java:70-73`)
/// : c'est pourquoi [`LoadOnly`] reçoit le sien.
pub const MAX_BLOCKS_CHECKED_PER_CALL: u32 = 10_000;

/// Ce qu'un itérateur répond quand on lui demande la cellule suivante.
///
/// Les deux seules issues d'`AbstractBlueprintIterator.Result` qu'un parcours
/// consomme : `NEW_BLOCK` ou `AT_END` (`:96-98`). La troisième, `CONFIG_LIMIT`,
/// n'est pas rendue par un itérateur — c'est [`Step::ConfigLimit`], qui
/// appartient à la boucle de [`walk`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les deux réponses d'un incrément, rien d'autre
pub enum Advance {
    /// `Result.NEW_BLOCK` : la cellule où l'itérateur vient d'arriver.
    Cell(Pos),
    /// `Result.AT_END` : il n'y a plus rien, et l'itérateur a pu se remettre à zéro.
    AtEnd,
}

/// Le résultat d'un pas de parcours, tel que `increment(prédicat)` le rend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois valeurs d'AbstractBlueprintIterator.Result
pub enum Step {
    /// Une cellule à traiter.
    Cell(Pos),
    /// Plus rien à parcourir.
    Finished,
    /// Le budget de cellules examinées est épuisé : reposer la question au pas suivant.
    ConfigLimit,
}

/// La boucle qui saute les cellules déjà réglées — `iterateWithCondition`.
///
/// Java (`AbstractBlueprintIterator.java:91-119`) :
///
/// ```text
/// count = 0
/// do {
///     if (next() == AT_END) return AT_END
///     pos = getProgressPos()
///     if (skipCondition.test(info, worldPos, handler)) continue      // :105
///     else if (!isRemoving() && worldMatches) { triggerSuccess; continue }  // :109-113
///     return NEW_BLOCK
/// } while (count++ < max)
/// return CONFIG_LIMIT
/// ```
///
/// Le port réunit les deux `continue` en un seul prédicat, parce que les deux
/// demandent le monde : le premier lit l'état du blueprint **et** du monde, le
/// second compare les deux. `crate::placement::decide` répond déjà « que faire de
/// cette cellule » ; ici la seule question est « faut-il la sauter », et
/// l'appelant y met ce qu'il a lu.
///
/// **Le budget est `max + 1`, pas `max`** : `count++ < max` est un `do … while`,
/// donc le corps tourne une fois de plus que la valeur. Mesuré sur la boucle
/// Java, et le test le fige.
pub fn walk(next: &mut dyn FnMut() -> Advance, skip: &mut dyn FnMut(Pos) -> bool) -> Step {
    let mut checked: u32 = 0;
    loop {
        let at = match next() {
            Advance::AtEnd => return Step::Finished,
            Advance::Cell(at) => at,
        };
        if !skip(at) {
            return Step::Cell(at);
        }
        if checked >= MAX_BLOCKS_CHECKED_PER_CALL {
            return Step::ConfigLimit;
        }
        checked += 1;
    }
}

/// Pourquoi un parcours n'a pas pu se faire, nommé.
///
/// Chaque variante est une règle qui existe dans le Java, et la doc dit où. Un
/// nom n'est **pas** une clé de langue : celles-ci vivent dans
/// `assets/minecolonies/lang/`, que ce module ne possède pas.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : le jeu de refus propre à ce module, fermé exprès
pub enum Refusal {
    /// `setLayer` hors du volume : Java indexe `structure[layer]`
    /// (`LayerBlueprintIterator.java:228`) et lève
    /// `ArrayIndexOutOfBoundsException` ; le port refuse.
    LayerOutOfRange { layer: i32, height: u16 },
    /// Un axe de taille 0. Aucun des 9 515 fichiers n'en a, et Java lèverait une
    /// exception au premier `% size` (`AbstractBlueprintIterator.java:131-133`).
    EmptyStructure { size: [u16; 3] },
    /// Une cellule hors de la boîte du blueprint : Java rend un
    /// `BlueprintPositionInfo` dont le `BlockInfo` est `null`
    /// (`Blueprint.java:894-899`) et le premier `getBlockInfo().getState()` lève.
    NotInStructure { at: Pos, size: [u16; 3] },
    /// La cellule d'ancre n'existe pas : boîte dégénérée, donc rien où lire les
    /// tags (`Blueprint.java:591-604`, repli sur `(sizeX/2, 0, sizeZ/2)`).
    NoAnchor { size: [u16; 3] },
    /// La cellule d'ancre ne porte pas de `blueprintDataProvider` — ou le porte
    /// sans `posTagMap`. Java rend une carte vide (`BlueprintTagUtils.java:35-42`,
    /// `IBlueprintDataProviderBE.java:147-150`) ; le port nomme la cause.
    NoTagMap { anchor: Pos },
    /// La carte de tags existe et ne donne aucun cadre : `hframe < 2` **et** aucun
    /// `vframe` (`AbstractEntityAIStructure.java:561-566`, qui rend `null` et
    /// saute l'étape).
    NoFrameTags { horizontal: usize, vertical: usize },
    /// Un ordre enregistré par Structurize que ce port ne porte pas.
    OrderNotPorted { id: String },
    /// Aucun bloc de remplissage : `getSolidSubstitution` lit
    /// `building.getSetting(FILL_BLOCK).getValue()` (`AbstractEntityAIStructure.java:1152-1155`)
    /// et `getSetting` rend `null` quand la hutte ne déclare pas la clé
    /// (`SettingsModule.java:35-38`) — le `.getValue()` lève alors.
    NoFillBlock,
}

impl Refusal {
    /// Le nom de la variante, préfixé pour qu'on ne le confonde pas avec une phrase.
    pub fn name(&self) -> &'static str {
        match self {
            Self::LayerOutOfRange { .. } => "blueprint_iterators.refusal.layer_out_of_range",
            Self::EmptyStructure { .. } => "blueprint_iterators.refusal.empty_structure",
            Self::NotInStructure { .. } => "blueprint_iterators.refusal.not_in_structure",
            Self::NoAnchor { .. } => "blueprint_iterators.refusal.no_anchor",
            Self::NoTagMap { .. } => "blueprint_iterators.refusal.no_tag_map",
            Self::NoFrameTags { .. } => "blueprint_iterators.refusal.no_frame_tags",
            Self::OrderNotPorted { .. } => "blueprint_iterators.refusal.order_not_ported",
            Self::NoFillBlock => "blueprint_iterators.refusal.no_fill_block",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Une cellule dans les bornes `[0, size)`.
///
/// Les trois parcours refusent le hors-bornes au lieu de laisser un `get` lever :
/// c'est `Refusal::NotInStructure`, et il porte la boîte pour que le journal dise
/// *où* la cellule sortait.
pub(crate) fn inside(at: Pos, size: [u16; 3]) -> Result<(), Refusal> {
    if at.x < 0
        || at.y < 0
        || at.z < 0
        || u32::try_from(at.x).is_ok_and(|x| x >= u32::from(size[0]))
        || u32::try_from(at.y).is_ok_and(|y| y >= u32::from(size[1]))
        || u32::try_from(at.z).is_ok_and(|z| z >= u32::from(size[2]))
    {
        return Err(Refusal::NotInStructure { at, size });
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod fixtures {
    //! Un blueprint monté à la main : les trois parcours lisent des positions et
    //! des tailles, jamais un fichier, donc leurs tests n'en lisent pas non plus.
    //!
    //! La forme est celle de `crate::blueprint::format` : `blocks` en `y` majeur
    //! puis `z` puis `x`, une palette partagée, et des entités de bloc à leur
    //! position. Les fichiers réels servent de preuve dans les tests qui les
    //! **nomment** ; ce montage sert aux cas qu'aucun fichier ne porte.

    use std::collections::BTreeMap;
    use std::sync::Arc;

    use mod_api::{Compound, Tag};

    use crate::blueprint::{Block, BlockEntity, BlockState, Blueprint, Pos, Size};

    /// Un état sans propriété.
    pub fn state(name: &str) -> BlockState {
        BlockState {
            name: name.to_owned(),
            properties: BTreeMap::new(),
        }
    }

    /// Un compound portant les clés demandées, chacune avec un compound vide.
    pub fn compound(keys: &[&str]) -> Compound {
        let mut data = Compound::new();
        for key in keys {
            data.insert((*key).into(), Tag::Compound(Compound::new()));
        }
        data
    }

    /// Un blueprint `size` rempli d'un seul état, avec zéro ou une entité de bloc.
    pub fn blueprint(
        size: (u16, u16, u16),
        name: &str,
        entity: Option<(Pos, &str, Compound)>,
    ) -> Blueprint {
        let state = Arc::new(state(name));
        let mut blocks =
            Vec::with_capacity(usize::from(size.0) * usize::from(size.1) * usize::from(size.2));
        for y in 0..size.1 {
            for z in 0..size.2 {
                for x in 0..size.0 {
                    blocks.push(Block {
                        pos: Pos::new(i32::from(x), i32::from(y), i32::from(z)),
                        palette_index: 0,
                        state: Arc::clone(&state),
                    });
                }
            }
        }
        let block_entities = entity
            .into_iter()
            .map(|(pos, id, data)| BlockEntity {
                pos,
                id: id.to_owned(),
                data,
            })
            .collect();
        Blueprint {
            format_version: 1,
            data_version: 3465,
            size: Size {
                x: size.0,
                y: size.1,
                z: size.2,
            },
            name: None,
            architects: Vec::new(),
            required_mods: Vec::new(),
            primary_offset: Some(Pos::new(0, 0, 0)),
            palette: vec![state],
            blocks,
            block_entities,
            entities: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32, z: i32) -> Pos {
        Pos::new(x, y, z)
    }

    #[test]
    fn every_refusal_has_its_own_namespaced_name() {
        let all = [
            Refusal::LayerOutOfRange {
                layer: -1,
                height: 7,
            },
            Refusal::EmptyStructure { size: [0, 1, 1] },
            Refusal::NotInStructure {
                at: at(2, 0, 0),
                size: [2, 1, 1],
            },
            Refusal::NoAnchor { size: [0, 0, 0] },
            Refusal::NoTagMap {
                anchor: at(1, 2, 3),
            },
            Refusal::NoFrameTags {
                horizontal: 1,
                vertical: 0,
            },
            Refusal::OrderNotPorted {
                id: String::from("hilbert"),
            },
            Refusal::NoFillBlock,
        ];
        let mut names: Vec<&str> = all.iter().map(Refusal::name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len(), "two refusals share a name");
        for refusal in &all {
            assert_eq!(refusal.to_string(), refusal.name(), "Display is the name");
            assert!(
                refusal.name().starts_with("blueprint_iterators.refusal."),
                "a name has to be namespaced: {}",
                refusal.name()
            );
        }
    }

    #[test]
    fn a_refusal_is_an_error_so_a_caller_can_use_the_question_mark() {
        fn assert_error<E: std::error::Error>(_: &E) {}
        assert_error(&Refusal::NoFillBlock);
    }

    #[test]
    fn the_walk_skips_until_a_cell_is_kept() {
        // The three first cells are skipped, the fourth is kept: the loop answers
        // it and stops there (`AbstractBlueprintIterator.java:114`).
        let cells = [at(0, 0, 0), at(1, 0, 0), at(2, 0, 0), at(3, 0, 0)];
        let mut cursor = 0usize;
        let mut source = || {
            let answer = if cursor < cells.len() {
                Advance::Cell(cells[cursor])
            } else {
                Advance::AtEnd
            };
            cursor += 1;
            answer
        };
        let mut skip = |pos: Pos| pos.x < 3;
        assert_eq!(walk(&mut source, &mut skip), Step::Cell(at(3, 0, 0)));
        // The cursor stopped right after the kept cell: the walk does not read
        // further once it has an answer.
        assert_eq!(cursor, 4);
    }

    #[test]
    fn an_exhausted_iterator_finishes_without_asking_the_predicate() {
        let mut empty = || Advance::AtEnd;
        let mut never = |_: Pos| panic!("the predicate must not be called");
        assert_eq!(walk(&mut empty, &mut never), Step::Finished);
    }

    #[test]
    fn the_budget_is_max_plus_one_checks() {
        // `do { … } while (count++ < max)` runs the body max + 1 times; a walk that
        // would skip for ever therefore answers CONFIG_LIMIT after 10 001 cells,
        // not 10 000 (`AbstractBlueprintIterator.java:116`).
        let mut calls = 0u32;
        let mut endless = || {
            calls += 1;
            Advance::Cell(at(0, 0, 0))
        };
        let mut always = |_: Pos| true;
        assert_eq!(walk(&mut endless, &mut always), Step::ConfigLimit);
        assert_eq!(calls, MAX_BLOCKS_CHECKED_PER_CALL + 1);
    }

    #[test]
    fn a_cell_is_in_the_box_only_inside_it() {
        let size = [2, 3, 4];
        assert!(inside(at(0, 0, 0), size).is_ok());
        assert!(inside(at(1, 2, 3), size).is_ok());
        // The upper bound is exclusive on all three axes.
        assert_eq!(
            inside(at(2, 0, 0), size),
            Err(Refusal::NotInStructure {
                at: at(2, 0, 0),
                size
            })
        );
        assert_eq!(
            inside(at(0, 3, 0), size),
            Err(Refusal::NotInStructure {
                at: at(0, 3, 0),
                size
            })
        );
        assert_eq!(
            inside(at(0, 0, 4), size),
            Err(Refusal::NotInStructure {
                at: at(0, 0, 4),
                size
            })
        );
        // Java's `BlockPos` is signed, and so is the refusal.
        assert!(inside(at(-1, 0, 0), size).is_err());
    }
}
