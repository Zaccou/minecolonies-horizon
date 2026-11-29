//! **The first path in this port that runs from one end to the other**: a player
//! places the town hall, and a colony exists — or the block goes back out of the
//! world and the player is told which rule said no.
//!
//! Java reference: `core/network/messages/server/CreateColonyMessage.java:104-201`
//! (the method a town hall placement runs on the server),
//! `core/colony/ColonyManager.java:91-120` (`createColony`, the order of the
//! writes) and `core/blocks/huts/BlockHutTownHall.java:157-160` (the block this
//! path answers for). Every rule it applies is already written in
//! `crate::founding`, `crate::colony` and `crate::manager`; **nothing here is a
//! new rule**, except the five listed below, each named as this port's.
//!
//! | File | Question |
//! | --- | --- |
//! | `world` | what the hook is told, and the five things it may write |
//! | `place` | the decision, in Java's order, and the effects it costs |
//! | `messages` | what the player reads, Java's keys and this port's |
//! | `hook` | the placement notice: recognise, read the store, apply |
//! | `MANQUANT.md` | what the SDK does not have, and what the orchestrator must declare |
//!
//! # The shape of a refusal
//!
//! [`place`] returns a [`Placement`] whose `founded` field is `None` on every
//! refusal — the type, not a discipline. [`apply`] therefore *cannot* register a
//! colony a refused founding did not create, and the only effect a refusal
//! carries is [`Effect::Break`]. It is held by the test
//! `a_refused_founding_breaks_the_block_and_leaves_no_colony_behind_it`, which
//! runs the whole path against a store that already holds a colony and checks the
//! store afterwards.
//!
//! # The five rules of this port, and why each one exists
//!
//! 1. **A refusal breaks the block.** Java returns and leaves the town hall
//!    standing (`CreateColonyMessage.java:148-173`), so the player breaks it by
//!    hand. The port has no screen to explain what a standing, colony-less town
//!    hall is, so it takes the block back and says why instead.
//! 2. **No spawn, no founding.** `world.getSharedSpawnPos()` always answers; the
//!    SDK's `level_respawn_data` answers `None` before the world has chosen one
//!    (`crates/horizon-mod-vocab/src/host/levels.rs:640-645`), and a distance
//!    measured from a guessed origin is worse than a refusal.
//! 3. **No player name, no founding.** The default name is `"%s's Colony"`
//!    (`manual_en_us.json:547`); with no name the colony would be called
//!    `'s Colony`, so the port refuses rather than name it that.
//! 4. **An unreadable store, no founding.** A manager compound the port cannot
//!    read is refused (`manager::LoadRefusal`) instead of being overwritten by a
//!    founding that would claim the same chunks again.
//! 5. **The manager is anchored on the town hall.** There is no world-level
//!    store in the SDK: what a colony writes is a block entity's compound
//!    (`crate::wiring`, *Where a colony lives*). A founding therefore reads the
//!    colonies it must reckon with from the town hall it is asked about, which is
//!    empty on a fresh placement. **The consequence is real**: a second colony
//!    elsewhere in the world is invisible to this hook, so the distance rules only
//!    bite against colonies saved on the same town hall. `MANQUANT.md` says what
//!    is missing; when it exists, only `hook::store_at` changes.
//!
//! # What the orchestrator declares, once, in `src/lib.rs::register`
//!
//! ```ignore
//! let kind = registrar.block_entity_type(hut::TYPE_ID)
//!     .blocks(&[hut::BLOCK_ID, wire_founding::TOWN_HALL_BLOCK])
//!     .build();
//! let item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK).expect("the block's item");
//! registrar.item_part(item, wire_founding::Placed);
//! ```
//!
//! and nothing in the `Hooks` list: the Part carries the hook, so `lib.rs` gains
//! two statements in `register` and no method.
//!
//! The block entity declaration is not optional: `founding::found` refuses
//! `NoTownHall` when the cell holds no block entity
//! (`CreateColonyMessage.java:118-126`), so a town hall outside the type's
//! `.blocks([...])` can never found anything.

use crate::founding;
use crate::manager;

mod hook;
mod messages;
mod place;
mod world;

pub use hook::{on_block_placed, on_block_placed_with, Placed};
pub use messages::{key, Msg};
pub use place::{apply, place, place_with, Applied, Effect, Line, Placement};
pub use world::{Facts, Store, Writes};

/// The block a colony is founded from, by full registry name: Java's
/// `getHutName()` (`core/blocks/huts/BlockHutTownHall.java:157-160`) under the
/// mod's namespace (`Constants.MOD_ID`), which is the id
/// `data/minecolonies/horizon/block/blockhuttownhall.json` declares.
///
/// **A block has a block item of its own unless its content says otherwise**
/// (`crates/horizon-mod-vocab/src/content/content_declarations.rs:297`), and the
/// item's id is the block's (`:177`) — which is why there is one constant here and
/// not two.
pub const TOWN_HALL_BLOCK: &str = "minecolonies:blockhuttownhall";

/// **Port key.** Where the manager's compound sits inside the town hall's block
/// entity: `manager::persist::write`'s output, merged under this key, beside the
/// hut's own keys and `crate::wiring`'s `colonyRecord`. Java keeps it in
/// `minecolonies/colonies.dat` (`ColonyManagerConstants.java:25-37`), which a
/// wasm mod cannot write — see the module doc, rule 5.
pub const KEY_STORE: &str = "colonyStore";

/// The dimension whose manager part carries the claims
/// (`IColonyManagerCapability.java:188-193`), which `manager::persist::read`
/// asks for as its `overworld` flag.
pub const OVERWORLD: &str = "minecraft:overworld";

/// Why a placement did not found a colony: `founding`'s own refusals, plus the
/// three questions the hook asks before a founding can even be tried.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// One of `founding`'s rules said no; the variant is that module's, verbatim.
    Founding(founding::Refusal),
    /// The world has not chosen a spawn, so neither spawn distance can be
    /// measured. **A rule of this port** (module doc, rule 2).
    NoSpawn { at: [i32; 3] },
    /// The host could not name the placing player, so `"%s's Colony"` has nothing
    /// to fill. **A rule of this port** (module doc, rule 3).
    NoPlayerName { player: u128 },
    /// The manager's compound at that block could not be read, and the port does
    /// not found a colony on top of a save it does not understand. **A rule of
    /// this port** (module doc, rule 4).
    StoreUnreadable { refusal: manager::LoadRefusal },
}

impl Refusal {
    /// A stable name for logs and tests. [`Self::Founding`] answers with the
    /// founding rule's own name, so a log line can be searched for either.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Founding(inner) => inner.name(),
            Self::NoSpawn { .. } => "wire_founding.refusal.no_spawn",
            Self::NoPlayerName { .. } => "wire_founding.refusal.no_player_name",
            Self::StoreUnreadable { .. } => "wire_founding.refusal.store_unreadable",
        }
    }
}

impl std::fmt::Display for Refusal {
    /// The name, and for the two variants that wrap another refusal the reason
    /// it carries: two different reads of a save share `StoreUnreadable`, and a
    /// line that hid which one would be unreadable.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Founding(inner) => write!(f, "{inner}"),
            Self::StoreUnreadable { refusal } => {
                write!(f, "{}: {refusal}", self.name())
            }
            _ => f.write_str(self.name()),
        }
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrapped_founding_refusal_answers_with_the_rule_that_fired() {
        let wrapped = Refusal::Founding(founding::Refusal::AlreadyOwns { id: 3 });
        assert_eq!(wrapped.name(), "founding.refusal.already_owns");
        assert_eq!(wrapped.to_string(), "founding.refusal.already_owns");
    }

    #[test]
    fn the_port_s_own_refusals_are_named_and_none_of_them_collides_with_founding_s() {
        let mine = [
            Refusal::NoSpawn { at: [1, 2, 3] },
            Refusal::NoPlayerName { player: 7 },
            Refusal::StoreUnreadable {
                refusal: manager::LoadRefusal::NoManagerPart,
            },
        ];
        for refusal in &mine {
            assert!(refusal.name().starts_with("wire_founding.refusal."));
            assert!(refusal.to_string().starts_with(refusal.name()));
            assert!(!refusal.name().starts_with("founding."), "not one of founding's");
        }
        // And the one that wraps another refusal carries the reason in its line.
        let unreadable = Refusal::StoreUnreadable {
            refusal: manager::LoadRefusal::ColoniesNotList,
        };
        assert_eq!(
            unreadable.to_string(),
            "wire_founding.refusal.store_unreadable: manager.load.colonies_not_list"
        );
    }

    #[test]
    fn the_town_hall_block_and_the_town_hall_kind_are_two_names_by_design() {
        // The **block**, which is what a player places: `blockhuttownhall`
        // (`data/minecolonies/horizon/block/blockhuttownhall.json`;
        // `TranslationConstants.java:448-449`, the `block.blockhuttownhall.*` keys,
        // and `BlueprintMapping.java:68`, which files those blueprints under
        // `townhall`, not under the block's name).
        assert_eq!(TOWN_HALL_BLOCK, "minecolonies:blockhuttownhall");

        // The **building kind**, which is what a colony stores:
        // `ModBuildings.java:37`, `TOWNHALL_ID = "townhall"`.
        assert_eq!(crate::building::Kind::TownHall.path(), "minecolonies:townhall");

        // Two names, and both are right where they are: the block is the thing a
        // player puts down, the kind is the `type` a building record carries. A
        // port that used one for the other would break a save.
        assert_ne!(TOWN_HALL_BLOCK, crate::building::Kind::TownHall.path());
        assert_ne!(
            TOWN_HALL_BLOCK,
            crate::hut::BLOCK_ID,
            "the builder's hut is a third name, and finding that out here is cheaper than in a save"
        );
    }
}
