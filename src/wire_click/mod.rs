//! The click on a hut, carried all the way to its screen: which window opens,
//! what every pane of it holds, and which of its buttons may fire.
//!
//! **The hook is `right_click_block`** (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:5-20`,
//! both sides, before the block's use and the item's). It is already claimed in
//! `src/lib.rs` by `menu::right_click_block` for the one line a click can say;
//! [`open`] is the same read one layer down and answers a [`Click`], which is
//! everything a window needs. Hooking it in is one line of that file, outside
//! this module's folder — say it here and in `MANQUANT.md` §1 rather than do it.
//!
//! **Java's order is three layers, and none is re-decided here:** the block's own
//! `use` rule (`crate::blocks`, which is `AbstractColonyBlock.java:174-231`), the
//! building's window (`IBuildingView.getWindow()`, `:157`, in table form at
//! [`crate::ui::table::main_screen`], read from the colony's record and not from
//! the block), then the window's content ([`fields`] and [`actions`]). A pane this
//! port cannot answer is a [`fields::Gap`], never a made-up value.
//!
//! **Nothing here draws and nothing here writes**: no `merge_data`, no message,
//! and a test holds that the harness log has no write in it.
//!
//! **A hut with no colony is a case, not a crash.** A town hall placed and not
//! yet founded has no record; [`Click::NoColony`] names the kind and the screen
//! the hut would open once it belongs to one, and touches nothing. The case is
//! reachable on a fresh world because **nothing in this slice writes the
//! hut→colony link** (`src/wire_founding/` is empty, `MANQUANT.md` §6).
//!
//! **One conversion the SDK forces.** A `BlockKey` has no public reverse
//! (`crates/horizon-mod-vocab/src/block/types.rs:6-8`), so the clicked block is
//! found by asking the host for each of the 86 paths, stopping at the first
//! match — up to 86 registry lookups, once, per click.

pub mod actions;
pub mod fields;

use crate::blocks::{self, Block};
use crate::colony::permissions::Rank;
use crate::colony::{Building as Record, Colony};
use crate::hut::{self, State};
use crate::ui::{self, Screen};
use crate::wiring;
use mod_api::{Hand, HostSide, RightClickBlockEvent, ServerHost};

pub use actions::{Availability, Offered, offer};
pub use fields::{Gap, Rendered, Shown, render};

/// Why a click on a hut asked for nothing: the four ways the event is not this
/// port's to answer, plus the one where the world has no answer at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own closed set
pub enum Ignore {
    /// The hook fires on the clicking client too
    /// (`hooks/right_click_block.rs:7-8`); the read is the server's, and the
    /// client half answers `Continue` (`src/menu.rs`).
    ClientSide,
    /// A held stack means the item gets the click first, as in vanilla — the
    /// same guard `src/menu.rs` makes, with the same reason.
    HeldStack,
    NoPlayer,
    /// The player's level, which a stale player no longer answers.
    NoLevel,
    /// No block at the position the click names.
    NoBlock,
    /// A hut the engine gives no block entity — no saved compound, nothing to
    /// read.
    NoBlockEntity,
}

/// A hut the click found, before any colony is read: where it stands, the block
/// that was clicked, the kind that block stands for, and the state its compound
/// holds.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own value, and `blocks::Block` has no `Eq`
pub struct HutClick {
    pub at: [i32; 3],
    pub block: &'static Block,
    /// The kind the **block** names. The window comes from the colony's record
    /// ([`Open::kind`]); the two agree unless a save is broken, and a test holds
    /// which side wins.
    pub kind: crate::building::Kind,
    pub state: State,
}

/// A hut's screen, answered: the window, every pane, every button.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own value
pub struct Open {
    pub hut: HutClick,
    /// The colony, read through the hut's link (`crate::wiring::colony_of`).
    pub colony: Colony,
    /// Where that colony's record stands — the position the link points at.
    pub main: [i32; 3],
    /// The colony's own record of this building, which is what Java's window
    /// reads: `AbstractBuildingMainWindow.java:171-176` for the title,
    /// `:100-103` for the container.
    pub record: Record,
    /// The kind the record names, and the screen is its — **not** the block's.
    pub kind: crate::building::Kind,
    pub screen: &'static Screen,
    pub fields: Vec<Rendered>,
    pub actions: Vec<Offered>,
}

impl Open {
    /// The button with this XML id, with its state now.
    pub fn action(&self, id: &str) -> Option<&Offered> {
        self.actions.iter().find(|offered| offered.action.id == id)
    }

    /// The pane with this id, and what it holds — the first one, since the title
    /// is two writes on one pane (`crate::ui::Screen::field`).
    pub fn field(&self, id: &str) -> Option<&Rendered> {
        self.fields.iter().find(|rendered| rendered.field.id == id)
    }
}

/// What one click answers.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own answer set, closed on purpose
pub enum Click {
    /// Not this port's to answer, with the reason.
    Ignored(Ignore),
    /// No block of the port's 86 has this key: vanilla, or another mod's block.
    UnknownBlock,
    /// One of the 86 that stands for no building — a field, a citizen, a
    /// decoration. The name is the block's, so a log line can say which.
    NotABuilding { block: &'static str },
    /// The hut belongs to no colony: a town hall placed and not founded. Says
    /// which screen the hut would open once it does, and writes nothing.
    NoColony {
        hut: HutClick,
        would_open: Result<&'static Screen, ui::Refusal>,
    },
    /// The hut names a colony whose record cannot be read back: the main
    /// building is gone, or what stands there holds no record.
    ColonyGone { hut: HutClick, colony: i32 },
    /// The colony exists and does not list a building at this position: the
    /// record and the world disagree, and guessing a level here would invent one.
    Unlisted { hut: HutClick, colony: i32 },
    /// The block's own rule refused, with its named reason
    /// ([`crate::blocks::Refusal`]).
    Refused {
        hut: HutClick,
        refusal: blocks::Refusal,
    },
    /// Java opens a window this table does not carry — the hall's overview, the
    /// gate house's connection module, the stash's inventory — or lets the
    /// engine's own use run. The answer is carried whole, not summarised.
    NoScreen {
        hut: HutClick,
        answer: blocks::Answer,
    },
    /// The kind's screen is refused by the table itself (the town hall, the post
    /// box: `crate::ui::Refusal::NotAHutScreen`).
    NoScreenFor {
        hut: HutClick,
        refusal: ui::Refusal,
    },
    Open(Box<Open>),
}

impl Click {
    /// The hut, whenever the click found one.
    pub fn hut(&self) -> Option<&HutClick> {
        match self {
            Click::NoColony { hut, .. }
            | Click::ColonyGone { hut, .. }
            | Click::Unlisted { hut, .. }
            | Click::Refused { hut, .. }
            | Click::NoScreen { hut, .. }
            | Click::NoScreenFor { hut, .. } => Some(hut),
            Click::Open(open) => Some(&open.hut),
            Click::Ignored(_) | Click::UnknownBlock | Click::NotABuilding { .. } => None,
        }
    }

    /// The screen, when everything answered.
    pub fn opened(&self) -> Option<&Open> {
        match self {
            Click::Open(open) => Some(&**open),
            _ => None,
        }
    }
}

/// The click, on the side that can read a world.
///
/// The client half answers [`Ignore::ClientSide`] and makes **no host call**:
/// Java's `use` runs on the client only to open a screen
/// (`AbstractColonyBlock.java:185`), and this port has no client yet.
pub fn open(host: HostSide<'_>, event: &RightClickBlockEvent<'_>) -> Click {
    match host {
        HostSide::Server(host) => read(host, event),
        HostSide::Client(_) => Click::Ignored(Ignore::ClientSide),
    }
}

/// The server half of [`open`]: the read, in the order a refusal can happen.
fn read(host: &mut dyn ServerHost, event: &RightClickBlockEvent<'_>) -> Click {
    // `src/menu.rs`: only an empty hand is this port's to answer, because a held
    // stack means the item gets the click first, as in vanilla.
    if event.click.stack.is_some() {
        return Click::Ignored(Ignore::HeldStack);
    }
    let Some(player) = host.players().acting_player() else {
        return Click::Ignored(Ignore::NoPlayer);
    };
    let Some(level) = player.level(&*host) else {
        return Click::Ignored(Ignore::NoLevel);
    };
    let Some(standing) = level.block(&*host, event.click.pos) else {
        return Click::Ignored(Ignore::NoBlock);
    };
    let mut found: Option<&'static Block> = None;
    for block in blocks::all() {
        if host.block_key(&block.path()) == Some(standing) {
            found = Some(block);
            break;
        }
    }
    let Some(block) = found else {
        return Click::UnknownBlock;
    };
    let Some(block_kind) = block.building else {
        return Click::NotABuilding { block: block.name };
    };
    let Some(entity) = host.block_entity(level, event.click.pos) else {
        return Click::Ignored(Ignore::NoBlockEntity);
    };
    let Some(data) = entity.data(&*host) else {
        return Click::Ignored(Ignore::NoBlockEntity);
    };
    // The hut's own compound: the level it was placed with and the head count it
    // mirrors (`src/hut.rs`). The colony's record, when there is one, is what the
    // window reads instead — see `open.record`.
    let state = hut::state_of(&data);
    let colony = wiring::colony_of(&*host, level, &state);
    let record = colony
        .as_ref()
        .and_then(|(colony, _)| colony.building_at(event.click.pos))
        .cloned();
    let hut = HutClick {
        at: event.click.pos,
        block,
        kind: block_kind,
        state,
    };
    let would_open = || ui::main_screen(block_kind);
    // A colony that does not list the position it is reached from is **this
    // port's** state, not Java's: `RegisteredStructureManager` cannot lose a
    // building it has (`:556-619`). It is named here, before the block's rule
    // reads a level that would be invented.
    if let (Some((colony, _)), None) = (&colony, &record) {
        return Click::Unlisted {
            hut,
            colony: colony.id,
        };
    }
    let rank = colony
        .as_ref()
        .map(|(colony, _)| colony.members.rank_of(player.uuid()))
        .unwrap_or(Rank::Neutral);
    // Java's `use`, from the block's own rule. Three of these facts have no store
    // in this port and are set to the value that keeps the rule honest: there is
    // no claim map (`chunk_owned` follows the record), no deactivation flag, and
    // no field-scoping here. `building` is true because the block entity is
    // there — Java's `getBuilding()` has run at placement and this port has no
    // such write (`MANQUANT.md` §2, §6).
    let facts = blocks::Facts {
        off_hand: event.click.hand != Hand::Main,
        sneaking: false,
        building: true,
        building_has_colony: colony.is_some(),
        chunk_owned: colony.is_some(),
        claiming_building_here: false,
        deactivated: false,
        rank,
        block_entity: true,
        held: blocks::Held::Nothing,
        lantern: false,
        colony_covers: colony.is_some(),
    };
    match blocks::click(block, &facts) {
        // `colony_click` answers `NoColony` when the building knows none
        // (`AbstractColonyBlock.java:216-220`). Two very different worlds reach
        // it, and the hut's own link is what tells them apart.
        blocks::Answer::Refused(blocks::Refusal::NoColony) => match hut.state.colony {
            Some(colony) => Click::ColonyGone { hut, colony },
            None => Click::NoColony {
                hut,
                would_open: would_open(),
            },
        },
        blocks::Answer::Refused(refusal) => Click::Refused { hut, refusal },
        // The town hall asks the server for the colony's info instead of opening
        // a window when it does not know one (`BlockHutTownHall.java:206-211`):
        // on a fresh world that is the founding case, not a refusal.
        blocks::Answer::Ask(_) if hut.state.colony.is_none() => Click::NoColony {
            hut,
            would_open: would_open(),
        },
        blocks::Answer::Open {
            window: blocks::Window::Hut,
            ..
        } => {
            let (Some((colony, main)), Some(record)) = (colony, record) else {
                // Unreachable: a `Window::Hut` answer needs the colony in
                // `NoColony`'s branch, and the record was checked above.
                return Click::NoColony {
                    hut,
                    would_open: would_open(),
                };
            };
            // The window is the **building's**, never the block's
            // (`IBuildingView.getWindow()`, `:157`).
            let kind = match blocks::kind_of(&record.kind) {
                Ok(kind) => kind,
                Err(refusal) => return Click::Refused { hut, refusal },
            };
            let screen = match ui::main_screen(kind) {
                Ok(screen) => screen,
                Err(refusal) => return Click::NoScreenFor { hut, refusal },
            };
            let fields = fields::render(screen, &hut, &record, kind);
            let actions = actions::offer(screen, &hut, &record, &colony);
            Click::Open(Box::new(Open {
                hut,
                colony,
                main,
                record,
                kind,
                screen,
                fields,
                actions,
            }))
        }
        answer => Click::NoScreen { hut, answer },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::Kind;
    use crate::colony::Colony;
    use crate::harness::{Call, Scenario, PLAYER_ENTITY};
    use crate::ui::screen::HUT_BUILDER_ID;
    use crate::wiring::KEY_RECORD;
    use mod_api::__private::built;
    use mod_api::{
        BlockClick, BlockHit, Compound, InteractionResult, ItemStack, LevelDimension, LogicalSide,
        Tag, TriState,
    };

    const OWNER: u128 = 7;
    const STRANGER: u128 = 9;
    const COLONY: i32 = 7;
    const MAIN: [i32; 3] = [10, 64, 10];
    const HUT: [i32; 3] = [4, 64, -2];

    /// A hut at [`HUT`] standing for `block`, and nothing else.
    fn world(block: &str) -> Scenario {
        let mut world = Scenario::place(HUT, "north").with_player(OWNER);
        world.host.level.put_block(HUT, block, Some("north"));
        world
    }

    /// The same, with the hut's link pointing at a colony record at [`MAIN`].
    /// `kind` is the record's type, which `colony::Building` stores either as a
    /// building path or as a block path (`crate::blocks::kind_of` reads both).
    fn linked(block: &str, kind: &str, level: i32) -> Scenario {
        let mut world = world(block);
        let mut colony = Colony::new(COLONY, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony.buildings.push(Record::new(kind, HUT, level));
        world.host.level.put_block(MAIN, hut::BLOCK_ID, None);
        world.host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]),
        );
        assert!(world.host.level.merge_at(HUT, hut::with_colony(COLONY, MAIN)));
        world
    }

    /// The click, built the way the engine builds it — through
    /// `__private::built::BlockClick`, whose fields are the game's own
    /// (`crates/horizon-mod-vocab/src/built.rs:194-224`), because the API's
    /// `BlockClick` is `#[non_exhaustive]` and has no mod constructor.
    fn click(world: &mut Scenario, at: [i32; 3], stack: Option<&ItemStack>) -> Click {
        let built = built::BlockClick {
            side: LogicalSide::Server,
            dimension: LevelDimension::Overworld,
            pos: at,
            hit: BlockHit::new(centre(at), [0, 1, 0], false),
            hand: Hand::Main,
            stack,
            player: OWNER,
            player_entity_id: PLAYER_ENTITY as i32,
        };
        let click = BlockClick::from(built);
        let mut use_block = TriState::Default;
        let mut use_item = TriState::Default;
        let mut cancellation_result = InteractionResult::default();
        let event = RightClickBlockEvent {
            click: &click,
            use_block: &mut use_block,
            use_item: &mut use_item,
            cancellation_result: &mut cancellation_result,
            cancelled: false,
        };
        open(HostSide::Server(&mut world.host), &event)
    }

    fn centre(pos: [i32; 3]) -> [f64; 3] {
        [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]),
            f64::from(pos[2]) + 0.5,
        ]
    }

    #[test]
    fn a_hut_with_no_colony_names_the_screen_it_would_open_and_writes_nothing() {
        let mut world = world("minecolonies:blockhutbuilder");
        let Click::NoColony { hut, would_open } = click(&mut world, HUT, None) else {
            panic!("a hut with no link is not a refusal");
        };
        assert_eq!(hut.kind, Kind::Builder);
        assert_eq!(
            would_open.map(|screen| screen.id),
            Ok(HUT_BUILDER_ID),
            "the builder's hut has a screen waiting for it"
        );
        // "Ne casse rien": no write, no message, not one merge.
        let written: Vec<&'static str> = world
            .host
            .tags()
            .into_iter()
            .filter(|tag| matches!(*tag, "block_entity_merge_data" | "feedback" | "action_bar"))
            .collect();
        assert!(written.is_empty(), "the click wrote {written:?}");
    }

    #[test]
    fn a_fresh_town_hall_is_the_same_case_and_not_a_refusal() {
        // `BlockHutTownHall.use` asks the server for the colony's info instead of
        // opening a window (`:206-211`), and with no colony that is the founding
        // case.
        let mut world = world("minecolonies:blockhuttownhall");
        let Click::NoColony { hut, would_open } = click(&mut world, HUT, None) else {
            panic!("a hall with no colony is not refused");
        };
        assert_eq!(hut.kind, Kind::TownHall);
        assert_eq!(
            would_open,
            Err(ui::Refusal::NotAHutScreen { hut: Kind::TownHall }),
            "and once founded it still has no hut screen of this table"
        );
    }

    #[test]
    fn a_hut_whose_record_is_gone_names_the_colony_it_still_points_at() {
        let mut world = Scenario::place(HUT, "north").with_player(OWNER);
        assert!(world
            .host
            .level
            .merge_at(HUT, hut::with_colony(COLONY, MAIN)));
        assert_eq!(
            click(&mut world, HUT, None),
            Click::ColonyGone {
                hut: HutClick {
                    at: HUT,
                    block: blocks::block_of(Kind::Builder).expect("the builder's block"),
                    kind: Kind::Builder,
                    state: world.state(),
                },
                colony: COLONY,
            }
        );
    }

    #[test]
    fn a_linked_builder_hut_opens_the_builders_screen_with_its_panes_and_buttons() {
        let mut world = linked("minecolonies:blockhutbuilder", "minecolonies:builder", 1);
        let Click::Open(open) = click(&mut world, HUT, None) else {
            panic!("a linked hut answers its screen");
        };
        assert_eq!(open.screen.id, HUT_BUILDER_ID);
        assert_eq!(open.kind, Kind::Builder);
        assert_eq!(open.hut.kind, Kind::Builder);
        assert_eq!(open.colony.id, COLONY);
        assert_eq!(open.main, MAIN);
        assert_eq!(open.record.level, 1);
        assert_eq!(
            open.fields.len(),
            open.screen.fields.len(),
            "one rendered pane per declared pane"
        );
        assert_eq!(open.actions.len(), open.screen.actions.len());
        assert!(open.action("hire").is_some_and(Offered::may));
        assert_eq!(
            open.field("name").and_then(|rendered| rendered.shown.clone().ok()),
            Some(Shown::NameKey(
                "com.minecolonies.building.builder".to_owned()
            ))
        );
    }

    #[test]
    fn a_hut_the_record_does_not_list_is_named_rather_than_guessed() {
        let mut world = linked("minecolonies:blockhutbuilder", "minecolonies:builder", 1);
        // The record at MAIN lists nothing at HUT.
        let mut colony = Colony::new(COLONY, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony.buildings.clear();
        world.host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]),
        );
        match click(&mut world, HUT, None) {
            Click::Unlisted { colony, hut } => {
                assert_eq!(colony, COLONY);
                assert_eq!(hut.at, HUT);
            }
            other => panic!("an unlisted hut is its own answer: {other:?}"),
        }
    }

    #[test]
    fn a_stranger_is_refused_by_the_colonys_own_rule() {
        let mut world = linked("minecolonies:blockhutbuilder", "minecolonies:builder", 1);
        world.host.join(STRANGER);
        let Click::Refused { refusal, .. } = click(&mut world, HUT, None) else {
            panic!("a stranger may read no hut");
        };
        assert_eq!(
            refusal,
            blocks::Refusal::LacksAccess {
                rank: Rank::Neutral
            },
            "AbstractColonyBlock.java:222-226, `ACCESS_HUTS`"
        );
        assert_eq!(refusal.name(), "blocks.refusal.lacks_access_huts");
    }

    #[test]
    fn a_block_that_is_not_a_building_of_the_port_is_named_and_another_mods_is_not() {
        // A field is a hut block in Java (`BlockHutField`) and no building at all:
        // `blocks::Block::building` is `None` for it, so its name is the answer.
        let mut field = world("minecolonies:blockhutfield");
        assert_eq!(
            click(&mut field, HUT, None),
            Click::NotABuilding {
                block: "blockhutfield"
            }
        );
        // A block outside the port's 86 has no name to give.
        let mut stone = world("minecraft:stone");
        assert_eq!(click(&mut stone, HUT, None), Click::UnknownBlock);
    }

    #[test]
    fn a_click_with_no_player_reads_no_hut() {
        let mut world = Scenario::place(HUT, "north");
        assert_eq!(
            click(&mut world, HUT, None),
            Click::Ignored(Ignore::NoPlayer)
        );
        assert_eq!(world.host.tags(), ["acting_player"]);
    }

    #[test]
    fn a_held_stack_leaves_the_click_to_the_item() {
        let mut world = world("minecolonies:blockhutbuilder");
        // The harness has no item registry, but the token constructor is the
        // game's own (`parts/installation_tokens/item_key.rs`), so a stack can be
        // built where a `BlockKey` already can.
        let item = mod_api::__private::parts_installation::item_key(7);
        let stack = ItemStack::of(item);
        assert_eq!(
            click(&mut world, HUT, Some(&stack)),
            Click::Ignored(Ignore::HeldStack)
        );
        assert!(world.host.tags().is_empty(), "nothing was read at all");
    }

    #[test]
    fn the_record_decides_the_screen_and_the_block_only_says_what_was_clicked() {
        // The block is a builder's hut; the colony's record says it is a farmer's.
        // Java asks the building (`IBuildingView.getWindow()`), so the worker
        // screen wins, and both kinds stay readable.
        let mut world = linked("minecolonies:blockhutbuilder", "minecolonies:farmer", 1);
        let Click::Open(open) = click(&mut world, HUT, None) else {
            panic!("a linked hut answers its screen");
        };
        assert_eq!(open.hut.kind, Kind::Builder);
        assert_eq!(open.kind, Kind::Farmer);
        assert_eq!(open.screen.id, crate::ui::screen::HUT_WORKER_ID);
    }

    #[test]
    fn a_hut_block_with_no_saved_compound_is_ignored() {
        let mut world = world("minecolonies:blockhutbuilder");
        world.host.level.put_data(HUT, Compound::new());
        // An empty compound is still a compound: the hut reads its defaults.
        let Click::NoColony { hut, .. } = click(&mut world, HUT, None) else {
            panic!("an empty compound still reads");
        };
        assert_eq!(hut.state.level, hut::LEVEL_MIN);
        assert_eq!(hut.state.colony, None);
    }

    #[test]
    fn the_click_reads_and_never_writes_on_a_linked_hut() {
        let mut world = linked("minecolonies:blockhutbuilder", "minecolonies:builder", 1);
        let before = world.data();
        assert!(click(&mut world, HUT, None).opened().is_some());
        assert_eq!(world.data(), before, "the compound is untouched");
        let writes: Vec<Call> = world
            .host
            .calls()
            .into_iter()
            .filter(|call| matches!(call, Call::Merge { .. } | Call::Feedback(_) | Call::ActionBar(_)))
            .collect();
        assert!(writes.is_empty(), "{writes:?}");
    }
}
