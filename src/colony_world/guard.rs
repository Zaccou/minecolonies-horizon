//! The questions asked before one write, in the order they are asked.
//!
//! **Five questions here, one in [`super::intent`], and the order is the point.** A
//! caller that gets a refusal has to know what to repair, so the questions run from the
//! least transient to the most:
//!
//! 1. **the level** — `Colony.java:1300-1303`: `w.dimension() != this.dimensionId`
//!    answers `false` before anything else is asked;
//! 2. **the claim** — `Colony.java:1306-1307`:
//!    `ColonyUtils.getOwningColony(chunk) == getID()`, answered by [`crate::manager`] and
//!    not re-implemented here;
//! 3. **the colony ticks** — `Colony.isActive()`, `Colony.java:1903-1906`;
//! 4. **the position is loaded** — `Level.isLoaded`, the precondition
//!    `level_block_state` states in its own contract (`host/levels.rs:340-346`);
//! 5. **the block is one a write must leave alone** — [`Protection`], Java's
//!    `DONT_TOUCH_PREDICATE` (`AbstractEntityAIStructure.java:118-129`);
//! 6. **the operation is meaningful there** — [`super::intent::Intent::plan`]'s, because
//!    only it knows which of the four operations was asked for.
//!
//! **Nothing here calls the host.** [`Claim`] and [`World`] are two traits this module
//! asks, `crate::manager::Manager` is the real answer to the first, and a test answers
//! both from a list — which is how the order above stays provable with no world.

use crate::colony::Colony;
use crate::manager::{LookupRefusal, Manager};

use super::refusal::{Refusal, Stop};

/// The three states a colony can be in: Java's `ColonyState`
/// (`api/colony/ColonyState.java:13-23`), value for value.
///
/// The port keeps the enum rather than a `bool is_active`, because Java's own
/// `isActive()` (`Colony.java:1903-1906`) throws two of the three away, and a write needs
/// to tell "paused" from "its chunks are gone": one is a player's decision, the other
/// is the world's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three values of ColonyState
pub enum State {
    /// `ColonyState.ACTIVE`: the colony ticks, so its jobs run.
    Active,
    /// `ColonyState.INACTIVE`: "Colony is not ticking" (`:10-13`).
    Inactive,
    /// `ColonyState.UNLOADED`: "Colony chunks are not loaded" (`:20-23`).
    Unloaded,
}

impl State {
    /// `Colony.isActive()` (`Colony.java:1903-1906`): state `!= INACTIVE`.
    ///
    /// **The port does not use this to allow a write.** `UNLOADED` answers yes to
    /// `isActive` while no chunk of the colony is there to write;
    /// [`Guard::may_write`] asks the two stopping states separately, each with its own
    /// refusal.
    pub fn is_active(self) -> bool {
        self != State::Inactive
    }

    /// Why this state stops a write, or `None` when the colony ticks.
    pub fn stopped(self) -> Option<Stop> {
        match self {
            State::Active => None,
            State::Inactive => Some(Stop::Inactive),
            State::Unloaded => Some(Stop::Unloaded),
        }
    }
}

/// What the world holds at one position, in the four shapes a write cares about.
///
/// Java reads a `BlockState` and asks it `canBeReplaced()` and `hasBlockEntity()` before
/// a placement, and nothing else. The port keeps the answers and drops the handle: a
/// test cannot fabricate a `BlockState` — its ordinal is the host's
/// (`block/block_state.rs:5-9`) — but it can answer these four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four shapes a write distinguishes
pub enum Occupant {
    /// No loaded chunk there: `level_block_state` would answer `None`
    /// (`host/levels.rs:296-302`).
    NotLoaded,
    /// A state `canBeReplaced()` accepts — air, grass, water, a snow layer
    /// (`host/block_states.rs:120-123`).
    Replaceable,
    /// A state a placement would overwrite and a break would clear.
    Solid,
    /// A state holding a block entity (`host/block_states.rs:143-145`): the write
    /// destroys its data, and `edit_blocks` cannot carry new data (`game.rs:28`).
    Container,
}

/// A block this bridge refuses to overwrite or clear.
///
/// **Java's rule, and which part of it this port can hold.** `DONT_TOUCH_PREDICATE`
/// (`core/entity/ai/workers/AbstractEntityAIStructure.java:118-129`, and the same two limbs
/// again on clearing, `:643-647`, and on removal, `:670-671`) has three:
///
/// 1. `worldState.getBlock() instanceof IBuilderUndestroyable` (`:125`) — a **hut** is one,
///    because `AbstractBlockHut` extends `AbstractColonyBlock`, which declares the marker
///    (`api/blocks/AbstractColonyBlock.java:54`); every colony block inherits it, the town
///    hall and the plantation field included;
/// 2. `worldState.getBlock() == Blocks.BEDROCK` (`:126`) — **bedrock**, unconditionally;
/// 3. the blueprint's own hut over the world's hut at the anchor (`:127-128`).
///
/// Limbs 1 and 2 are this enum's `Hut` and `Bedrock`. Limb 3 needs the blueprint the cell
/// comes from, which a [`Guard`] is never given, so the port does not tell it apart: every
/// hut is refused, including one a blueprint would legitimately replace. `MANQUANT.md` §9
/// carries that, and the two kinds below that Java does not refuse at all.
///
/// **Two of the port's four kinds are stricter than Java, and say so.** A **waypoint**
/// (`core/blocks/schematic/BlockWaypoint.java:11`) and **construction tape**
/// (`core/blocks/decorative/BlockConstructionTape.java:38`) extend the plain
/// `AbstractBlockMinecolonies`, which is **not** `IBuilderUndestroyable`: Java lets a
/// builder write over both. Their only mention is `Colony.updateWayPoints`
/// (`core/colony/Colony.java:1231-1259`), which **forgets a record** whose block is gone
/// (`:1243-1251`) — it prevents nothing. The port keeps them out of a write anyway, and
/// `MANQUANT.md` §9 carries the divergence and what it costs a paste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four kinds a write refuses
pub enum Protection {
    /// A hut's block: the settlement's own record in the world.
    Hut { at: [i32; 3] },
    /// A waypoint block the pathfinder reads.
    Waypoint { at: [i32; 3] },
    /// Construction tape around a site being built.
    ConstructionTape { at: [i32; 3] },
    /// Bedrock: the second limb of Java's `DONT_TOUCH_PREDICATE` (`:126`).
    Bedrock { at: [i32; 3] },
}

impl Protection {
    /// The Java line that makes this block the colony's: a `source` a report can quote.
    ///
    /// For a hut it is the marker, not the paste: `AbstractBlockHut.java:236` is where a
    /// hut anchor is *set*, and says nothing about a builder leaving it alone.
    pub fn source(&self) -> &'static str {
        match self {
            Self::Hut { .. } => "api/blocks/AbstractColonyBlock.java:54",
            Self::Waypoint { .. } => "core/colony/Colony.java:1243-1251",
            Self::ConstructionTape { .. } => "core/colony/Colony.java:1246",
            Self::Bedrock { .. } => "core/entity/ai/workers/AbstractEntityAIStructure.java:126",
        }
    }

    /// The position the protected block stands at.
    pub fn at(&self) -> [i32; 3] {
        match self {
            Self::Hut { at }
            | Self::Waypoint { at }
            | Self::ConstructionTape { at }
            | Self::Bedrock { at } => *at,
        }
    }
}

/// Who owns a position: the one question [`crate::manager`] already answers
/// (`Manager::owner_at`), named here so [`Guard`] can be given a fake.
pub trait Claim {
    /// The id owning the chunk `at` is in, or `None` when nobody does.
    fn owner_at(&self, dimension: &str, at: [i32; 3]) -> Option<i32>;
}

/// **The connection to the manager, and the only one in this file.** No rule is copied:
/// `owner_at` is the manager's own chunk read.
impl Claim for Manager {
    fn owner_at(&self, dimension: &str, at: [i32; 3]) -> Option<i32> {
        Manager::owner_at(self, dimension, at)
    }
}

/// The world of one level, as far as a write asks it. A real answer is
/// `level_block_state` + `block_state_replaceable` + `block_state_has_block_entity`
/// (`host/levels.rs:296-302`, `host/block_states.rs:120-123`, `:143-145`); a test
/// answers from a table.
pub trait World {
    /// What stands at `at`.
    fn occupant(&self, at: [i32; 3]) -> Occupant;

    /// The colony machinery at `at`, when the block there is one.
    ///
    /// Answered `None` so a world with no huts has one question to answer, like
    /// `founding::terrain::Ground::holds_town_hall`.
    fn protection(&self, _at: [i32; 3]) -> Option<Protection> {
        None
    }
}

/// A world with nothing in it: open air, and no colony machinery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Open;

impl World for Open {
    fn occupant(&self, _at: [i32; 3]) -> Occupant {
        Occupant::Replaceable
    }
}

/// The five questions of the table at the top of this file, in that order.
pub struct Guard<'a> {
    /// The level being written: one [`Guard`] is one dimension, so a [`World`] cannot
    /// quietly answer for another one.
    pub dimension: &'a str,
    claim: &'a dyn Claim,
    world: &'a dyn World,
}

impl<'a> Guard<'a> {
    pub fn new(dimension: &'a str, claim: &'a dyn Claim, world: &'a dyn World) -> Guard<'a> {
        Guard {
            dimension,
            claim,
            world,
        }
    }

    /// May `colony`, in `state`, write the position `at` of this level? The five checks of
    /// the table, in that order; the first one that says no is the answer.
    ///
    /// Answers the [`Occupant`] it read on the way, because check 4 has to read it: the
    /// caller asking the sixth question gets the cell for free instead of reading the
    /// world twice.
    pub fn may_write(
        &self,
        colony: &Colony,
        state: State,
        at: [i32; 3],
    ) -> Result<Occupant, Refusal> {
        // 1. the level (`Colony.java:1300-1303`).
        if colony.dimension != self.dimension {
            return Err(Refusal::Lookup(LookupRefusal::WrongDimension {
                id: colony.id,
                expected: colony.dimension.clone(),
                asked: self.dimension.to_owned(),
            }));
        }

        // 2. the claim (`Colony.java:1306-1307`), through the manager.
        match self.claim.owner_at(self.dimension, at) {
            None => {
                return Err(Refusal::Lookup(LookupRefusal::NoColonyAt {
                    dimension: self.dimension.to_owned(),
                    at,
                }));
            }
            Some(owner) if owner != colony.id => {
                return Err(Refusal::NotOwner {
                    dimension: self.dimension.to_owned(),
                    at,
                    owner,
                    colony: colony.id,
                });
            }
            Some(_) => {}
        }

        // 3. the colony ticks (`Colony.java:1903-1906`).
        if let Some(reason) = state.stopped() {
            return Err(Refusal::Inactive { id: colony.id, reason });
        }

        // 4. the position is loaded (`host/levels.rs:337-346`).
        let occupant = self.world.occupant(at);
        if occupant == Occupant::NotLoaded {
            return Err(Refusal::Unloaded {
                dimension: self.dimension.to_owned(),
                at,
            });
        }

        // 5. the block is not one Java's `DONT_TOUCH_PREDICATE` leaves alone
        // (`AbstractEntityAIStructure.java:118-129`).
        if let Some(protection) = self.world.protection(at) {
            return Err(Refusal::Protected { at, protection });
        }

        Ok(occupant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_world::fakes::{Cells, OWNED, OVERWORLD, OneOwner, Unclaimed, colony};

    #[test]
    fn a_colony_writes_its_own_claimed_loaded_position() {
        let guard = Guard::new(OVERWORLD, &OWNED, &Open);
        assert_eq!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Ok(Occupant::Replaceable),
            "and the cell it read comes back with the answer"
        );
    }

    #[test]
    fn the_level_is_asked_before_the_claim() {
        // Nobody owns anything in the nether, and the answer is still the level: Java's
        // own first check (`Colony.java:1300-1303`).
        let guard = Guard::new("minecraft:the_nether", &Unclaimed, &Open);
        assert!(matches!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Err(Refusal::Lookup(LookupRefusal::WrongDimension { id: 7, .. }))
        ));
    }

    #[test]
    fn an_unclaimed_position_is_the_managers_own_refusal_and_another_colonys_names_the_owner() {
        let guard = Guard::new(OVERWORLD, &Unclaimed, &Open);
        assert_eq!(
            guard
                .may_write(&colony(), State::Active, [8, 70, 8])
                .map_err(|r| r.name()),
            Err("manager.refusal.no_colony_at"),
            "not re-spelled: the manager owns it"
        );

        let other = OneOwner { id: 9, chunk: [0, 0] };
        let guard = Guard::new(OVERWORLD, &other, &Open);
        assert_eq!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Err(Refusal::NotOwner {
                dimension: OVERWORLD.to_owned(),
                at: [8, 70, 8],
                owner: 9,
                colony: 7,
            })
        );
    }

    #[test]
    fn the_claim_is_asked_before_the_colony_state() {
        // Both are wrong; the claim wins, because a paused colony in somebody else's land
        // is not the caller's first mistake.
        let guard = Guard::new(OVERWORLD, &Unclaimed, &Open);
        assert!(matches!(
            guard.may_write(&colony(), State::Inactive, [8, 70, 8]),
            Err(Refusal::Lookup(LookupRefusal::NoColonyAt { .. }))
        ));
    }

    #[test]
    fn an_inactive_colony_is_refused_and_says_which_way_it_stopped() {
        let guard = Guard::new(OVERWORLD, &OWNED, &Open);
        assert_eq!(
            guard.may_write(&colony(), State::Inactive, [8, 70, 8]),
            Err(Refusal::Inactive { id: 7, reason: Stop::Inactive })
        );
        assert_eq!(
            guard.may_write(&colony(), State::Unloaded, [8, 70, 8]),
            Err(Refusal::Inactive { id: 7, reason: Stop::Unloaded })
        );
        assert_eq!(State::Active.stopped(), None);
        assert!(State::Active.is_active());
    }

    /// `Colony.isActive()` is `getState() != INACTIVE` (`Colony.java:1903-1906`), so
    /// `UNLOADED` answers **yes** while no chunk of the colony is there to write: that is
    /// why the guard asks [`State::stopped`] and never `is_active`, and why the two
    /// stopping states keep two names (`ColonyState.java:20-23`).
    #[test]
    fn an_unloaded_colony_is_active_by_javas_own_test_and_still_refused() {
        assert!(State::Unloaded.is_active(), "getState() != INACTIVE");
        assert_eq!(State::Unloaded.stopped(), Some(Stop::Unloaded));
        assert!(!State::Inactive.is_active());
        assert_eq!(State::Inactive.stopped(), Some(Stop::Inactive));
    }

    #[test]
    fn an_unloaded_position_is_refused_after_the_colony_state() {
        let world = Cells::of(Occupant::NotLoaded);
        let guard = Guard::new(OVERWORLD, &OWNED, &world);
        assert!(matches!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Err(Refusal::Unloaded { .. })
        ));
        // An inactive colony is not also an unloaded position: one name per reason.
        assert!(matches!(
            guard.may_write(&colony(), State::Inactive, [8, 70, 8]),
            Err(Refusal::Inactive { .. })
        ));
    }

    #[test]
    fn a_hut_is_protected_and_the_refusal_carries_its_java_line() {
        let world = Cells::with_huts(&[[8, 70, 8]]);
        let guard = Guard::new(OVERWORLD, &OWNED, &world);
        match guard.may_write(&colony(), State::Active, [8, 70, 8]) {
            Err(Refusal::Protected { protection, .. }) => {
                assert_eq!(protection, Protection::Hut { at: [8, 70, 8] });
                // The marker, not the paste: `AbstractBlockHut.java:236` sets an anchor and
                // says nothing about a builder leaving it alone; the refusal comes from
                // `AbstractColonyBlock.java:54` implementing `IBuilderUndestroyable`, read
                // by `AbstractEntityAIStructure.java:125`.
                assert_eq!(protection.source(), "api/blocks/AbstractColonyBlock.java:54");
                assert_eq!(protection.at(), [8, 70, 8]);
            }
            other => panic!("expected a protection refusal, got {other:?}"),
        }
    }

    #[test]
    fn each_kind_of_machinery_names_its_own_java_line() {
        assert_eq!(
            Protection::Waypoint { at: [0, 0, 0] }.source(),
            "core/colony/Colony.java:1243-1251"
        );
        assert_eq!(
            Protection::ConstructionTape { at: [0, 0, 0] }.source(),
            "core/colony/Colony.java:1246"
        );
        assert_eq!(
            Protection::Bedrock { at: [0, 0, 0] }.source(),
            "core/entity/ai/workers/AbstractEntityAIStructure.java:126"
        );
    }

    /// `worldState.getBlock() == Blocks.BEDROCK` (`AbstractEntityAIStructure.java:126`),
    /// the second limb of `DONT_TOUCH_PREDICATE`; `:645` and `:671` skip it on clearing and
    /// on removal as well. A colony never writes it.
    #[test]
    fn bedrock_is_refused_and_says_which_position() {
        let world = Cells::with_bedrock(&[[8, 70, 8]]);
        let guard = Guard::new(OVERWORLD, &OWNED, &world);
        assert_eq!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Err(Refusal::Protected {
                at: [8, 70, 8],
                protection: Protection::Bedrock { at: [8, 70, 8] },
            })
        );
        // One block over is an ordinary solid cell, and the guard does not protect it.
        assert_eq!(
            guard.may_write(&colony(), State::Active, [9, 70, 8]),
            Ok(Occupant::Solid)
        );
    }

    /// The order of the header, question 4 before question 5: a cell that is **both**
    /// outside a loaded chunk and the colony's machinery answers the load, because a
    /// protection is a statement about a block the world can be read for.
    /// `Level.isLoaded` is the read `level_block_state` refuses on (`host/levels.rs:340-346`).
    #[test]
    fn the_loaded_check_is_asked_before_the_protection() {
        let world = Cells { occupant: Occupant::NotLoaded, huts: vec![[8, 70, 8]], bedrock: Vec::new() };
        let guard = Guard::new(OVERWORLD, &OWNED, &world);
        assert_eq!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Err(Refusal::Unloaded {
                dimension: OVERWORLD.to_owned(),
                at: [8, 70, 8],
            })
        );
    }

    #[test]
    fn the_manager_is_the_real_answer_to_the_claim_question() {
        let mut manager = Manager::new();
        manager.insert(colony()).expect("a colony of id 7");
        manager
            .claim_ground(OVERWORLD, [8, 70, 8], 0, 7)
            .expect("the colony exists");
        let guard = Guard::new(OVERWORLD, &manager, &Open);
        assert_eq!(
            guard.may_write(&colony(), State::Active, [8, 70, 8]),
            Ok(Occupant::Replaceable)
        );
        // One chunk away is outside a zero radius, and the manager says so.
        assert!(matches!(
            guard.may_write(&colony(), State::Active, [40, 70, 8]),
            Err(Refusal::Lookup(LookupRefusal::NoColonyAt { .. }))
        ));
    }
}
