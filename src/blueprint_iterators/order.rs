//! L'ordre de visite d'une couche : `default`, le serpentin de Structurize.
//!
//! Référence Java : `com.ldtteam.structurize.placement.BlueprintIteratorDefault`
//! (83 lignes) et la table qui le nomme, `StructureIterators.java:24-71`.
//!
//! **Pourquoi ce fichier existe.** `LayerBlueprintIterator` ne parcourt rien : il
//! prend une stratégie par son **nom** (`LayerBlueprintIterator.java:63`,
//! `StructureIterators.getIterator(iteratorId, handler)`) et l'enveloppe. Un ordre
//! de couche sans serpentin ne serait pas testable, et un port qui choisirait un
//! ordre « raisonnable » à la place ne serait pas le même mod : la position de la
//! première cellule, la fin de chaque rangée et le sens des rangées changent tout
//! ce qu'un constructeur pose d'abord.
//!
//! # L'algorithme, et ses trois pièges
//!
//! ```text
//! si la position est NULL_POS : la mettre à (-1, up ? 0 : sizeY-1, 0)
//! si z est pair  : x+1 ; si x >= sizeX  → (sizeX-1, y, z+1) ; si z >= sizeZ → (0, y±1, 0)
//! sinon          : x-1 ; si x <= -1     → (0,       y, z+1) ; si z >= sizeZ → (0, y±1, 0)
//! si le nouveau y sort du volume : reset() et AT_END
//! ```
//!
//! 1. **Le premier pas part de `x = -1`** (`:32-35`) : c'est `x+1` qui donne
//!    `(0, 0, 0)`, donc la cellule `(-1, 0, 0)` n'est jamais visitée.
//! 2. **Les rangées alternent** : `z` pair va de gauche à droite (`x+1`), `z`
//!    impair de droite à gauche (`x-1`). C'est un serpentin, pas un balayage.
//! 3. **`AT_END` remet tout à zéro** (`:58-62`, `:76-80` appellent `reset()`) :
//!    après la dernière cellule, la position n'est plus la dernière — elle est
//!    `NULL_POS`. Un appelant qui lit la position après `AT_END` lit `None`.
//!
//! # Ce que le port ajoute, et pourquoi
//!
//! - **La taille est un paramètre** au lieu d'être lue sur le handler : la couche
//!   passe `(sizeX, 1, sizeZ)` (`LayerBlueprintIterator.java:222-224`) et le
//!   constructeur d'une étape non découpée passe la taille entière
//!   (`AbstractEntityAIStructure.java:396` utilise l'itérateur complet). Une seule
//!   implémentation sert les deux, exactement comme en Java.
//! - **`set_progress` refuse de diviser par zéro** : Java fait `valeur % size`
//!   (`AbstractBlueprintIterator.java:131-133`) et lèverait
//!   `ArithmeticException` sur un axe de 0. Aucun fichier du corpus n'a d'axe à 0
//!   (mesuré : le minimum est 1) et `Layer::new` refuse la boîte dégénérée avant
//!   d'arriver ici ; ce chemin n'est donc qu'une ceinture.
//! - **Les sept autres ordres sont refusés, pas imités** ([`Order::named`]).

use crate::blueprint::Pos;

use super::Refusal;

/// Les huit ordres que Structurize enregistre, dans l'ordre de sa table.
///
/// `StructureIterators.java:24-34`. Les noms sont ceux qu'un ordre de travail
/// sauvegarde réellement (`getIteratorType`, `AbstractEntityAIStructureWithWorkOrder
/// .java:247` et `EntityAIQuarrier.java:363`, `:497`).
pub const JAVA_ORDERS: [&str; 8] = [
    "default",
    "inwardcircle",
    "inwardcircleheight1",
    "inwardcircleheight2",
    "inwardcircleheight3",
    "inwardcircleheight4",
    "hilbert",
    "random",
];

/// L'ordre de visite, tel qu'un ordre de travail le nomme.
///
/// Un seul est porté. Les six `inwardcircle*` sont un parcours en spirale depuis
/// le bord, `hilbert` une courbe de Hilbert et `random` un tirage — chacun un
/// fichier de plus dans Structurize, et aucun n'est utilisé par les huttes du
/// pack : `default` est celui que `setIteratorType` écrit par défaut
/// (`EntityAIQuarrier.java:363`, `AbstractEntityAIStructureWithWorkOrder.java:247-251`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustif : les ordres que ce port porte, un pour l'instant
pub enum Order {
    /// `BlueprintIteratorDefault` : le serpentin, rangée par rangée, du bas vers
    /// le haut.
    #[default]
    Default,
}

impl Order {
    /// L'ordre que ce nom désigne, ou le refus nommé.
    ///
    /// Deux règles différentes, et il ne faut pas les confondre
    /// (`StructureIterators.java:62-71`) :
    ///
    /// - **nom absent de la table** → `BlueprintIteratorDefault`. C'est le repli
    ///   de Java, donc `""`, un identifiant inventé ou celui d'un autre mod
    ///   répondent `Default` — sans le dire, comme Java.
    /// - **nom présent mais non porté** → [`Refusal::OrderNotPorted`]. Java
    ///   instancierait la classe ; le port n'en a pas, et retomber sur `default`
    ///   changerait l'ordre de pose sans le dire. C'est la seule divergence de
    ///   ce fichier, et elle est bruyante par construction.
    pub fn named(id: &str) -> Result<Order, Refusal> {
        if id == "default" || !JAVA_ORDERS.contains(&id) {
            return Ok(Order::Default);
        }
        Err(Refusal::OrderNotPorted { id: id.to_owned() })
    }

    /// L'identifiant que Java écrirait pour cet ordre.
    pub fn id(self) -> &'static str {
        match self {
            Order::Default => "default",
        }
    }

    /// Un curseur neuf pour cet ordre.
    pub fn cursor(self) -> DefaultOrder {
        match self {
            Order::Default => DefaultOrder::new(),
        }
    }
}

/// Le curseur du serpentin — l'état de `BlueprintIteratorDefault`, sans handler.
///
/// `None` est `NULL_POS` : Java le représente par `BlockPos(-1, -1, -1)`
/// (`AbstractBlueprintIterator.java:21`), et c'est la seule valeur qui distingue
/// « pas encore commencé » de « commencé à `(0, 0, 0)` ».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultOrder {
    progress: Option<Pos>,
    prev: Option<Pos>,
}

impl DefaultOrder {
    /// Un curseur qui n'a pas encore bougé.
    pub const fn new() -> DefaultOrder {
        DefaultOrder {
            progress: None,
            prev: None,
        }
    }

    /// `getProgressPos` : `None` pour `NULL_POS`.
    pub fn progress(&self) -> Option<Pos> {
        self.progress
    }

    /// `getPrevProgressPos` : la cellule d'avant le dernier pas.
    pub fn prev(&self) -> Option<Pos> {
        self.prev
    }

    /// `reset()` (`AbstractBlueprintIterator.java:167-174`) : tout à `NULL_POS`.
    pub fn reset(&mut self) {
        self.progress = None;
        self.prev = None;
    }

    /// `setProgressPos` (`AbstractBlueprintIterator.java:121-135`).
    ///
    /// La position est ramenée dans la boîte par un **modulo** de chaque axe —
    /// c'est ainsi que Java transforme une position venue d'une sauvegarde en
    /// position de la structure. Un `None` est `NULL_POS`, jamais un modulo.
    ///
    /// Le modulo de Java garde le signe du dividende (`-1 % 8 == -1`) ; celui de
    /// Rust aussi, et c'est ce que ce code utilise — pas `rem_euclid`.
    pub fn set_progress(&mut self, at: Option<Pos>, size: (u16, u16, u16)) {
        self.prev = self.progress;
        self.progress = at.map(|pos| {
            Pos::new(
                wrap(pos.x, size.0),
                wrap(pos.y, size.1),
                wrap(pos.z, size.2),
            )
        });
    }

    /// Un pas — `increment()` ou `decrement()` (`BlueprintIteratorDefault.java:32-83`).
    ///
    /// `up` est le sens de la **verticale** : `true` monte d'une couche en fin de
    /// volume, `false` descend. Le serpentin horizontal ne change pas de sens.
    /// `None` est `AT_END`, et le curseur est alors revenu à `NULL_POS` par
    /// `reset()` (`:58-62`).
    pub fn step(&mut self, size: (u16, u16, u16), up: bool) -> Option<Pos> {
        let sx = i32::from(size.0);
        let sy = i32::from(size.1);
        let sz = i32::from(size.2);

        self.prev = self.progress;
        let mut pos = match self.progress {
            // `progressPos.set(-1, up ? 0 : sizeY - 1, 0)` (`:34-37`).
            None => Pos::new(-1, if up { 0 } else { sy - 1 }, 0),
            Some(pos) => pos,
        };

        let ended = if pos.z % 2 == 0 {
            // Rangée paire : vers la droite (`:39-56`).
            pos.x += 1;
            if pos.x >= sx {
                pos.x = sx - 1;
                pos.z += 1;
                if pos.z >= sz {
                    pos.x = 0;
                    pos.z = 0;
                    pos.y += if up { 1 } else { -1 };
                    (up && pos.y >= sy) || (!up && pos.y <= -1)
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            // Rangée impaire : vers la gauche (`:58-81`).
            pos.x -= 1;
            if pos.x <= -1 {
                pos.x = 0;
                pos.z += 1;
                if pos.z >= sz {
                    pos.z = 0;
                    pos.y += if up { 1 } else { -1 };
                    (up && pos.y >= sy) || (!up && pos.y <= -1)
                } else {
                    false
                }
            } else {
                false
            }
        };

        if ended {
            self.reset();
            return None;
        }
        self.progress = Some(pos);
        Some(pos)
    }
}

/// `valeur % taille`, et la valeur telle quelle sur un axe de 0.
///
/// Java divise (`AbstractBlueprintIterator.java:131-133`) et lèverait ; un axe de
/// 0 n'existe pas dans le corpus et `Layer::new` le refuse, donc ce chemin n'est
/// qu'une ceinture — mais une ceinture qui ne panique pas.
fn wrap(value: i32, size: u16) -> i32 {
    if size == 0 {
        return value;
    }
    value % i32::from(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32, z: i32) -> Pos {
        Pos::new(x, y, z)
    }

    /// The first `count` cells of a walk over `size`, upwards.
    fn cells(size: (u16, u16, u16), count: usize) -> Vec<Pos> {
        let mut cursor = DefaultOrder::new();
        let mut out = Vec::new();
        for _ in 0..count {
            match cursor.step(size, true) {
                Some(pos) => out.push(pos),
                None => break,
            }
        }
        out
    }

    #[test]
    fn the_first_cell_is_zero_zero_zero_not_minus_one() {
        // `:32-35`: the cursor starts at x = -1 and the first step is x + 1.
        let mut cursor = DefaultOrder::new();
        assert_eq!(cursor.progress(), None, "NULL_POS before the first step");
        assert_eq!(cursor.step((4, 1, 3), true), Some(at(0, 0, 0)));
        assert_eq!(cursor.prev(), None, "nothing before the first cell");
    }

    #[test]
    fn rows_alternate_direction() {
        // A 3-wide, 2-deep layer: row z=0 left to right, row z=1 right to left.
        let walked = cells((3, 1, 2), 6);
        assert_eq!(
            walked,
            vec![
                at(0, 0, 0),
                at(1, 0, 0),
                at(2, 0, 0),
                at(2, 0, 1),
                at(1, 0, 1),
                at(0, 0, 1),
            ]
        );
    }

    #[test]
    fn the_row_end_keeps_the_last_column_then_moves_one_depth() {
        // `if (x >= sizeX) progressPos.set(sizeX - 1, y, z + 1)` (`:43-46`): the
        // cell (sizeX, y, z) is never visited, the walk steps back to sizeX - 1.
        let walked = cells((2, 1, 2), 4);
        assert_eq!(
            walked,
            vec![at(0, 0, 0), at(1, 0, 0), at(1, 0, 1), at(0, 0, 1)]
        );
        assert!(!walked.contains(&at(2, 0, 0)));
    }

    #[test]
    fn a_layer_of_one_cell_ends_after_that_cell() {
        let mut cursor = DefaultOrder::new();
        assert_eq!(cursor.step((1, 1, 1), true), Some(at(0, 0, 0)));
        assert_eq!(cursor.step((1, 1, 1), true), None);
    }

    #[test]
    fn the_end_resets_the_cursor_instead_of_staying_on_the_last_cell() {
        // `:58-62` calls `reset()`, so `getProgressPos()` after AT_END is NULL_POS.
        let mut cursor = DefaultOrder::new();
        cursor.step((1, 1, 1), true);
        assert!(cursor.progress().is_some());
        assert_eq!(cursor.step((1, 1, 1), true), None);
        assert_eq!(
            cursor.progress(),
            None,
            "AT_END leaves NULL_POS, not (0,0,0)"
        );
        assert_eq!(cursor.prev(), None);
    }

    #[test]
    fn going_up_then_down_visits_the_volume_in_the_two_senses() {
        // A 1x3x1 volume, up: y 0, 1, 2. Down: y 0, 1, 2 again from the bottom
        // of the walk, because `!up` starts at sizeY - 1 (`:34-37`, `:66`).
        assert_eq!(
            cells((1, 3, 1), 3),
            vec![at(0, 0, 0), at(0, 1, 0), at(0, 2, 0)]
        );
        let mut down = DefaultOrder::new();
        assert_eq!(down.step((1, 3, 1), false), Some(at(0, 2, 0)));
        assert_eq!(down.step((1, 3, 1), false), Some(at(0, 1, 0)));
        assert_eq!(down.step((1, 3, 1), false), Some(at(0, 0, 0)));
        assert_eq!(down.step((1, 3, 1), false), None);
    }

    #[test]
    fn setting_a_position_wraps_it_into_the_box() {
        // `AbstractBlueprintIterator.java:131-133`: a saved position is brought
        // back with a modulo of each axis, not rejected.
        let mut cursor = DefaultOrder::new();
        cursor.set_progress(Some(at(9, 0, 4)), (8, 1, 4));
        assert_eq!(cursor.progress(), Some(at(1, 0, 0)));
    }

    #[test]
    fn the_modulo_keeps_the_signed_remainder_like_java() {
        // Java's `%` keeps the dividend's sign, so -1 stays -1; `rem_euclid` would
        // answer 7 and walk the wrong row.
        let mut cursor = DefaultOrder::new();
        cursor.set_progress(Some(at(-1, 0, -1)), (8, 1, 4));
        assert_eq!(cursor.progress(), Some(at(-1, 0, -1)));
    }

    #[test]
    fn setting_no_position_is_null_pos_not_the_origin() {
        let mut cursor = DefaultOrder::new();
        cursor.set_progress(Some(at(1, 0, 1)), (4, 1, 4));
        cursor.set_progress(None, (4, 1, 4));
        assert_eq!(cursor.progress(), None);
        assert_eq!(cursor.prev(), Some(at(1, 0, 1)), "the old one becomes prev");
    }

    #[test]
    fn reset_clears_both_positions() {
        let mut cursor = DefaultOrder::new();
        cursor.step((2, 1, 2), true);
        cursor.reset();
        assert_eq!(cursor.progress(), None);
        assert_eq!(cursor.prev(), None);
        // And a reset cursor starts over.
        assert_eq!(cursor.step((2, 1, 2), true), Some(at(0, 0, 0)));
    }

    #[test]
    fn the_table_is_java_own_and_exactly_one_entry_is_ported() {
        // `StructureIterators.java:24-34` registers eight names. The port carries
        // one; the test fails the day another is added without an id in `Order`.
        assert_eq!(JAVA_ORDERS.len(), 8);
        let ported: Vec<&str> = JAVA_ORDERS
            .iter()
            .copied()
            .filter(|id| Order::named(id).is_ok())
            .collect();
        assert_eq!(ported, vec!["default"]);
        assert_eq!(Order::named("default"), Ok(Order::Default));
        // `StructureIterators.getIterator` (`:62-67`) : `iteratorProducers.get(id)`
        // rend `null` pour un identifiant **absent de la table**, et le repli est
        // `new BlueprintIteratorDefault(handler)`. La chaîne vide est absente de la
        // table (`:28-36`), donc elle tombe dans ce repli comme un identifiant
        // inventé : `named` rend `Ok`, pas un refus.
        assert_eq!(Order::named(""), Ok(Order::Default));
        // Et l'id se relit, ce qui est ce dont un ordre de travail sauvegardé a
        // besoin quand il réécrit l'ordre qu'il vient de lire.
        assert_eq!(
            Order::named("")
                .expect("the empty id is Java's fallback, not a refusal")
                .id(),
            "default"
        );
        // The id round-trips: a saved work order can be written back.
        for order in [Order::Default] {
            assert_eq!(Order::named(order.id()), Ok(order));
        }
    }

    #[test]
    fn an_unregistered_id_falls_back_to_default_like_java() {
        // `StructureIterators.java:62-67`: `iteratorProducers.get(id)` is null →
        // `new BlueprintIteratorDefault(handler)`. The empty string is not in the
        // table either, so it falls back like any unknown id instead of being a
        // refusal of its own.
        assert_eq!(Order::named("typo"), Ok(Order::Default));
        assert_eq!(Order::named(""), Ok(Order::Default));
        assert_eq!(Order::named("mymod:spiral"), Ok(Order::Default));
    }

    #[test]
    fn a_registered_but_unported_order_is_refused_by_name() {
        // The six inward circles, hilbert and random are registered Java classes
        // this port does not carry; answering `Default` would silently reorder a
        // build.
        for id in ["inwardcircle", "hilbert", "random", "inwardcircleheight3"] {
            assert_eq!(
                Order::named(id),
                Err(Refusal::OrderNotPorted {
                    id: String::from(id)
                }),
                "{id}"
            );
        }
    }

    #[test]
    fn a_cursor_from_an_order_behaves_like_a_fresh_one() {
        assert_eq!(Order::Default.cursor(), DefaultOrder::new());
    }
}
