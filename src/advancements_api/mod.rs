//! The **announcement side** of the advancements: the 16 triggers the API
//! registers, what each one may be narrowed with, where each one is fired, and
//! for whom.
//!
//! Java reference: `api/advancements/` — **45 files in 16 packages plus the
//! three classes at their root**, 1 995 lines. The engine next door
//! (`crate::advancements`) already carries the *book*: the 62 rows, their
//! parents and frames, the conditions, the counts, and the unlock rule. What
//! that engine does not carry, and this module does, is everything a row of
//! **content** needs in order to say what it waits for:
//!
//! | File | Question it answers | Java source |
//! | --- | --- | --- |
//! | [`trigger`] | which trigger is `"minecolonies:…"`, what its `trigger(…)` takes, which keys it reads, how many criteria hang on it | `AdvancementTriggers.java:27-42`, `Constants.java:73-88` |
//! | [`criterion`] | a row's `conditions` object: parse it, serialize it back, and answer "does this firing satisfy it" | the 16 `…CriterionInstance` classes |
//! | [`listener`] | one trigger's waiting criteria: register, remove, and hand back the ones a firing satisfies | `CriterionListeners.java:18-67` and the ten `…Listeners` subclasses |
//! | [`site`] | where each trigger is fired, for whom, under what guard, and how often | the 18 `AdvancementTriggers.*.trigger(` sites, `AdvancementUtils.java:14-33` |
//!
//! **The wiring, and what is not retyped.** Four answers already exist next door
//! and are **called**, never copied:
//!
//! | Answer | Lives in | This module adds |
//! | --- | --- | --- |
//! | `equalsIgnoreCase` on a name, `required <= reached` on a level | `advancements::state::Event::accepts` | which wanted event a row describes |
//! | the condition of a row of `TREE` | `advancements::condition::Condition::met` | nothing — `Criterion`'s test is the other direction |
//! | the granted set, idempotent, saved under `advancements` | `advancements::unlock::Progress` | nothing — the "fires once" of the game is Java's, and its port is a set |
//! | the eight counters (`death`, `build_built`, …) | `advancements::stats::Stats` | nothing — no trigger reads a counter |
//!
//! **Three premises of the brief, checked against the tree.**
//!
//! 1. *"18 paquets"* — **16**: one package per trigger, plus the three classes
//!    at `api/advancements/`'s root (`AdvancementTriggers`, `CriterionListeners`,
//!    `AbstractCriterionTrigger`). 45 files: 10 packages hold a
//!    `…Trigger` + `…CriterionInstance` + `…Listeners`, 6 hold only the first
//!    two (the six whose criterion has no argument: no listener class is needed
//!    when the listener is the base `CriterionListeners<…>`).
//! 2. *"environ 1 900 lignes"* — 1 995 for those 45 files, and 1 200 of them
//!    are the eight files that a `test(...)` really decides (the others are the
//!    trigger's listener plumbing and the `_Listeners` subclasses).
//! 3. *"chaque advancement est un événement de jeu qui débloque quelque chose"*
//!    — true of the 62 rows, **false of the 16 triggers**: one trigger carries
//!    41 criteria (`complete_build_request`), one carries none at all
//!    (`open_gui_window`), and one is not even the mod's (`minecraft:placed_block`,
//!    two criteria of `production/post_and_stash`). A trigger is a *shape of
//!    announcement*; a row is what is unlocked.
//!
//! **The one thing here that is stricter than Java.** A `population_count` key
//! that is absent, or a key of the wrong type, is refused by name
//! ([`criterion::Refusal`]) instead of throwing inside the data load. Java's
//! `GsonHelper.getAsInt` throws `JsonSyntaxException` and the whole advancement
//! file is dropped with a stack trace; the port answers
//! `criterion.refusal.missing_count` with the trigger that wanted it. Same
//! outcome (the row does not load), readable cause.
//!
//! **Nothing here touches the host.** No world, no player, no packet, no clock:
//! a `Site` is a row of facts and a guard is arithmetic on numbers a caller
//! already has. That is what lets the whole module be tested without a game —
//! and `mod tests` below compares this module's tables with the engine's
//! `TREE`, so the two cannot drift apart.

pub mod criterion;
pub mod listener;
pub mod site;
pub mod trigger;

pub use criterion::{Argument, Field, Fired, Instance};
pub use listener::{ADAPTERS, Adapter, Listeners, adapter};
pub use site::{Audience, Guard, Repeats, Site, SITES, SITE_COUNT};
pub use trigger::{Decl, TRIGGERS};

/// The 16 triggers `AdvancementTriggers.java:27-42` constructs and `:47-65`
/// registers. Kept next to the table so a row added without the count shows up
/// as a failing test.
pub const TRIGGER_COUNT: usize = 16;

/// The criteria the generated data holds: 73 across 62 advancements, of which
/// 71 name one of the 16 triggers and 2 name vanilla `minecraft:placed_block`.
pub const CRITERIA_IN_TREE: usize = 73;

/// The criteria that name a vanilla trigger instead of one of the 16 — the two
/// of `production/post_and_stash` (`"condition": "minecraft:block_state_property"`).
pub const VANILLA_CRITERIA: usize = 2;

#[cfg(test)]
mod tests {
    use crate::advancements::condition::Condition;
    use crate::advancements::state::Event;
    use crate::advancements::tree::TREE;

    use super::criterion::Instance;
    use super::trigger::Trigger;
    use super::*;

    /// The criteria of the engine's own table, counted per trigger, plus the
    /// vanilla ones under [`VANILLA`].
    ///
    /// This is the same walk `tree.rs` does row by row, read from
    /// `Condition` — so the count is not a number retyped from a comment: it is
    /// re-derived from the 62 rows on every test run.
    const VANILLA: &str = "minecraft:placed_block";

    fn criteria_of_the_tree() -> Vec<(&'static str, usize)> {
        let mut counts: Vec<(&'static str, usize)> = Vec::new();
        let mut add = |key: &'static str, how_many: usize| {
            match counts.iter_mut().find(|(name, _)| *name == key) {
                Some((_, count)) => *count += how_many,
                None => counts.push((key, how_many)),
            }
        };
        // A `Happened`/`HappenedAll`/`HappenedAny` element names one criterion.
        fn add_events(
            add: &mut impl FnMut(&'static str, usize),
            events: &'static [Event],
        ) {
            for event in events {
                match Trigger::of_event(event) {
                    Some(trigger) => add(trigger.bare(), 1),
                    // Vanilla's `placed_block`, which is not one of the 16.
                    None => add(VANILLA, 1),
                }
            }
        }
        for advancement in TREE {
            match advancement.condition {
                Condition::Population { .. } => add(Trigger::ColonyPopulation.bare(), 1),
                Condition::Army { .. } => add(Trigger::ArmyPopulation.bare(), 1),
                Condition::Built { .. } => add(Trigger::CompleteBuildRequest.bare(), 1),
                Condition::BuiltAll(huts) => {
                    add(Trigger::CompleteBuildRequest.bare(), huts.len())
                }
                // One event, one criterion: the `Happened` arm is `add_events`'s
                // body for a single event, written out because a one-element
                // `&'static [Event]` would need a static to point at.
                Condition::Happened(event) => match Trigger::of_event(&event) {
                    Some(trigger) => add(trigger.bare(), 1),
                    None => add(VANILLA, 1),
                },
                Condition::HappenedAll(events) => add_events(&mut add, events),
                Condition::HappenedAny(events) => add_events(&mut add, events),
            }
        }
        counts
    }

    #[test]
    fn the_three_counts_agree_with_the_tables_they_count() {
        assert_eq!(super::TRIGGER_COUNT, TRIGGERS.len());
        assert_eq!(super::TRIGGER_COUNT, Trigger::ALL.len());
        assert_eq!(super::SITE_COUNT, SITES.len());
        let mod_criteria: usize = Trigger::ALL.iter().map(|trigger| trigger.criteria()).sum();
        assert_eq!(mod_criteria + super::VANILLA_CRITERIA, super::CRITERIA_IN_TREE);
        assert_eq!(mod_criteria, 71);
    }

    #[test]
    fn the_criteria_of_the_generated_data_are_too() {
        // The strongest check of the module: the count carried by each trigger's
        // row must equal the number of criteria the engine's 62 rows really
        // spend on it. `tree.rs` and the datagen JSON agree, so this pins
        // `Decl::criteria` to both.
        let counted = criteria_of_the_tree();
        for (name, count) in &counted {
            if *name == VANILLA {
                assert_eq!(*count, super::VANILLA_CRITERIA);
                continue;
            }
            let trigger = Trigger::from_id(&format!("{}:{}", trigger::NAMESPACE, name))
                .expect("a trigger of this table");
            assert_eq!(
                trigger.criteria(),
                *count,
                "`{name}`: the table says {}, the tree spends {count}",
                trigger.criteria()
            );
        }
        // And every trigger the tree names was compared, not just the ones the
        // walk happened to reach first.
        for trigger in Trigger::ALL {
            if trigger.criteria() == 0 {
                continue;
            }
            assert!(
                counted.iter().any(|(name, _)| *name == trigger.bare()),
                "`{}` has criteria in the table and none in the tree",
                trigger.bare()
            );
        }
    }

    #[test]
    fn the_one_trigger_the_data_never_names_is_the_one_with_no_row() {
        let named: Vec<&str> = criteria_of_the_tree()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert!(!named.contains(&Trigger::OpenGuiWindow.bare()));
        assert!(named.contains(&Trigger::CompleteBuildRequest.bare()));
        assert_eq!(Trigger::OpenGuiWindow.criteria(), 0);
        // Registered all the same: `AdvancementTriggers.java:30` and `:52`.
        assert_eq!(Trigger::OpenGuiWindow.field(), "OPEN_GUI_WINDOW");
    }

    #[test]
    fn a_trigger_the_tree_names_is_a_trigger_something_fires() {
        for (name, _) in criteria_of_the_tree() {
            if name == VANILLA {
                continue;
            }
            let trigger = Trigger::from_id(&format!("{}:{}", trigger::NAMESPACE, name))
                .expect("a trigger of this table");
            assert!(
                site::sites_of(trigger).next().is_some(),
                "`{name}` has rows and no call site: no advancement could ever be granted"
            );
        }
    }

    #[test]
    fn every_narrowed_row_of_the_engine_can_be_read_by_this_module() {
        // Each trigger with a `conditions` key must accept the object its own
        // `keys` announce — the two tables are compared, not assumed.
        for trigger in Trigger::ALL {
            if trigger.keys().is_empty() {
                continue;
            }
            let mut fields: Vec<(&'static str, Field)> = Vec::new();
            for key in trigger.keys() {
                let value = match *key {
                    "population_count" | "level" | "crafting_size" => Field::Number(1),
                    "items" => Field::Texts(&["minecraft:oak_door"]),
                    _ => Field::Text("townhall"),
                };
                fields.push((key, value));
            }
            let instance = Instance::from_fields(trigger, &fields).unwrap_or_else(|refusal| {
                panic!("{:?}: {refusal}", trigger)
            });
            // And the object it serializes back carries the same keys.
            let written: Vec<&'static str> =
                instance.to_fields().iter().map(|(key, _)| *key).collect();
            assert_eq!(written.as_slice(), trigger.keys(), "{trigger:?}");
        }
    }

    #[test]
    fn the_ledger_names_every_trigger_and_both_documents_are_there() {
        // `include_str!` fails the build if a document is deleted, and the loop
        // fails the test if a trigger is dropped from it.
        let report = include_str!("RAPPORT.md");
        let gaps = include_str!("MANQUANT.md");
        for trigger in Trigger::ALL {
            assert!(
                report.contains(trigger.bare()),
                "`{}` is missing from RAPPORT.md",
                trigger.bare()
            );
        }
        assert!(gaps.contains("## "), "MANQUANT.md has no numbered entry");
        assert!(gaps.len() > 2_000, "MANQUANT.md is too short to be a ledger");
        assert!(report.len() > 2_000, "RAPPORT.md is too short to be a report");
    }
}
