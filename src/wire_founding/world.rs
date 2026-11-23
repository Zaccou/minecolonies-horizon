//! What the hook reads, and what it writes: the two boundaries of the path.
//!
//! **No rule lives here.** [`Facts`] is the eight things a founding is told, and
//! [`Writes`] is the five things the world can be asked to do about it; the rules
//! are `founding`'s and the order is [`super::place`]'s. Splitting them is what
//! lets the whole path be replayed with no world at all — the same trick
//! `founding::Ground` and `founding::Colonies` already play one level down, and
//! `crate::manager::Manager` plays for the store.
//!
//! Java reference: `core/network/messages/server/CreateColonyMessage.java:104-201`
//! (the method a town hall click runs, which is the whole list of facts a
//! founding needs), `core/blocks/huts/BlockHutTownHall.java:157-160` (the block
//! this path answers for) and `core/network/messages/server/CreateColonyMessage.java:107-110`
//! (a sender is required: no player, no founding).
//!
//! **Why `town_hall` is a fact and not a question.** Recognising a block means
//! comparing an opaque `BlockKey`, which only the host can mint
//! (`crates/horizon-mod-vocab/src/host/keys.rs:17-25`); the hook does it once, at
//! the boundary, and everything below takes the answer as a `bool`. A decision
//! that cannot name a block cannot be wrong about which block it named.

use mod_api::{Compound, Text};

use crate::founding::{Colonies, Founder, Ground, Rules};
use crate::manager::Manager;

/// Everything a founding is told, gathered before the first rule runs.
///
/// Java reads the same eight things off the `ServerPlayer` and the `Level` in
/// `CreateColonyMessage.onExecute`; here they are a plain struct so a test can
/// build one without a server.
pub struct Facts<'a> {
    /// The town hall's block position, which is also the colony's centre
    /// (`Colony.java:921`).
    pub at: [i32; 3],
    /// `dimensionId.location().toString()` (`Colony.java:917`), which the level
    /// answers as `LevelRef::dimension_id`.
    pub dimension: &'a str,
    /// The level's shared spawn, which the two spawn distances are measured from
    /// (`CreateColonyMessage.java:147`, `world.getSharedSpawnPos()`). `None` when
    /// the world has not said — see `super::Refusal::NoSpawn`.
    pub spawn: Option<[i32; 3]>,
    /// Who placed the block. `None` for a dispenser, which founds nothing: Java
    /// needs a `ServerPlayer` to answer (`CreateColonyMessage.java:107-110`).
    pub founder: Option<Founder<'a>>,
    /// Whether the block that was placed is the town hall. See the module doc.
    pub town_hall: bool,
    /// What the ground answers: is the cell free, does it hold the town hall.
    pub ground: &'a dyn Ground,
    /// **Read-only**, as `founding::found` takes it: a decision cannot write.
    pub colonies: &'a dyn Colonies,
    /// The four distances, `Rules::DEFAULT` unless the caller changed them.
    pub rules: Rules,
}

impl<'a> Facts<'a> {
    /// The facts of a placement that is not a town hall yet: no spawn, nobody
    /// who placed it, `Rules::DEFAULT`. Each `with_` adds the one fact a rule
    /// needs, so a test names only what it exercises.
    pub fn new(
        dimension: &'a str,
        at: [i32; 3],
        ground: &'a dyn Ground,
        colonies: &'a dyn Colonies,
    ) -> Facts<'a> {
        Facts {
            at,
            dimension,
            spawn: None,
            founder: None,
            town_hall: false,
            ground,
            colonies,
            rules: Rules::DEFAULT,
        }
    }

    /// The block that was placed is the town hall.
    pub fn town_hall(mut self) -> Facts<'a> {
        self.town_hall = true;
        self
    }

    /// A player placed it.
    pub fn placed_by(mut self, founder: Founder<'a>) -> Facts<'a> {
        self.founder = Some(founder);
        self
    }

    /// The level's shared spawn, which the two spawn distances need.
    pub fn with_spawn(mut self, spawn: [i32; 3]) -> Facts<'a> {
        self.spawn = Some(spawn);
        self
    }

    /// A server's configuration instead of `Rules::DEFAULT`.
    pub fn with_rules(mut self, rules: Rules) -> Facts<'a> {
        self.rules = rules;
        self
    }
}

/// The colonies a founding must reckon with, and the one write it makes to them.
///
/// Implemented once, by [`Manager`], because that is the only store the port has:
/// the ids and the freed-id list are `founding::Registry`'s and the claims are
/// `manager::claims`'s, and a second implementation would have to answer the same
/// four questions a different way (`manager/index.rs`, *The colony store*).
pub trait Store {
    /// The colonies that already exist. Read-only: a decision cannot register.
    ///
    /// **Not called `colonies`**: `Manager` already has an inherent `colonies`
    /// that yields `&Colony`s (`manager/index.rs`), and an inherent method wins
    /// over a trait one — a caller would silently get the iterator.
    fn existing(&self) -> &dyn Colonies;

    /// Registers a founded colony and claims its ground
    /// (`ColonyManager.createColony`, `:101-118`), answering how many chunks
    /// changed owner.
    fn register(&mut self, founded: &crate::founding::Founded) -> Result<usize, RefusalOfStore>;

    /// The store as a compound, for the anchor that keeps it
    /// (`manager::persist::write`).
    fn compound(&self) -> Compound;
}

/// The one refusal a store can answer with, named where it is raised
/// (`manager::index::LookupRefusal`).
pub type RefusalOfStore = crate::manager::LookupRefusal;

impl Store for Manager {
    fn existing(&self) -> &dyn Colonies {
        self
    }

    /// `Manager::settle`, which is `insert` then `claim_ground`: the record first,
    /// then the ground, in `createColony`'s order (`:101-118`).
    fn register(&mut self, founded: &crate::founding::Founded) -> Result<usize, RefusalOfStore> {
        self.settle(founded)
    }

    fn compound(&self) -> Compound {
        crate::manager::persist::write(self)
    }
}

/// What the world may be asked to do, after the decision. Five named actions, one
/// host call each in the real implementation (`super::hook::HostWrites`), and a
/// `bool` per action: the world can always say no, and a caller that ignored it
/// would report a write that did not happen.
pub trait Writes {
    /// Takes the placed block back out of the world: `LevelRef::remove_block`.
    /// **A rule of this port** — Java leaves a town hall whose founding failed
    /// where it stands and lets the player break it
    /// (`CreateColonyMessage.java:148-173` returns, it removes nothing).
    fn break_block(&mut self, at: [i32; 3]) -> bool;

    /// The colony record a click reads (`crate::wiring::write_colony`).
    fn write_record(&mut self, at: [i32; 3], colony: &crate::colony::Colony) -> bool;

    /// The town hall's own link to its colony (`crate::hut::with_colony`), merged
    /// into the block entity's compound under `crate::hut::KEY_COLONY` and
    /// `crate::hut::KEY_MAIN`.
    fn link(&mut self, at: [i32; 3], colony: i32) -> bool;

    /// The manager's compound, merged under [`super::KEY_STORE`].
    fn write_store(&mut self, at: [i32; 3], store: &Compound) -> bool;

    /// One line, to the player who caused it (`PlayerRef::action_bar`).
    fn tell(&mut self, line: Text) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::founding::Registry;

    const OVERWORLD: &str = "minecraft:overworld";
    const AT: [i32; 3] = [100, 70, 100];

    #[test]
    fn facts_start_on_open_air_and_each_setter_adds_one_thing() {
        let ground = crate::founding::Air;
        let colonies = Registry::new();
        let bare = Facts::new(OVERWORLD, AT, &ground, &colonies);
        assert_eq!(bare.at, AT);
        assert_eq!(bare.dimension, OVERWORLD);
        assert_eq!(bare.spawn, None, "nothing said where the spawn is");
        assert_eq!(bare.founder, None, "nobody placed it");
        assert!(!bare.town_hall, "the block is not the town hall");
        assert_eq!(bare.rules, Rules::DEFAULT);

        let told = bare
            .town_hall()
            .placed_by(Founder::new(7, "Simon"))
            .with_spawn([0, 70, 0])
            .with_rules(Rules {
                min_from_spawn: 16,
                ..Rules::DEFAULT
            });
        assert!(told.town_hall);
        assert_eq!(told.founder.map(|founder| founder.name), Some("Simon"));
        assert_eq!(told.spawn, Some([0, 70, 0]));
        assert_eq!(told.rules.min_from_spawn, 16);
    }

    #[test]
    fn a_manager_is_the_store_and_a_fresh_one_holds_nothing() {
        let store = Manager::new();
        let founded = crate::founding::found(&crate::founding::Founding::new(
            Founder::new(7, "Simon"),
            AT,
            OVERWORLD,
            [0, 70, 0],
            &crate::founding::Air,
            &Registry::new(),
        ));
        // The air holds no town hall, so this founding is refused: the store is
        // asked nothing and stays empty.
        assert!(founded.is_err());
        assert_eq!(store.existing().ids(), Vec::<i32>::new());
        assert!(store.compound().contains_key(&crate::manager::persist::KEY_COLONIES.into()));
    }
}
