//! The ten citizen handlers: what the rest of the mod may ask of a citizen, what
//! each one refuses, and what it guarantees.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/` (the ten interfaces, 677
//! lines) and `core/entity/citizen/citizenhandlers/` (their implementations, 2 178
//! lines). An interface is not a feature: it is a **surface**, and the rest of the
//! mod codes against it (`citizen.getCitizenJobHandler()`, `...SleepHandler()`).
//! So each file here ports one surface — every method of it either implemented or
//! named as a gap — rather than the one or two rules that look interesting.
//!
//! | Handler | Question | The rule lives in |
//! | --- | --- | --- |
//! | [`colony`] | may this entity act for a colony yet? | this file |
//! | [`disease`] | is it ill, immune, or hurt? | `citizens::happiness::disease` |
//! | [`experience`] | what does one XP grant do, and what drops on death? | this file + `jobs::kinds` |
//! | [`food`] | what did it eat lately, and what is that worth? | this file |
//! | [`happiness`] | which modifier is this name, and which ones are in force? | `citizens::happiness` |
//! | [`inventory`] | where in its 27 slots is this item? | this file over `inventory` |
//! | [`job`] | which model does it wear, and may it dodge? | this file |
//! | [`mourn`] | who died, and is it in mourning? | this file |
//! | [`skill`] | what does XP do to a skill, and how high may it go? | this file + `jobs::experience` |
//! | [`sleep`] | when does it walk to bed, and what happens there? | this file + `citizens::needs` |
//! | [`speech`] | what does an idle citizen sound like, and how often may it? | this file (`SoundUtils`/`EventType`) |
//!
//! The `speech` row is not an eleventh handler: it ports `SoundUtils` and
//! `EventType`, which no handler interface declares — [`Handler`] below stays
//! at Java's ten.
//!
//! **Two of the ten were already ported, and this module wires them instead of
//! copying them.** `CitizenDiseaseHandler` and `CitizenHappinessHandler` are the
//! same two classes `crate::citizens::happiness` was built from (1 140 and 1 023
//! lines of faithful port); their files here carry the **surface** — the ten and
//! eight methods with the one that was missing — and [`Handler::delegated`] is
//! what says so in code rather than in a comment.
//!
//! **The shape every file keeps.** A port of a handler is not a trait object: the
//! port is pure data and pure rules, so a handler becomes
//!
//! - the **state** Java keeps in fields ([`colony::Registration`],
//!   [`food::History`], [`mourn::Mourning`]);
//! - the **rules** those fields obey, as free functions taking the tick, the
//!   draw, or the level the caller already knows — nothing here reads a clock, a
//!   random source, a file or a mob;
//! - a **refusal**, named, for every way the answer can be "no" (rule 5: no
//!   `unwrap` on anything that came from a file);
//! - the **guarantees**: the order of the steps (`sleep::wake` notifies before it
//!   tests whether the citizen was asleep), what survives a save (`food` and
//!   `mourn` have a codec; `disease`'s is in `citizens::happiness::MANQUANT.md`
//!   §4), and what a client may and may not do ([`colony::Client`]).
//!
//! **What is deliberately not here.** The entity (`crate::citizen`) holds the
//! `MobRef`; no file in this module names one. The AI that would call these
//! handlers has no per-entity tick yet (`crates/horizon-mod-vocab/src/hooks/
//! entity_tick_pre.rs:19` is global), so nothing in this module ticks itself:
//! every rule is driven by a caller that has the tick. `MANQUANT.md` lists the
//! eight surfaces that need the game, each with the code that would have been
//! written.

pub mod colony;
pub mod disease;
pub mod experience;
pub mod food;
pub mod happiness;
pub mod inventory;
pub mod job;
pub mod mourn;
pub mod skill;
pub mod sleep;
pub mod speech;

pub use colony::{Accessor, Client, Join, Outcome, Refusal as ColonyRefusal, Registration};
pub use disease::{CONTRACT as DISEASE_CONTRACT, hurt};
pub use experience::{
    Applied, CLOSE_ENOUGH_SQ, GROW_FAR, GROW_NEAR, MAX_XP_PICKUP_ATTEMPTS, ORB_MIN_TICKS,
    PULL_LUCK, Pickup, Refusal as ExperienceRefusal, XP_ORB_SIZES, apply, orb_sizes, pickup, reach,
};
pub use food::{
    DIVERSITY_FLOOR, History, KEY_LAST_FOODS, QUEUE_SIZE, Refusal as FoodRefusal, Stats,
    is_quality,
};
pub use happiness::{CONTRACT as HAPPINESS_CONTRACT, Refusal as HappinessRefusal, carries, names};
pub use inventory::{SLOTS, count, first_slot, has, is_full, java_slot};
pub use job::{
    ARISTOCRAT, CHILD, CITIZEN, NOBLE, SETTLER, allows_avoidance, job_model, model,
};
pub use mourn::{KEY_DECEASED, KEY_MOURNING, Mourning, Refusal as MournRefusal};
pub use skill::{
    Home, Refusal as SkillRefusal, grant, increment, inherit, intelligence_level_up, level_cap,
    lose_xp, roll_level, total_xp,
};

pub use sleep::{
    Axis, BED_Y_OFFSET, Bed, Call, HALF_BLOCK, MAX_NO_COMPLAIN_DISTANCE, MINER_DEPTH,
    MINER_Y_WEIGHT, Place, Refusal as SleepRefusal, Route, Spawn, TIME_PER_BLOCK, Woken,
    Y_DIFF_WEIGHT, decide, offsets, route, spawn_point, wake,
};

/// One of Java's ten handler interfaces.
///
/// The count is the interface directory's, not this enum's: ten files, ten
/// variants, and [`Handler::ALL`] is the whole list. A handler whose rule already
/// had a home says so through [`Handler::delegated`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: ten interfaces on disk, and an eleventh is a new file there
pub enum Handler {
    Colony,
    Disease,
    Experience,
    Food,
    Happiness,
    Inventory,
    Job,
    Mourn,
    Skill,
    Sleep,
}

impl Handler {
    pub const ALL: [Handler; 10] = [
        Handler::Colony,
        Handler::Disease,
        Handler::Experience,
        Handler::Food,
        Handler::Happiness,
        Handler::Inventory,
        Handler::Job,
        Handler::Mourn,
        Handler::Skill,
        Handler::Sleep,
    ];

    /// The Java file's name, as `ls` spells it.
    pub fn java(self) -> &'static str {
        match self {
            Handler::Colony => "ICitizenColonyHandler.java",
            Handler::Disease => "ICitizenDiseaseHandler.java",
            Handler::Experience => "ICitizenExperienceHandler.java",
            Handler::Food => "ICitizenFoodHandler.java",
            Handler::Happiness => "ICitizenHappinessHandler.java",
            Handler::Inventory => "ICitizenInventoryHandler.java",
            Handler::Job => "ICitizenJobHandler.java",
            Handler::Mourn => "ICitizenMournHandler.java",
            Handler::Skill => "ICitizenSkillHandler.java",
            Handler::Sleep => "ICitizenSleepHandler.java",
        }
    }

    /// This port's file for it.
    pub fn port(self) -> &'static str {
        match self {
            Handler::Colony => "citizen_handlers::colony",
            Handler::Disease => "citizen_handlers::disease",
            Handler::Experience => "citizen_handlers::experience",
            Handler::Food => "citizen_handlers::food",
            Handler::Happiness => "citizen_handlers::happiness",
            Handler::Inventory => "citizen_handlers::inventory",
            Handler::Job => "citizen_handlers::job",
            Handler::Mourn => "citizen_handlers::mourn",
            Handler::Skill => "citizen_handlers::skill",
            Handler::Sleep => "citizen_handlers::sleep",
        }
    }

    /// The module that already owned this rule before `citizen_handlers` existed,
    /// or `None` when the rule is written here.
    ///
    /// Two entries, and both are ports of the same Java class: 1 140 lines for
    /// the disease handler in `citizens/happiness/disease.rs`, 1 023 for the
    /// happiness modifiers in `citizens/happiness/`. Copying either into this
    /// module would have been the second, drifting answer.
    pub fn delegated(self) -> Option<&'static str> {
        match self {
            Handler::Disease => Some("citizens::happiness::disease"),
            Handler::Happiness => Some("citizens::happiness"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One value per refusal this module can raise.
    fn every_refusal() -> Vec<&'static str> {
        vec![
            ColonyRefusal::NotInWorld.name(),
            ColonyRefusal::NoIdentity {
                colony: 0,
                citizen: 3,
            }
            .name(),
            ColonyRefusal::UnknownColony { colony: 4 }.name(),
            FoodRefusal::Field {
                key: KEY_LAST_FOODS,
            }
            .name(),
            FoodRefusal::BadItem {
                name: "Not A Name".to_owned(),
            }
            .name(),
            SkillRefusal::Capped { level: 20, cap: 20 }.name(),
            SkillRefusal::NoRoleModel { which: "first" }.name(),
            SkillRefusal::Sheet.name(),
            ExperienceRefusal::Grant(crate::jobs::kinds::RuleRefusal::NoSaturation).name(),
            ExperienceRefusal::NotFinite { xp: -1.0 }.name(),
            SleepRefusal::NotLoaded.name(),
            SleepRefusal::NotABed.name(),
            HappinessRefusal::UnknownModifier {
                name: "boredom".to_owned(),
            }
            .name(),
            MournRefusal::Field {
                key: KEY_DECEASED,
            }
            .name(),
        ]
    }

    #[test]
    fn there_are_ten_handlers_and_each_names_its_own_file() {
        assert_eq!(Handler::ALL.len(), 10);
        for (index, handler) in Handler::ALL.iter().enumerate() {
            assert!(
                handler.java().starts_with("ICitizen") && handler.java().ends_with(".java"),
                "{:?}",
                handler
            );
            for other in &Handler::ALL[index + 1..] {
                assert_ne!(handler.java(), other.java(), "two handlers, one file");
                assert_ne!(handler.port(), other.port(), "two handlers, one module");
            }
        }
    }

    #[test]
    fn exactly_the_two_already_ported_handlers_delegate() {
        let delegated: Vec<Handler> = Handler::ALL
            .iter()
            .copied()
            .filter(|handler| handler.delegated().is_some())
            .collect();
        assert_eq!(delegated, [Handler::Disease, Handler::Happiness]);
        assert_eq!(
            Handler::Disease.delegated(),
            Some("citizens::happiness::disease")
        );
    }

    #[test]
    fn every_refusal_is_namespaced_and_only_the_field_name_is_shared() {
        // A wrong-kind field is a wrong-kind field in any handler, so `food` and
        // `mourn` share it **on purpose** — the precedent is
        // `entity::tests::every_refusal_is_namespaced_and_only_two_names_are_shared`.
        // Every other name is unique, so a log line still says which surface
        // refused.
        use std::collections::BTreeMap;
        let names = every_refusal();
        assert_eq!(names.len(), 14, "one line per variant");
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for name in names {
            assert!(
                name.starts_with("citizen_handlers.refusal."),
                "{name} is not namespaced"
            );
            *counts.entry(name).or_insert(0) += 1;
        }
        let shared: Vec<&str> = counts
            .iter()
            .filter(|(_, count)| **count > 1)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(
            shared,
            ["citizen_handlers.refusal.field"],
            "a new shared name is a log line nobody can attribute"
        );
    }

    #[test]
    fn the_two_contract_tables_cover_every_java_method_of_their_interface() {
        // The disease interface declares ten methods and the happiness one eight:
        // a contract table shorter than that has silently dropped a surface.
        assert_eq!(DISEASE_CONTRACT.len(), 10);
        assert_eq!(HAPPINESS_CONTRACT.len(), 8);
        for (java, port) in DISEASE_CONTRACT.iter().chain(HAPPINESS_CONTRACT.iter()) {
            assert!(java.contains('('), "{java} is not a method");
            assert!(!port.is_empty(), "{java} has no port");
        }
    }

    #[test]
    fn the_food_and_mourn_handlers_are_the_two_that_survive_a_save() {
        // Java gives every handler a read/write pair, but only these two write a
        // compound of their own that no other module owns the keys of. The check
        // is the codec's own round trip, done in each file; here it is the count
        // of handlers with a codec this module can call with no game.
        assert_eq!(
            crate::citizen_handlers::food::History::new().to_compound().len(),
            1
        );
        assert_eq!(
            crate::citizen_handlers::mourn::Mourning::new()
                .to_compound()
                .len(),
            2
        );
    }
}
