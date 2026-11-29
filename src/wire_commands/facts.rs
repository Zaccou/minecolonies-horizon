//! The numbers a colony answers with, and where each one comes from.
//!
//! Java has no single record for them: the level is the **town hall's** building
//! level (`ICommonBuilding.java:20` — MineColonies has no colony level of its
//! own, `crate::colony::colonie` says so and keeps the same two bounds), the
//! citizen count is `ICitizenManager.getCurrentCitizenCount`
//! (`ICitizenManager.java:109`), the building count is the building manager's map
//! (`RegisteredStructureManager.java:515`) and the running researches are the
//! colony's `inProgress` set (`LocalResearchTree.java:41`, `:127`). This module
//! reads all four off records that already exist. The four numbers stay
//! unrendered: the wording is `commands::reply`'s, and this crate does not own
//! that file. The one line this module words itself is the per-citizen roster
//! ([`citizen_lines`]), because it has to reach the attachment the record's
//! `entity` key names.
//!
//! **Progress is study actions, not ticks.** `LocalResearch.progress` counts one
//! per pass of `EntityAIWorkResearcher` (`LocalResearch.java:39`, `:56-75`, one
//! pass per 1 200 ticks); [`Running::done`] is that number and [`Known::total`]
//! is [`crate::research::Branch::ticks`] for the research's depth, so the two are
//! comparable and neither is a wall clock.
//!
//! **A record the tree does not know keeps its progress and loses its total.**
//! Java keeps such a record when a data pack removes a research and warns about
//! it (`LocalResearchTree.java:359-410`); [`Running::known`] is `None` there
//! rather than a total of zero, which would read as "finished".

use crate::colony::Colony;
use crate::jobs::Job;
use crate::research::{Branch, Progress, Tree};
use crate::wire_tick::citizen::CITIZEN;
use mod_api::{Holder, ServerHost, Text};

/// One research the colony is in the middle of, as the record keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Running {
    /// The research id, as the save holds it — `technology/softshoes`, not just
    /// its path: two branches may declare one id and the tree refuses the
    /// duplicate (`crate::research::tree::LoadError`).
    pub id: String,
    /// `LocalResearch.progress`: study actions done, **not** ticks
    /// (`LocalResearch.java:39`, `:56-75`).
    pub done: u32,
    /// What the tree says the whole job is, when the tree knows the id.
    pub known: Option<Known>,
}

/// The part of a running research only the tree can answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three reads off one `Research` row
pub struct Known {
    /// The branch the research belongs to (`Research.branch`).
    pub branch: Branch,
    /// `researchLevel`: how deep in the branch, 1 to 6.
    pub depth: u8,
    /// `Branch::ticks(depth)`: the study actions the whole research takes
    /// (`GlobalResearchBranch.java:83-86`, 72 at depth 1).
    pub total: u32,
}

/// A colony's four numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Facts {
    /// `Colony.id` (`NbtTagConstants.java:8`).
    pub id: i32,
    /// `Colony.name` (`:9`).
    pub name: String,
    /// The town hall's level, which is the colony's (`ICommonBuilding.java:20`),
    /// kept in 1..=5 by `Colony::set_level`.
    pub level: i32,
    /// `getCurrentCitizenCount` (`ICitizenManager.java:109`) — the count the
    /// record holds, not the `current/max` Java's `info` prints: the maximum is
    /// `min(housing, research, config)` (`CitizenManager.java:503-506`) and the
    /// port has no config (`MANQUANT.md` §5).
    pub citizens: usize,
    /// The building manager's map (`RegisteredStructureManager.java:515`).
    pub buildings: usize,
    /// The researches in progress, id ascending — `LocalResearchTree`'s
    /// `inProgress` set (`:41`, `:127`), which is a `HashMap` in Java and a
    /// `BTreeMap` here, so the order is stable and a test can read it.
    pub research: Vec<Running>,
    /// How many researches are finished, so "nothing running" can be told from
    /// "nothing at all".
    pub finished: usize,
}

impl Facts {
    /// The four numbers of `colony`, with the research its record says is
    /// running.
    pub fn of(colony: &Colony, research: &Progress, tree: &Tree) -> Facts {
        Facts {
            id: colony.id,
            name: colony.name.clone(),
            level: colony.level(),
            citizens: colony.citizens.len(),
            buildings: colony.buildings.len(),
            research: research
                .running()
                .map(|id| running(research, tree, id))
                .collect(),
            finished: research.finished().count(),
        }
    }
}

/// One `inProgress` record: the progress it saved, and the row the tree has for
/// it, if any.
fn running(research: &Progress, tree: &Tree, id: &str) -> Running {
    Running {
        id: id.to_owned(),
        done: research.progress_of(id),
        known: tree.get(id).map(|row| Known {
            branch: row.branch,
            depth: row.depth,
            total: row.ticks(),
        }),
    }
}

/// One line per citizen of the record, in record order: the job the hire wrote
/// on the entity the citizen names, and the last refusal its AI recorded.
///
/// `none` / `none` is the honest answer for a citizen whose record names no
/// entity, or whose entity carries no [`CITIZEN`] attachment: the record does
/// not know a job, so neither does the line. `Saved::unported` is the refusal
/// T-0044 records (`src/wire_tick/citizen.rs`) — the job whose table
/// `JobAi::for_job` refused; nothing here infers a second reason.
pub fn citizen_lines(host: &mut dyn ServerHost, colony: &Colony) -> Vec<Text> {
    colony
        .citizens
        .iter()
        .map(|citizen| {
            let saved = citizen.entity.and_then(|entity| {
                CITIZEN
                    .get_existing(host.attachments(), Holder::Entity(entity))
                    .ok()
                    .flatten()
            });
            Text::literal(format!(
                "Citizen {}: Job: {}, Refusal: {}",
                citizen.id,
                saved
                    .and_then(|value| value.job)
                    .map_or("none", Job::display),
                saved
                    .and_then(|value| value.unported)
                    .map_or("none", Job::display),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen};
    use crate::commands::reply;
    use crate::harness::FakeHost;
    use crate::research::{progress, State};
    use crate::wire_tick::citizen::Saved;
    use mod_api::{Compound, Holder, Tag};

    const OWNER: u128 = 1;
    /// A research of the shipped table, depth 1 in `technology`: 72 actions.
    const SHALLOW: &str = "technology/softshoes";

    /// `Bridgewater` at town-hall level 3, two citizens and two buildings.
    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.set_level(3);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony.citizens.push(Citizen::new(2, "Bram"));
        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttownhall", [0, 70, 0], 3));
        colony
            .buildings
            .push(Building::new("minecolonies:blockhutbuilder", [4, 70, 4], 1));
        colony
    }

    fn tree() -> Tree {
        Tree::load().expect("the shipped table loads")
    }

    /// One record of `id`, as `LocalResearchTree.writeToNBT` lays it out.
    fn unknown(id: &str, done: i32) -> Progress {
        let record = Compound::from([
            (progress::KEY_STATE.into(), Tag::Int(State::InProgress.ordinal())),
            (progress::KEY_ID.into(), Tag::String(id.into())),
            (
                progress::KEY_BRANCH.into(),
                Tag::String("technology".into()),
            ),
            (progress::KEY_PROGRESS.into(), Tag::Int(done)),
            (progress::KEY_DEPTH.into(), Tag::Int(1)),
        ]);
        Progress::from_compound(&Compound::from([(
            progress::KEY_TREE.into(),
            Tag::List(vec![Tag::Compound(record)]),
        )]))
    }

    #[test]
    fn the_four_numbers_are_the_records_own() {
        let facts = Facts::of(&colony(), &Progress::new(), &tree());
        assert_eq!(facts.id, 7);
        assert_eq!(facts.name, "Bridgewater");
        assert_eq!(facts.level, 3, "the town hall's level");
        assert_eq!(facts.citizens, 2);
        assert_eq!(facts.buildings, 2, "both records, not just the town hall");
        assert!(facts.research.is_empty());
        assert_eq!(facts.finished, 0);
    }

    #[test]
    fn a_research_in_progress_is_the_one_running_and_it_carries_its_total() {
        let tree = tree();
        let row = tree.get(SHALLOW).expect("the tree knows it");
        let mut research = Progress::new();
        research.record(row, State::InProgress, 30);

        let facts = Facts::of(&colony(), &research, &tree);
        assert_eq!(facts.research.len(), 1);
        let running = &facts.research[0];
        assert_eq!(running.id, SHALLOW);
        assert_eq!(running.done, 30, "study actions saved, not ticks");
        assert_eq!(
            running.known,
            Some(Known {
                branch: Branch::Technology,
                depth: 1,
                total: 72,
            }),
            "BASE_RESEARCH_TIME at depth 1, GlobalResearchBranch.java:83-86"
        );
        assert_eq!(facts.finished, 0);
    }

    #[test]
    fn a_finished_research_is_counted_and_never_listed_as_running() {
        let tree = tree();
        let row = tree.get(SHALLOW).expect("the tree knows it");
        let mut research = Progress::new();
        research.record(row, State::Finished, 72);

        let facts = Facts::of(&colony(), &research, &tree);
        assert!(facts.research.is_empty(), "finished is not in progress");
        assert_eq!(facts.finished, 1);
    }

    #[test]
    fn a_research_the_tree_does_not_know_keeps_its_progress_and_loses_its_total() {
        let facts = Facts::of(
            &colony(),
            &unknown("technology/gonewiththedatapack", 12),
            &tree(),
        );
        assert_eq!(facts.research.len(), 1);
        let running = &facts.research[0];
        assert_eq!(running.id, "technology/gonewiththedatapack");
        assert_eq!(running.done, 12, "the save keeps what it had");
        assert_eq!(running.known, None, "not a total of zero: that would read as done");
    }

    #[test]
    fn an_empty_colony_counts_zero_and_researches_nothing() {
        let colony = Colony::new(1, "Empty", "minecraft:overworld", [0, 0, 0], OWNER);
        let facts = Facts::of(&colony, &Progress::new(), &tree());
        assert_eq!((facts.level, facts.citizens, facts.buildings), (1, 0, 0));
        assert_eq!((facts.research.len(), facts.finished), (0, 0));
    }

    #[test]
    fn a_colony_info_line_per_citizen_names_its_job_and_refusal_in_record_order() {
        let mut host = FakeHost::new();
        let mut colony = colony();
        colony.citizens[0] = Citizen::new(1, "Ada").with_entity(1);
        // The second citizen names an entity too, but that entity carries no
        // attachment: the line must not invent a job or a refusal for it.
        colony.citizens[1] = Citizen::new(2, "Bram").with_entity(2);

        let mut refused = Saved::with_job(Job::Builder);
        refused.unported = Some(Job::Builder);
        CITIZEN
            .set(host.attachments(), Holder::Entity(1), refused)
            .expect("the attachment store answers");

        let lines: Vec<String> = citizen_lines(&mut host, &colony)
            .iter()
            .map(reply::plain)
            .collect();
        assert_eq!(
            lines,
            [
                "Citizen 1: Job: Builder, Refusal: Builder",
                "Citizen 2: Job: none, Refusal: none",
            ],
            "one line per citizen, in record order; none/none for the unattached one"
        );
    }
}
