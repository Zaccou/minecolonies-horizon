//! Le panneau de colonie : `colonysign`.
//!
//! Référence Java : `ItemColonySign.java` (220 lignes) pour l'item,
//! `BlockColonySign.java` (156) pour le bloc — et **c'est le bloc qui écrit**, pas l'item :
//! `setPlacedBy` (`:91-109`) recopie la colonie de la pile dans le block entity.
//!
//! Un panneau n'est pas un parchemin : il reste dans le monde. Un item de panneau, lui,
//! vit trois vies :
//!
//! | Geste | Ce qui se passe | Java |
//! | --- | --- | --- |
//! | clic droit, accroupi, sur une **hutte de porte** | le panneau se **nomine** sur cette colonie (deux clés sur la pile) | `:64-114` |
//! | clic droit, accroupi, sur un **panneau** | même chose, ou **reliure** de deux colonies si la pile en nomme déjà une autre | `:115-158` |
//! | clic droit, sans s'accroupir | pose du bloc, comme n'importe quel objet-bloc | `:161` |
//! | pose | le bloc demande un nœud à la colonie avant de se laisser poser | `:164-202` |
//!
//! **Deux conditions pour nominer, et deux refus.** La hutte de porte doit avoir une
//! colonie (`:70-74`, `SIGN_NULL_COLONY`) et un bâtiment de niveau au moins 1
//! (`:76-80`, `SIGN_BAD_GATEHOUSE`) — une hutte posée mais pas encore montée n'accepte
//! pas de panneau. Le panneau, lui, doit avoir une colonie qui résout encore
//! (`:119-124`), sinon le même `SIGN_NULL_COLONY`.
//!
//! **La permission est demandée à la colonie de la pile, pas à celle qu'on clique.**
//! `sourceColony.getPermissions().hasPermission(ctx.getPlayer(), Action.MANAGE_HUTS)`
//! (`:92`, `:136`) : c'est la colonie **que le panneau vise déjà** qui décide si l'on a
//! le droit de la relier à une autre. Et Java se trompe de nom dans le message de la
//! branche porte : il affiche `buildingEntity.getColony().getName()` (`:94`), la colonie
//! **cliquée**, alors que le refus concerne la colonie de la pile ; la branche panneau,
//! elle, affiche bien `sourceColony.getName()` (`:138`). Le port garde les deux refus
//! distincts — [`Refusal::NotMine`] contre [`Refusal::LacksPermission`] — pour que
//! l'appelant puisse nommer la bonne colonne.
//!
//! **`canPlace` écrit.** `canPlace` (`:164-202`) n'est pas une question : il appelle
//! `colony.getConnectionManager().addNewConnectionNode(pos)` (`:189`), qui **crée un nœud
//! en attente**. Une méthode nommée `can…` qui mute, et que `BlockItem` peut consulter
//! plus d'une fois. Le port la nomme [`may_place`] et en fait la seule fonction qui
//! prenne `&mut Connections` — le reste de ce module est pur.
//!
//! **Ce que ce module ne refait pas.** La chaîne de panneaux est
//! [`crate::manager_04::connections`] (`attempt_add_node` = `addNewConnectionNode`,
//! `attempt_connect` = `attemptEstablishConnection`, `remove_node` =
//! `removeConnectionNode`) ; le bloc entity est [`crate::tile_entities::colony_sign`]
//! (`place` = `setColonyAndAnchor`) ; la pose d'un bloc est [`crate::blocks::placement`].
//! Ce module décide **quand** les appeler et **ce que leurs refus veulent dire**.

use crate::base::Pos;
use crate::blocks::{Block, Place, PlacePath, Placed};
use crate::colony::permissions::Action;
use crate::colony::Colony;
use crate::manager_04::connections::{Connections, Plan, Refusal as ConnectionRefusal, Severed};
use crate::tile_entities::colony_sign::ColonySign;

use super::tag::{self, SignTag};

/// `properties.stacksTo(Constants.STACKSIZE)` (`ItemColonySign.java:54`,
/// `api/util/constant/Constants.java:23`). A sign stacks like a block, which is why the
/// item table of [`crate::items`] does not carry it — `BlockColonySign.registerBlockItem`
/// (`:151-155`) creates it.
pub const STACKSIZE: u8 = 64;

/// `BlockColonySign.BLOCK_NAME` (`:56`), the block this item places.
pub const BLOCK: &str = "colonysign";

/// `COM_MINECOLONIES_SIGN_COLONY_SET` (`TranslationConstants.java:684`): the confirmation
/// of a nomination (`:106`, `:150`).
pub const MSG_COLONY_SET: &str = "com.minecolonies.core.item.sign.registered";

/// `COM_MINECOLONIES_NEED_COLONY` (`:720`): a blank sign has nothing to announce
/// (`:175`, `:186`). Also the line `canPlace` sends when the colony it names is gone.
pub const MSG_NEED_COLONY: &str = "com.minecolonies.core.item.sign.needcolony";

/// `COM_MINECOLONIES_SIGN_NULL_COLONY` (`:692`): the clicked hut or sign has no colony
/// (`:72`, `:88`, `:122`, `:132`).
pub const MSG_NULL_COLONY: &str = "com.minecolonies.core.item.sign.nullcolony";

/// `COM_MINECOLONIES_SIGN_BAD_GATEHOUSE` (`:694`): a gate house below level 1 (`:78`).
pub const MSG_BAD_GATEHOUSE: &str = "com.minecolonies.core.item.sign.badgatehouse";

/// `COM_MINECOLONIES_SIGN_COLONY_NO_PERM` (`:702`): the rank has no `MANAGE_HUTS`
/// (`:94`, `:110`, `:138`, `:154`).
pub const MSG_NO_PERM: &str = "com.minecolonies.core.item.sign.noperm";

/// What the sign was clicked on, already sorted by the caller.
///
/// Java's test is `state.getBlock() == ModBlocks.blockHutGateHouse && entity instanceof
/// TileEntityColonyBuilding` (`:66`) — **two** conditions for the gate house branch, and
/// one for the sign branch (`entity instanceof TileEntityColonySign`, `:115`). The port
/// asks for the conclusion, not the two tests, because neither `Block` nor the entity
/// type is the item's business.
pub enum Clicked<'a> {
    /// A gate house hut: its block is the gate house block and its block entity is a
    /// colony building. `colony` is that entity's colony (`None` is Java's null, `:70`)
    /// and `level` its building's level (`None` when there is no building record, which
    /// Java's `getBuilding() != null` guard lets through, `:76`).
    Gatehouse {
        colony: Option<&'a Colony>,
        level: Option<i32>,
        at: Pos,
    },
    /// A colony sign block entity, with the colony its own `colony` key resolves to
    /// (`:119-124`). `None` is the `SIGN_NULL_COLONY` case.
    Sign { colony: Option<&'a Colony>, at: Pos },
    /// Anything else: the item places its block (`:161`).
    Other,
}

/// What the click does.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: place, nominate, connect, refuse
pub enum Answer {
    /// `super.useOn(ctx)` (`:161`): the block item's own placement, and then
    /// [`may_place`] decides whether the node is granted.
    Place,
    /// The two keys go on the stack (`:104-105`, `:148-149`).
    Registered { colony: i32, at: Pos },
    /// The stack already names another colony and the player may link them: the caller
    /// asks its connection manager, through [`connect`] (`:98`, `:142`).
    Connect { colony: i32, at: Pos },
    Refused(Refusal),
}

impl Answer {
    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Answer::Place => "scrolls.sign.place",
            Answer::Registered { .. } => "scrolls.sign.registered",
            Answer::Connect { .. } => "scrolls.sign.connect",
            Answer::Refused(refusal) => refusal.name(),
        }
    }
}

/// Why the click did nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the six refusals Java writes, and the one it delegates
pub enum Refusal {
    /// The stack names no colony, so there is nothing to announce (`:175`).
    NeedsColony { at: Pos },
    /// The stack names a colony that does not resolve in this dimension (`:86-90`,
    /// `:130-134`).
    UnknownColony { colony: i32 },
    /// The clicked building or sign has no colony (`:70-74`, `:121-124`).
    NoColonyThere { at: Pos },
    /// A gate house whose building is level 0 or below (`:76-80`): a hut that stands but
    /// is not built.
    GatehouseTooLow { at: Pos, level: i32 },
    /// The rank has no `MANAGE_HUTS` **on the colony the stack names** (`:92`, `:136`).
    /// Java's message names the clicked colony here (`:94`) — the wrong one; the
    /// caller has both and decides.
    NotMine { colony: i32 },
    /// The rank has no `MANAGE_HUTS` **on the clicked colony**, for a nomination
    /// (`:102-111`, `:146-155`).
    LacksPermission { colony: i32 },
    /// The connection manager's own refusal, carried unchanged: a pending path
    /// (`addNewConnectionNode`'s first guard), no gate in reach, a broken chain.
    Connection(ConnectionRefusal),
}

impl Refusal {
    /// A stable name. [`Refusal::Connection`] hands back the **manager's** name: one
    /// situation, one name, and the chain's refusals are its own (`PathPending`,
    /// `TooFar`, `ChainBroken`, …). Re-spelling the eleven would give one failure two
    /// names and a log could match only one.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NeedsColony { .. } => "scrolls.sign.needs_colony",
            Refusal::UnknownColony { .. } => "scrolls.sign.unknown_colony",
            Refusal::NoColonyThere { .. } => "scrolls.sign.no_colony_there",
            Refusal::GatehouseTooLow { .. } => "scrolls.sign.gatehouse_too_low",
            Refusal::NotMine { .. } => "scrolls.sign.not_mine",
            Refusal::LacksPermission { .. } => "scrolls.sign.lacks_permission",
            Refusal::Connection(inner) => inner.name(),
        }
    }

    /// The line the player is told, `None` for the one Java answers with a sound alone
    /// (`:189-198`: an error sound, no message).
    pub fn message(&self) -> Option<&'static str> {
        match self {
            Refusal::NeedsColony { .. } => Some(MSG_NEED_COLONY),
            Refusal::UnknownColony { .. } | Refusal::NoColonyThere { .. } => Some(MSG_NULL_COLONY),
            Refusal::GatehouseTooLow { .. } => Some(MSG_BAD_GATEHOUSE),
            Refusal::NotMine { .. } | Refusal::LacksPermission { .. } => Some(MSG_NO_PERM),
            Refusal::Connection(_) => None,
        }
    }
}

/// One shift-right-click: `useOn` (`ItemColonySign.java:57-162`), branch for branch.
///
/// `tag` is what the stack carries ([`tag::sign`]) and `source` is the colony it names,
/// **already resolved in the clicked dimension** — Java resolves it lazily inside the
/// connect branches (`:85`, `:129`) and the port takes it as an input so the lookup is
/// the caller's and one rule governs it.
///
/// Nothing is written: a nomination is [`Answer::Registered`] and the caller writes the
/// two keys with [`tag::write_sign`]; a link is [`Answer::Connect`] and the caller asks
/// [`connect`].
pub fn use_on(
    clicked: Clicked<'_>,
    tag: Option<SignTag>,
    source: Option<&Colony>,
    player: u128,
) -> Answer {
    match clicked {
        Clicked::Gatehouse { colony, level, at } => gatehouse(colony, level, at, tag, source, player),
        Clicked::Sign { colony, at } => sign(colony, at, tag, source, player),
        Clicked::Other => Answer::Place,
    }
}

/// `ItemColonySign.java:64-114`: the gate house branch, in Java's order — colony, level,
/// then connect-or-nominate.
fn gatehouse(
    colony: Option<&Colony>,
    level: Option<i32>,
    at: Pos,
    tag: Option<SignTag>,
    source: Option<&Colony>,
    player: u128,
) -> Answer {
    let Some(clicked) = colony else {
        return Answer::Refused(Refusal::NoColonyThere { at });
    };
    // `if (getBuilding() != null && getBuilding().getBuildingLevel() <= 0)` (`:76`): a
    // missing building record is not refused, a level of zero is.
    if let Some(level) = level {
        if level <= 0 {
            return Answer::Refused(Refusal::GatehouseTooLow { at, level });
        }
    }
    link_or_nominate(clicked, at, tag, source, player)
}

/// `ItemColonySign.java:115-158`: the sign branch. Java resolves the sign entity's own
/// colony first (`:119-124`) and then runs the same link-or-nominate.
fn sign(
    colony: Option<&Colony>,
    at: Pos,
    tag: Option<SignTag>,
    source: Option<&Colony>,
    player: u128,
) -> Answer {
    let Some(clicked) = colony else {
        return Answer::Refused(Refusal::NoColonyThere { at });
    };
    link_or_nominate(clicked, at, tag, source, player)
}

/// The half both branches share: `:83-111` and `:127-155`.
///
/// Three steps, and the asymmetry between them is Java's:
///
/// 1. the stack names **another** colony → resolve it (`UnknownColony`), ask
///    `MANAGE_HUTS` **on it** (`NotMine`), and answer a link;
/// 2. the stack names this colony, or names nothing → ask `MANAGE_HUTS` **on this one**
///    (`LacksPermission`) and answer a nomination;
/// 3. either way, a refusal writes nothing — which is why the two permissions are two
///    variants rather than one.
fn link_or_nominate(
    clicked: &Colony,
    at: Pos,
    tag: Option<SignTag>,
    source: Option<&Colony>,
    player: u128,
) -> Answer {
    if let Some(tag) = tag {
        if tag.colony != clicked.id {
            let Some(source) = source else {
                return Answer::Refused(Refusal::UnknownColony { colony: tag.colony });
            };
            if source.may(player, Action::ManageHuts).is_err() {
                return Answer::Refused(Refusal::NotMine { colony: source.id });
            }
            return Answer::Connect {
                colony: clicked.id,
                at,
            };
        }
    }
    if clicked.may(player, Action::ManageHuts).is_err() {
        return Answer::Refused(Refusal::LacksPermission { colony: clicked.id });
    }
    Answer::Registered {
        colony: clicked.id,
        at,
    }
}

/// Ask the **source** colony's connection manager for a path: `attemptEstablishConnection`
/// (`:98`, `:142`), which Java calls on `sourceColony.getConnectionManager()` — the
/// colony the stack names, never the clicked one.
///
/// `connections` must be that colony's: a [`Connections`] belongs to one colony, and the
/// path it starts leads to `colony`.
pub fn connect(at: Pos, colony: i32, connections: &mut Connections) -> Result<Plan, Refusal> {
    connections
        .attempt_connect(at, colony)
        .map_err(Refusal::Connection)
}

/// May the sign be placed here, and what path does that start? `canPlace`
/// (`ItemColonySign.java:164-202`).
///
/// **It writes.** `addNewConnectionNode` (`:189`) puts a pending node in the colony's
/// connection table; that is why this function takes `&mut Connections` and why the port
/// does not call it `can_place`. The three refusals, in Java's order:
///
/// 1. a blank stack (`:171-178`) → [`Refusal::NeedsColony`];
/// 2. a colony that does not resolve in this dimension (`:180-188`) → the same message,
///    a different refusal, because a [`Refusal::UnknownColony`] is repairable and a blank
///    stack is not;
/// 3. the connection manager says no → [`Refusal::Connection`], and Java plays an error
///    sound and refuses the placement (`:194-198`), which is the only way a sign is kept
///    out of the world.
///
/// Java's first step — `super.canPlace`, the block's own rules — is
/// [`crate::blocks::placement`]'s and is asked by the caller before this.
pub fn may_place(
    tag: Option<SignTag>,
    colony: Option<&Colony>,
    at: Pos,
    connections: &mut Connections,
) -> Result<Plan, Refusal> {
    let Some(tag) = tag else {
        return Err(Refusal::NeedsColony { at });
    };
    let Some(_) = colony else {
        return Err(Refusal::UnknownColony { colony: tag.colony });
    };
    connections
        .attempt_add_node(at)
        .map_err(Refusal::Connection)
}

/// The block entity the placement writes: `BlockColonySign.setPlacedBy` (`:91-109`).
///
/// ```java
/// final TileEntityColonySign tileEntityColonySign = (TileEntityColonySign) worldIn.getBlockEntity(pos);
/// final int colonyId = stackCompound.getInt(TAG_COLONY);
/// final IColony colony = IColonyManager.getInstance().getColonyByDimension(colonyId, worldIn.dimension());
/// tileEntityColonySign.setColonyAndAnchor(colony, stackCompound.contains(TAG_POS) ? BlockPosUtil.read(stackCompound, TAG_POS) : null);
/// ```
///
/// [`ColonySign::place`] **is** `setColonyAndAnchor` — colony, name, centre, anchor,
/// position — so this is a translation, not a rule. `tick_offset` is the panel's own
/// decorrelation (`TileEntityColonySign.java:89`), which the block entity takes from its
/// constructor and which nothing decides here.
pub fn placed(tag: SignTag, colony: &Colony, at: Pos, tick_offset: u8) -> ColonySign {
    let mut site = ColonySign::new(tick_offset);
    site.place(colony.id, &colony.name, colony.center, tag.anchor, at);
    site
}

/// The node a broken sign takes out of its colony: `BlockColonySign.onRemove`
/// (`:117-130`).
///
/// `crate::blocks::decoration::removes_connection_node` already names *which* block does
/// this; this is the call it defers to the wiring, and the severed neighbours it answers
/// are the manager's.
pub fn removed(at: Pos, connections: &mut Connections) -> Severed {
    connections.remove_node(at)
}

/// The block a sign item places, and the placement decision that goes with it.
///
/// `BlockItem.useOn` → `BlockItem.place` → the block's `canPlace`; for a colony sign the
/// block's own part is empty (no `canSurvive` override in `BlockColonySign`), so the
/// answer is [`crate::blocks::placement`] with [`PlacePath::Item`] — a facing, and a
/// `linked` that is false because a sign is not a colony block. `None` when the block
/// table does not know the name, which a test pins.
pub fn block() -> Option<&'static Block> {
    crate::blocks::block(BLOCK)
}

/// The placement of the sign block itself, once [`may_place`] has agreed.
///
/// Java has no such call: `BlockItem.place` does it. The port keeps it because the facing
/// a sign takes is its placer's yaw (`HorizontalDirectionalBlock.FACING`,
/// `BlockColonySign.java:141`), and that is a rule [`crate::blocks::placement`] already
/// owns.
pub fn placement(place: &Place<'_>) -> Option<Result<Placed, crate::blocks::Refusal>> {
    block().map(|block| crate::blocks::placement(block, place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::permissions::Rank;
    use mod_api::Compound;

    fn colony_at(id: i32, name: &str) -> Colony {
        Colony::new(id, name, "minecraft:overworld", [0, 64, 0], 1)
    }

    fn tagged(colony: i32, at: Pos) -> Option<SignTag> {
        Some(SignTag {
            colony,
            anchor: Some(at),
        })
    }

    fn empty_connections() -> Connections {
        Connections::new(3, "Auberge")
    }

    #[test]
    fn the_sign_stacks_like_a_block_and_its_block_is_the_one_the_table_knows() {
        assert_eq!(STACKSIZE, 64);
        let block = block().expect("the block table knows the colony sign");
        assert_eq!(block.name, "colonysign");
        assert_eq!(BLOCK, "colonysign");
        // `BlockPath::Item` refuses nothing, and a sign is the one block whose breaking
        // takes a connection node out (`blocks/decoration.rs`).
        assert!(crate::blocks::decoration::removes_connection_node(block));
    }

    #[test]
    fn a_blank_panel_cannot_be_placed_and_says_which_line() {
        let mut site = empty_connections();
        let refused = may_place(None, None, [4, 64, 4], &mut site);
        assert_eq!(refused, Err(Refusal::NeedsColony { at: [4, 64, 4] }));
        assert_eq!(
            Refusal::NeedsColony { at: [0, 0, 0] }.message(),
            Some(MSG_NEED_COLONY)
        );
    }

    #[test]
    fn a_panel_naming_a_colony_that_is_gone_is_refused_before_the_connections() {
        let mut site = empty_connections();
        let refused = may_place(tagged(9, [0, 64, 0]), None, [4, 64, 4], &mut site);
        assert_eq!(refused, Err(Refusal::UnknownColony { colony: 9 }));
        // Nothing was asked of the chain: the pending table is still empty.
        assert!(site.pending().is_empty());
    }

    #[test]
    fn a_panel_beside_a_gate_house_asks_the_chain_and_gets_a_path() {
        let village = colony_at(3, "Auberge");
        let mut site = empty_connections();
        // A gate house joins the chain, and **no** repair plan comes back: nothing was
        // waiting for a way home (`addNewGateHouse`, `:522-545`).
        assert!(site.add_gate_house([0, 64, 0]).is_none());
        let plan = may_place(tagged(3, [0, 64, 0]), Some(&village), [3, 64, 0], &mut site)
            .expect("three blocks from a gate is in reach");
        assert_eq!(plan.at, [3, 64, 0]);
        assert_eq!(plan.previous, [0, 64, 0], "the path starts at the gate");
        // And the pending node is really there: `canPlace` wrote.
        assert!(site.pending().contains_key(&[3, 64, 0]));
    }

    #[test]
    fn a_panel_with_no_gate_in_reach_carries_the_chains_own_refusal() {
        let village = colony_at(3, "Auberge");
        let mut site = empty_connections();
        let refused = may_place(tagged(3, [0, 64, 0]), Some(&village), [400, 64, 400], &mut site);
        let Err(Refusal::Connection(inner)) = refused else {
            panic!("a sign four hundred blocks from any gate is refused by the chain");
        };
        // One name per situation: the manager's, not a second spelling here.
        let named = Refusal::Connection(inner);
        assert_eq!(named.name(), "manager_04.connections.refusal.too_far");
        assert_eq!(named.message(), None, "Java answers a sound, no line");
    }

    #[test]
    fn a_gate_house_with_no_colony_is_named() {
        let answer = use_on(
            Clicked::Gatehouse { colony: None, level: Some(3), at: [0, 64, 0] },
            None,
            None,
            1,
        );
        assert_eq!(
            answer,
            Answer::Refused(Refusal::NoColonyThere { at: [0, 64, 0] })
        );
        assert_eq!(answer.name(), "scrolls.sign.no_colony_there");
    }

    #[test]
    fn a_gate_house_below_level_one_accepts_no_panel() {
        let village = colony_at(3, "Auberge");
        let answer = use_on(
            Clicked::Gatehouse { colony: Some(&village), level: Some(0), at: [0, 64, 0] },
            None,
            None,
            1,
        );
        assert_eq!(
            answer,
            Answer::Refused(Refusal::GatehouseTooLow { at: [0, 64, 0], level: 0 })
        );
        assert_eq!(
            Refusal::GatehouseTooLow { at: [0, 0, 0], level: 0 }.message(),
            Some(MSG_BAD_GATEHOUSE)
        );
        // A missing building record is let through, as Java's guard does (`:76`).
        let ok = use_on(
            Clicked::Gatehouse { colony: Some(&village), level: None, at: [0, 64, 0] },
            None,
            None,
            1,
        );
        assert_eq!(ok, Answer::Registered { colony: 3, at: [0, 64, 0] });
    }

    #[test]
    fn a_nomination_needs_manage_huts_on_the_clicked_colony() {
        let mut village = colony_at(3, "Auberge");
        village.members.set(2, Rank::Friend);
        // A friend has RightClickBlock but not ManageHuts (`own_bits`).
        let refused = use_on(
            Clicked::Sign { colony: Some(&village), at: [0, 64, 0] },
            None,
            None,
            2,
        );
        assert_eq!(refused, Answer::Refused(Refusal::LacksPermission { colony: 3 }));
        // An officer may.
        village.members.set(4, Rank::Officer);
        assert_eq!(
            use_on(
                Clicked::Sign { colony: Some(&village), at: [0, 64, 0] },
                None,
                None,
                4
            ),
            Answer::Registered { colony: 3, at: [0, 64, 0] }
        );
    }

    #[test]
    fn a_carrying_panel_naming_another_colony_asks_the_permission_on_that_one() {
        let mut here = colony_at(3, "Auberge");
        let there = colony_at(8, "Moulin");
        here.members.set(5, Rank::Officer);
        // The permission is asked on the colony the stack names (8), where player 5 is a
        // stranger — the officer rank in colony 3 does not help.
        let refused = use_on(
            Clicked::Sign { colony: Some(&here), at: [0, 64, 0] },
            tagged(8, [0, 64, 0]),
            Some(&there),
            5,
        );
        assert_eq!(refused, Answer::Refused(Refusal::NotMine { colony: 8 }));
        assert_eq!(
            Refusal::NotMine { colony: 8 }.message(),
            Some(MSG_NO_PERM),
            "Java sends the same line for both permissions (`:94`, `:110`)"
        );
    }

    #[test]
    fn a_carrying_panel_naming_another_colony_offers_to_link_them() {
        let mut here = colony_at(3, "Auberge");
        let mut there = colony_at(8, "Moulin");
        there.members.set(1, Rank::Owner);
        here.members.set(5, Rank::Officer);
        // Player 1 owns colony 8, which the stack names, so the link is allowed even
        // though colony 3 is not his.
        let answer = use_on(
            Clicked::Gatehouse { colony: Some(&here), level: Some(2), at: [7, 64, 7] },
            tagged(8, [0, 64, 0]),
            Some(&there),
            1,
        );
        assert_eq!(answer, Answer::Connect { colony: 3, at: [7, 64, 7] });
        assert_eq!(answer.name(), "scrolls.sign.connect");
    }

    #[test]
    fn a_carrying_panel_naming_a_colony_that_is_not_there_is_refused() {
        let here = colony_at(3, "Auberge");
        let answer = use_on(
            Clicked::Sign { colony: Some(&here), at: [0, 64, 0] },
            tagged(8, [0, 64, 0]),
            None,
            1,
        );
        assert_eq!(answer, Answer::Refused(Refusal::UnknownColony { colony: 8 }));
    }

    #[test]
    fn the_link_is_asked_of_the_managers_chain_and_answers_a_pending_path() {
        let mut site = empty_connections();
        site.add_gate_house([0, 64, 0]);
        // A sign already stands and has a way home: `addNewConnectionNode` then the walk
        // that writes the node (`resolve`), which is the chain's own workflow and not
        // this module's.
        let first = site.attempt_add_node([4, 64, 0]).expect("a node near the gate");
        let _ = site.resolve(first.at, true);
        assert!(site.nodes().contains_key(&[4, 64, 0]));
        // A carrying sign clicked two blocks from it now asks to connect the colonies.
        let plan = connect([2, 64, 0], 3, &mut site).expect("an open node in reach");
        // `PendingKind::ConnectColony` is what `attempt_connect` sets, and the colony it
        // leads to is the clicked one.
        assert_eq!(plan.target, 3);
        assert_eq!(plan.previous, [2, 64, 0]);
        assert!(site.pending().contains_key(&plan.at));
    }

    #[test]
    fn a_placement_writes_the_colony_the_anchor_and_the_distance() {
        let village = colony_at(3, "Auberge");
        let sign = placed(SignTag { colony: 3, anchor: None }, &village, [10, 64, 0], 0);
        assert_eq!(sign.colony(), Some(3));
        assert_eq!(sign.colony_name(), "Auberge");
        // No anchor on the stack: the colony's centre, `setColonyAndAnchor`'s null branch.
        assert_eq!(sign.anchor(), Some([0, 64, 0]));
        // Ten blocks east of the centre: distance ten, and the sign turns to face the
        // anchor — west, which the screen calls 180° (`rotation_towards`).
        assert_eq!(sign.distance(), 10);
        assert!((sign.rotation() - 180.0).abs() < 1e-3, "{}", sign.rotation());
    }

    #[test]
    fn a_placement_with_an_anchor_points_at_the_hut_not_the_centre() {
        let village = colony_at(3, "Auberge");
        let sign = placed(
            SignTag { colony: 3, anchor: Some([90, 64, 90]) },
            &village,
            [100, 64, 100],
            0,
        );
        assert_eq!(sign.anchor(), Some([90, 64, 90]));
        // The distance is still counted from the centre, and it is the **block**
        // distance: |(100, 100)| floored is 141, not the 100 of one axis.
        assert_eq!(sign.distance(), 141);
    }

    #[test]
    fn a_broken_panel_takes_its_node_out() {
        let mut site = empty_connections();
        assert!(site.add_gate_house([0, 64, 0]).is_none());
        let plan = may_place(
            tagged(3, [0, 64, 0]),
            Some(&colony_at(3, "Auberge")),
            [3, 64, 0],
            &mut site,
        )
        .expect("a node three blocks from the gate");
        assert!(site.pending().contains_key(&plan.at));
        let severed = removed(plan.at, &mut site);
        // A lone pending node had no neighbours, so nothing was unstitched — and the
        // entry is gone, which is the whole of `removeConnectionNode` for a pending sign.
        assert_eq!(severed, Severed::default());
        assert!(!site.pending().contains_key(&[3, 64, 0]));
    }

    #[test]
    fn the_keys_this_module_writes_are_the_two_the_tag_module_reads() {
        let data = {
            let mut data = Compound::new();
            tag::write_sign(&mut data, 3, [1, 64, 1]);
            data
        };
        assert_eq!(
            tag::sign(&data),
            Some(SignTag { colony: 3, anchor: Some([1, 64, 1]) })
        );
        assert_eq!(tag::TAG_COLONY, "colony");
        assert_eq!(tag::TAG_POS, "pos");
    }
}
