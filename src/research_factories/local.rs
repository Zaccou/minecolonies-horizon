//! The local research factory: five slots become one colony's record of a run.
//!
//! Java reference: `api/research/factories/ILocalResearchFactory.java` (57 lines)
//! and `core/research/LocalResearchFactory.java` (104). The argument-list overload
//! is `:19-45`; the constructor it ends in is `LocalResearch`'s
//! (`core/research/LocalResearch.java:48-53`).
//!
//! # The five slots, and the three that are read
//!
//! | Slot | Type | Read as | Line |
//! | --- | --- | --- | --- |
//! | 0 | `ResourceLocation` | `id` | `:26-29` |
//! | 1 | — | **nothing** | — |
//! | 2 | `ResourceLocation` | `branch` | `:31-34` |
//! | 3 | — | **nothing** | — |
//! | 4 | `Integer` | `depth` | `:36-39` |
//!
//! The two unread slots are not a porting gap: Java tests `context[0]`,
//! `context[2]` and `context[4]` and never looks at 1 or 3, and nothing in the
//! tree says what they were meant to hold (the shape mirrors the global one, whose
//! slots 1 and 4 are the parent and the subtitle). The port does not guess — a
//! test fills both with values of two other classes and reads the same record.
//!
//! # What the record is, and what it is not
//!
//! `LocalResearch` has **five** fields — `id`, `branch`, `depth`, `state`,
//! `progress` (`:19-39`) — and this factory fills three of them. `state` stays
//! null and `progress` zero (`:48-53`), and `deserialize` sets both afterwards
//! (`:68-70`). So [`Local`] carries the three the door is for, and the two a run
//! earns are `research::progress::Progress`'s: `Progress::record` is the call that
//! writes all five. Duplicating the state here would give a record two states.
//!
//! # The refusal Java does not make
//!
//! `deserialize` builds a record from whatever the tag says — no branch check, no
//! depth check, no "does this research still exist" — and `LocalResearchTree`
//! files it under the branch it read, re-keying a `minecraft` namespace on the way
//! (`LocalResearchTree.java:365-383`). That is how a save ends up carrying a run
//! for a research a data pack removed: `Progress::unknown` reports those ids and
//! `research_api::local::record` answers `None` for them. [`Local::verify`] is the
//! check the factory does not do, so a caller can refuse the record at the door
//! instead of discovering it three modules later.

use crate::research::branch::Branch;
use crate::research::tree::{Research, Tree};
use crate::research_api::registry::{branch_id, research_id};

use super::{agree, branch_of, resource_path, wrong, Fact, Factory, FactoryError, DEPTH_CEILING};

/// One colony's record of one research, as the door declares it: the three fields
/// the five slots carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    /// The path, `civilian/keen`; Java holds `minecolonies:civilian/keen`.
    pub id: String,
    pub branch: Branch,
    pub depth: u8,
}

/// Read the five slots — `getNewInstance(controller, token, context…)`
/// (`ILocalResearchFactory.java:19-45`).
///
/// The length guard counts **five**, not the three `PARAMS_LOCAL_RESEARCH`
/// declares (`Constants.java:41`): with three arguments Java passes its guard and
/// then throws on `context[4]`, so the documented minimum is the crash. Premise 1
/// in `mod.rs` has the two lines.
pub fn read(facts: &[Fact]) -> Result<Local, FactoryError> {
    Factory::Local.check(facts)?;

    let id = match &facts[0] {
        Fact::Id(text) => resource_path(text)
            .map(str::to_string)
            .ok_or(FactoryError::NotAnId {
                slot: 0,
                text: text.to_string(),
            })?,
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Local,
                slot: 0,
            })
        }
        _ => return Err(wrong(Factory::Local, 0, facts, "a resource location")),
    };
    // Slots 1 and 3 are read by nobody (`:19-45`), so they are not inspected.
    let branch = match &facts[2] {
        Fact::Id(text) => branch_of(text, 2)?,
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Local,
                slot: 2,
            })
        }
        _ => return Err(wrong(Factory::Local, 2, facts, "a resource location")),
    };
    let depth = match &facts[4] {
        Fact::Int(value) => u8::try_from(*value)
            .ok()
            .filter(|depth| (1..=DEPTH_CEILING).contains(depth))
            .ok_or(FactoryError::OutOfRange {
                field: "depth",
                value: i64::from(*value),
            })?,
        _ => return Err(wrong(Factory::Local, 4, facts, "an int")),
    };

    Ok(Local { id, branch, depth })
}

impl Local {
    /// The declaration a shipped row would give — the inverse of [`read`], for the
    /// three slots that carry something.
    pub fn of(research: &Research) -> Local {
        Local {
            id: research.id.to_string(),
            branch: research.branch,
            depth: research.depth,
        }
    }

    /// The five slots this record would write, in Java's spelling of a resource
    /// location (`LocalResearchFactory.java:50-51`), with slots 1 and 3 left
    /// `null` because no reader says what they hold.
    pub fn facts(&self) -> Vec<Fact> {
        vec![
            Fact::Id(research_id(&self.id)),
            Fact::Null,
            Fact::Id(branch_id(self.branch)),
            Fact::Null,
            Fact::Int(i32::from(self.depth)),
        ]
    }

    /// The row this record stands for, and the refusal that says why a record can
    /// stand for none.
    ///
    /// A record whose row moved branch is a real case: `civilian/moq` is a
    /// **technology** research filed under `civilian/` (`tree::TABLE`, row 450),
    /// and a save written before that move still names the old branch. Java keeps
    /// the record — it reaches `addResearch(research.getBranch(), research)` at the
    /// end whatever happened (`LocalResearchTree.java:413`) — but because the row is
    /// not found, it skips its finished effects in silence (`:390-410`, "Progress on
    /// this research may be reset"). The port refuses the record at the door
    /// instead, because the record's own branch is what a run's length is computed
    /// from (`Progress::advance` reads `branch::ticks_of(&local.branch,
    /// local.depth)`) and a wrong branch is a wrong length.
    pub fn verify<'a>(&self, tree: &'a Tree) -> Result<&'a Research, FactoryError> {
        let research = tree.get(&self.id).ok_or_else(|| FactoryError::UnknownRow {
            id: self.id.clone(),
        })?;
        agree(
            &self.id,
            "branch",
            self.branch.path().to_string(),
            research.branch.path().to_string(),
        )?;
        agree(
            &self.id,
            "depth",
            self.depth.to_string(),
            research.depth.to_string(),
        )?;
        Ok(research)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::RESEARCH_COUNT;

    fn tree() -> Tree {
        Tree::load().expect("the shipped table loads")
    }

    fn row(id: &str) -> Research {
        tree()
            .get(id)
            .unwrap_or_else(|| panic!("{id} exists"))
            .clone()
    }

    /// Five slots read, four refused: the count is the five reads, not the three
    /// `PARAMS_LOCAL_RESEARCH` declares.
    #[test]
    fn the_guard_counts_the_five_slots() {
        for found in 0..5 {
            assert_eq!(
                read(&vec![Fact::Null; found]),
                Err(FactoryError::TooFewArguments {
                    factory: Factory::Local,
                    wanted: 5,
                    found,
                }),
                "{found} arguments"
            );
        }
        let swift = row("civilian/swift");
        assert_eq!(read(&Local::of(&swift).facts()), Ok(Local::of(&swift)));
    }

    /// Slots 1 and 3 are read by nobody, so two values of two other classes change
    /// nothing — a `Bool` at 1 and a `Text` at 3.
    #[test]
    fn the_two_slots_nobody_reads_are_ignored() {
        let swift = row("civilian/swift");
        let mut facts = Local::of(&swift).facts();
        facts[1] = Fact::Bool(true);
        facts[3] = Fact::Text("ignored".into());
        assert_eq!(read(&facts), Ok(Local::of(&swift)));
        // And a slot that *is* read still refuses when it is wrong.
        facts[4] = Fact::Text("five".into());
        assert_eq!(
            read(&facts),
            Err(FactoryError::WrongType {
                factory: Factory::Local,
                slot: 4,
                wanted: "an int",
                found: "a translation key",
            })
        );
    }

    /// Every one of the 217 rows round-trips, roots included: a colony can run a
    /// root research, so unlike the global door this one has no root case.
    #[test]
    fn every_row_round_trips_including_the_roots() {
        let tree = tree();
        let mut roots = 0;
        for research in tree.all() {
            let declared = Local::of(research);
            assert_eq!(read(&declared.facts()), Ok(declared.clone()), "{}", research.id);
            assert_eq!(declared.verify(&tree).map(|row| row.id), Ok(research.id));
            if research.is_root() {
                roots += 1;
            }
        }
        assert_eq!(roots, 19);
        assert_eq!(tree.len(), RESEARCH_COUNT);
    }

    /// A record that contradicts the table is refused in the field it contradicts,
    /// and `civilian/moq` is the row where the branch is the one that moves: it is
    /// a technology research whose file sits under `civilian/`.
    #[test]
    fn a_record_that_contradicts_the_table_is_refused() {
        let tree = tree();
        let moq = row("civilian/moq");
        assert_eq!(moq.branch, Branch::Technology);

        let mut misfiled = Local::of(&moq);
        misfiled.branch = Branch::Civilian;
        assert_eq!(
            misfiled.verify(&tree).map(|row| row.id),
            Err(FactoryError::Disagrees {
                id: "civilian/moq".into(),
                field: "branch",
                declared: "civilian".into(),
                shipped: "technology".into(),
            })
        );

        let mut deeper = Local::of(&moq);
        deeper.depth = 2;
        assert_eq!(
            deeper.verify(&tree).map(|row| row.id),
            Err(FactoryError::Disagrees {
                id: "civilian/moq".into(),
                field: "depth",
                declared: "2".into(),
                shipped: "3".into(),
            })
        );

        let gone = Local {
            id: "civilian/gone".into(),
            ..Local::of(&moq)
        };
        assert_eq!(
            gone.verify(&tree),
            Err(FactoryError::UnknownRow {
                id: "civilian/gone".into()
            })
        );
    }
}
