//! Ce que la condition de butin demande à une colonie : la force d'un effet.
//!
//! Java reference: `api/colony/managers/interfaces/ICommonRegisteredStructureManager.java`
//! (the claim), `core/colony/ColonyManager.java:289-302` (`getColonyByPosFromWorld`,
//! ported as [`crate::manager::Manager::record_at`]),
//! `core/entity/citizen/citizenhandlers/CitizenColonyHandler.java:184-193`
//! (`getColonyOrRegister`) and `core/research/ResearchEffectManager.java:21-30`
//! (`getEffectStrength`, ported as [`crate::research_api::local::strength`]).
//!
//! # Why a trait, and not a colony type
//!
//! `ResearchUnlocked` (`api/loot/ResearchUnlocked.java:102-107`) asks exactly one
//! question of a colony — the strength of one effect, by id — and asks it at two
//! points: the colony a citizen belongs to (`:92`) and the colony whose ground a
//! position is on (`:99`). Neither is a *type* in this port: the record is
//! [`crate::colony::Colony`], which holds no research (a colony's research is
//! `crate::research::progress::Progress` + `crate::research::Effects`, kept nowhere
//! per colony yet), and the position lookup is [`crate::manager::Manager`]. Two
//! sources, one question: [`Colonies`] is that question.
//!
//! # The one translation that decides everything
//!
//! A colony's effects are keyed by the **short** id — `fishingtreasure` — because
//! [`crate::research::Effects::apply_research`] stores `tree::Unlock::effect`, the
//! path after `minecolonies:effects/` (`tree.rs:116-120`). The condition names the
//! **full** id, `minecolonies:effects/fishingtreasure`
//! (`ResearchConstants.java:170`, and the shipped loot table says so verbatim). A
//! lookup that hands the long id to `Effects::strength` reads 0.0 for an unlocked
//! effect and the condition is then **always false** — measured in
//! `research_factories/effect.rs:243-246`, whose test exists for that reason. So
//! every strength here goes through
//! [`crate::research_factories::effect::short_id`], which is the port's one
//! long-to-short rule and also refuses an id no category declares.
//!
//! **A refusal is still an answer.** `getEffectStrength` returns 0 for an id the
//! colony does not hold *and* for an id no category declares
//! (`ResearchEffectManager.java:21-30` has no other branch). [`short_id`] refusing
//! such an id must therefore produce **0.0**, not silence: silence would let the
//! condition fall through to `ORIGIN` and answer something Java never answers.
//! [`strength_at`] does that, and a test pins it.
//!
//! # `None` is Java's `null` colony, and nothing else
//!
//! `ResearchUnlocked` skips a source that yields `Optional.empty()`
//! (`:88-100`: a null entity, a non-citizen, a null colony, a missing parameter).
//! [`Colonies`] answers `None` in exactly those cases — no colony at that position,
//! or no effect manager known for that colony id — and `Some(0.0)` for a colony
//! that holds no effects, which is Java's freshly constructed
//! `ResearchEffectManager` (empty map, `:18`). The difference is the whole point:
//! `Some(0.0)` **answers false** and stops the chain; `None` moves on.

use std::collections::BTreeMap;

use crate::manager::Manager;
use crate::research::Effects;
use crate::research_factories::effect::short_id;

/// The two questions `ResearchUnlocked` asks of the world, in Java's own order of
/// cost: a colony by id (already in hand) is cheaper than a colony by position.
pub trait Colonies {
    /// The strength of `effect` for the colony that owns `at` in `dimension`, or
    /// `None` where no colony does —
    /// `IColonyManager.getIColony(level, pos)` then
    /// `getResearchManager().getResearchEffects().getEffectStrength(id)`
    /// (`ResearchUnlocked.java:99`, `:105`).
    ///
    /// `effect` is the **full** id, as the loot table writes it; the
    /// implementation translates it.
    fn strength_at(&self, dimension: &str, at: [i32; 3], effect: &str) -> Option<f64>;

    /// The strength of `effect` for one colony, by id —
    /// `citizen.getCitizenColonyHandler().getColonyOrRegister()` followed by the
    /// same lookup (`:92`, `:105`). `None` where that id names no colony this side
    /// can ask.
    fn strength_of(&self, colony: i32, effect: &str) -> Option<f64>;
}

/// Every colony's effect strengths, by colony id.
///
/// This association is the one thing the port does not have yet: Java keeps the
/// manager inside the colony (`Colony#getResearchManager`), and here
/// [`crate::research::Effects`] is a value a caller builds and holds. `MANQUANT.md`
/// §1 says what it costs; this is the smallest shape that lets the rule run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    effects: BTreeMap<i32, Effects>,
}

impl Held {
    pub fn new() -> Held {
        Held::default()
    }

    /// Gives one colony an effect manager, replacing any it had.
    pub fn insert(&mut self, colony: i32, effects: Effects) -> Option<Effects> {
        self.effects.insert(colony, effects)
    }

    /// The manager of one colony, `None` where it was never given one.
    pub fn get(&self, colony: i32) -> Option<&Effects> {
        self.effects.get(&colony)
    }

    /// One strength on one colony's manager, creating the manager if needed. A
    /// convenience for callers that hold no `Effects` of their own; the rule stays
    /// [`Effects::apply`]'s.
    pub fn set(&mut self, colony: i32, effect: &str, strength: f64) {
        self.effects.entry(colony).or_default().apply(effect, strength);
    }

    pub fn len(&self) -> usize {
        self.effects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }

    /// Every colony id that has a manager, ascending.
    pub fn ids(&self) -> impl Iterator<Item = i32> + '_ {
        self.effects.keys().copied()
    }
}

/// A world where no colony answers anything: Java's `null` from
/// `getIColony` and from `getColonyOrRegister`.
///
/// The `loot_condition` hook has no `Host` (`hooks/loot_condition.rs:5-8`) and
/// the entity snapshot carries no colony id (`MANQUANT.md` §2), so the hook
/// cannot reach a [`Manager`] or a [`Held`]. This is the honest answer for that
/// door: every source is silent, and the condition is false rather than guessed.
pub struct Absent;

impl Colonies for Absent {
    fn strength_at(&self, _dimension: &str, _at: [i32; 3], _effect: &str) -> Option<f64> {
        None
    }

    fn strength_of(&self, _colony: i32, _effect: &str) -> Option<f64> {
        None
    }
}

/// The two sources read off the port's own records: the claims of
/// [`Manager`] and the effects of [`Held`]. Neither is copied.
pub struct Server<'a> {
    manager: &'a Manager,
    held: &'a Held,
}

impl<'a> Server<'a> {
    pub fn new(manager: &'a Manager, held: &'a Held) -> Server<'a> {
        Server { manager, held }
    }
}

impl Colonies for Server<'_> {
    fn strength_at(&self, dimension: &str, at: [i32; 3], effect: &str) -> Option<f64> {
        // `getColonyByPosFromWorld` (`ColonyManager.java:289-302`): the owning id of
        // the chunk, then the record. A position nobody claims is Java's null.
        let colony = self.manager.record_at(dimension, at).ok()?;
        Some(strength(self.held.get(colony.id)?, effect))
    }

    fn strength_of(&self, colony: i32, effect: &str) -> Option<f64> {
        Some(strength(self.held.get(colony)?, effect))
    }
}

/// `getEffectStrength` for one id, with the long-to-short translation and the
/// zero that a refused id still earns.
fn strength(effects: &Effects, effect: &str) -> f64 {
    match short_id(effect) {
        Ok(key) => effects.strength(key),
        // Java has no category check: an id nothing declares is simply absent from
        // the manager's map, and `ResearchEffectManager.java:28` answers 0.
        Err(_) => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Colony;

    const OVERWORLD: &str = "minecraft:overworld";
    const TREASURE: &str = "minecolonies:effects/fishingtreasure";

    /// Colony 7 at `[8, 70, 8]`, having claimed the chunks within one of it — which
    /// is chunk `[0, 0]`, the one a position of `[8, 70, 8]` falls in.
    fn claimed() -> Manager {
        let mut manager = Manager::new();
        manager
            .insert(Colony::new(7, "Bourg", OVERWORLD, [8, 70, 8], 1))
            .expect("a fresh id and a valid record");
        manager
            .claim_ground(OVERWORLD, [8, 70, 8], 1, 7)
            .expect("colony 7 exists");
        manager
    }

    /// A colony that owns the ground answers with its effect, and the **long** id
    /// the loot table writes is the one asked for.
    #[test]
    fn a_claim_answers_with_the_colonys_effect() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_at(OVERWORLD, [8, 70, 8], TREASURE), Some(1.0));
    }

    /// The same question in another dimension is no colony at all: `getIColony`
    /// takes the level, and a claim in the overworld says nothing about the nether.
    #[test]
    fn another_dimension_is_not_the_colonys_ground() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(
            server.strength_at("minecraft:the_nether", [8, 70, 8], TREASURE),
            None
        );
    }

    /// A position in a chunk nobody claimed is `Optional.empty()` in Java, so the
    /// condition moves on to the next source. Silence, not zero.
    #[test]
    fn an_unclaimed_position_is_silent() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_at(OVERWORLD, [500, 70, 500], TREASURE), None);
    }

    /// A colony that exists but holds **no** effect answers 0.0 — that is an
    /// answer, and the condition fails on it instead of falling through.
    #[test]
    fn a_colony_with_an_empty_manager_answers_zero() {
        let mut held = Held::new();
        held.insert(7, Effects::new());
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_at(OVERWORLD, [8, 70, 8], TREASURE), Some(0.0));
    }

    /// A colony whose manager was never given to [`Held`] is `null` for this side:
    /// the lookup has nothing to ask, and the chain may continue.
    #[test]
    fn a_colony_with_no_manager_known_is_silent() {
        let held = Held::new();
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_at(OVERWORLD, [8, 70, 8], TREASURE), None);
    }

    /// An id no category declares is **0**, not silence: `getEffectStrength` has no
    /// category check, and turning it into silence would let `ORIGIN` answer.
    #[test]
    fn an_id_no_category_declares_answers_zero() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(
            server.strength_at(OVERWORLD, [8, 70, 8], "minecolonies:effects/not_a_thing"),
            Some(0.0)
        );
    }

    /// An id in another namespace is refused by `short_id` for the same reason, and
    /// therefore also answers zero rather than silence.
    #[test]
    fn a_foreign_namespace_answers_zero() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(
            server.strength_at(OVERWORLD, [8, 70, 8], "other:effects/fishingtreasure"),
            Some(0.0)
        );
    }

    /// The citizen branch: a colony by id, with no position and no claim asked.
    #[test]
    fn a_colony_id_answers_without_a_position() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_of(7, TREASURE), Some(1.0));
        assert_eq!(server.strength_of(7, "minecolonies:effects/citizencapaddition"), Some(0.0));
        assert_eq!(server.strength_of(9, TREASURE), None, "no such colony here");
    }

    /// The short key is what `Effects` stores, and the test names both readings so a
    /// future `Effects` that switched keys would fail here instead of silently
    /// answering zero in the loot table.
    #[test]
    fn the_long_id_reaches_the_short_key() {
        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        assert_eq!(held.get(7).map(|e| e.strength("fishingtreasure")), Some(1.0));
        assert_eq!(
            held.get(7).map(|e| e.strength(TREASURE)),
            Some(0.0),
            "the long id is not the key: the translation is not optional"
        );
        let manager = claimed();
        let server = Server::new(&manager, &held);
        assert_eq!(server.strength_of(7, TREASURE), Some(1.0));
    }

    /// `Held` keeps one manager per colony, and reports what it holds.
    #[test]
    fn held_is_one_manager_per_colony() {
        let mut held = Held::new();
        assert!(held.is_empty());
        held.set(7, "fishingtreasure", 1.0);
        held.set(7, "air", 2.0);
        held.set(9, "air", 0.5);
        assert_eq!(held.len(), 2);
        assert_eq!(held.ids().collect::<Vec<_>>(), vec![7, 9]);
        assert_eq!(held.get(7).map(Effects::len), Some(2));
        let replaced = held.insert(9, Effects::new());
        assert!(replaced.is_some(), "insert replaces and hands back the old one");
        assert_eq!(held.get(9).map(Effects::len), Some(0));
    }
}
