//! The global research factory: twelve slots become a row of the shared tree.
//!
//! Java reference: `api/research/factories/IGlobalResearchFactory.java` (119
//! lines) and its only implementation `core/research/GlobalResearchFactory.java`
//! (254). The interface's argument-list overload is `:20-87`; the constructor it
//! ends in is `GlobalResearch`'s (`core/research/GlobalResearch.java:127-153`).
//!
//! # The twelve slots, in the order the interface reads them
//!
//! | Slot | Type | Field | Line |
//! | --- | --- | --- | --- |
//! | 0 | `ResourceLocation` | `id` | `:27-30` |
//! | 1 | `ResourceLocation` | `parent` | `:32-35` |
//! | 2 | `ResourceLocation` | `branch` | `:37-40` |
//! | 3 | `TranslatableContents` | `name` | `:42-45` |
//! | 4 | `TranslatableContents` | `subtitle` | `:47-50` |
//! | 5 | `Integer` | `depth` | `:52-55` |
//! | 6 | `Integer` | `sortOrder` | `:57-60` |
//! | 7 | `Boolean` | `onlyChild` | `:62-65` |
//! | 8 | `Boolean` | `hidden` | `:67-70` |
//! | 9 | `Boolean` | `autostart` | `:72-75` |
//! | 10 | `Boolean` | `instant` | `:77-80` |
//! | 11 | `Boolean` | `immutable` | `:82-85` |
//!
//! **`onlyChild` is the row's own `exclusiveChildResearch`.** The loader fills slot
//! 7 from the child's JSON field of that name (`ResearchListener.java:280`, the
//! `RESEARCH_EXCLUSIVE_CHILD_PROP` argument), and `canResearch` reads it off the
//! **parent** row (`GlobalResearch.java:164-165`, `parentResearch.hasOnlyChild()`)
//! — which is `research::tree::Flags::EXCLUSIVE` and `gate::may_start`'s fourth
//! rule. One field, two names, and the port keeps the loader's: the flag sits on
//! the row that declares it.
//!
//! # The fifth premise: a root cannot come through here
//!
//! Slot 1 is checked with `context[1] instanceof ResourceLocation`
//! (`:32-35`), so a **root** — whose parent is `null` — is refused as a type
//! error, although the typed overload documents `parent` as "or null if not"
//! (`:93`). `deserialize` sidesteps it by calling the twelve-argument overload
//! directly (`GlobalResearchFactory.java:138`). [`read`] keeps Java's check and so
//! refuses every one of the 19 roots; [`Global::of`] emits `Fact::Null` there and
//! a test walks all 217 rows to show exactly which 19 stop at slot 1. Nothing is
//! lost: the table already holds every row, and [`Global::verify`] answers with
//! it.
//!
//! # What the port does not carry
//!
//! The two text slots become translation **keys** (`Fact::Text`): the SDK has no
//! text component, and the table drops `name` and `subtitle` as content
//! (`research::tree` says why). They are kept here because the factory is the one
//! place they arrive, and [`Global::verify`] ignores them: a key changes no
//! decision. The broken serialiser is not ported at all — premise 3 in
//! `mod.rs` has the three lines that make it unusable.

use crate::research::branch::Branch;
use crate::research::tree::{Flags, Research, Tree};
use crate::research_api::registry::{branch_id, research_id};

use super::{agree, branch_of, resource_path, wrong, Fact, Factory, FactoryError, DEPTH_CEILING};

/// One global research, as the twelve slots declare it.
///
/// `PartialEq` is derived so a test can ask the round-trip question: the same row,
/// declared and read back, is the same value.
#[derive(Clone, Debug, PartialEq)]
pub struct Global {
    /// The path, `civilian/keen` — Java holds `minecolonies:civilian/keen` and the
    /// table keys by the path (`research::tree::Research::id`).
    pub id: String,
    /// `parentResearch`; `None` only for a root, which cannot be declared here.
    pub parent: Option<String>,
    pub branch: Branch,
    /// The `name` key (`GlobalResearchFactory.java:74`). The loader defaults it to
    /// `com.<namespace>.research.<path with / and space as dots>.name`
    /// (`ResearchListener.java:35-36`, used at `:276`), so `civilian/keen` is
    /// `com.minecolonies.research.civilian.keen.name`.
    pub name: String,
    /// The `subtitle` key, `""` by default (`ResearchListener.java:65`, `:277`);
    /// `research::tree` counts 115 of the 217 shipped rows carrying one.
    pub subtitle: String,
    /// `researchLevel`, 1 to 6.
    pub depth: u8,
    /// `sortOrder`, 1000 when the file says nothing (`ResearchListener.java:279`).
    pub sort: u16,
    /// The five booleans, as the tree holds them.
    pub flags: Flags,
}

/// Read the twelve slots — `getNewInstance(controller, token, context…)`
/// (`IGlobalResearchFactory.java:20-87`), in Java's order of checks.
///
/// Java stops at the first slot of the wrong class and throws; the port returns
/// [`FactoryError::WrongType`] with the slot number, and refuses a value that is
/// the right class and still unusable (a depth above [`DEPTH_CEILING`], a branch
/// this port has no branch for, a sort order a `u16` cannot hold).
pub fn read(facts: &[Fact]) -> Result<Global, FactoryError> {
    Factory::Global.check(facts)?;

    let id = match &facts[0] {
        Fact::Id(text) => path(text, 0)?,
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Global,
                slot: 0,
            })
        }
        _ => return Err(wrong(Factory::Global, 0, facts, "a resource location")),
    };
    let parent = match &facts[1] {
        Fact::Id(text) => Some(path(text, 1)?),
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Global,
                slot: 1,
            })
        }
        _ => return Err(wrong(Factory::Global, 1, facts, "a resource location")),
    };
    let branch = match &facts[2] {
        Fact::Id(text) => branch_of(text, 2)?,
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Global,
                slot: 2,
            })
        }
        _ => return Err(wrong(Factory::Global, 2, facts, "a resource location")),
    };
    let name = match &facts[3] {
        Fact::Text(text) => text.clone(),
        _ => return Err(wrong(Factory::Global, 3, facts, "a translation key")),
    };
    let subtitle = match &facts[4] {
        Fact::Text(text) => text.clone(),
        _ => return Err(wrong(Factory::Global, 4, facts, "a translation key")),
    };
    let depth = match &facts[5] {
        Fact::Int(value) => u8::try_from(*value)
            .ok()
            .filter(|depth| (1..=DEPTH_CEILING).contains(depth))
            .ok_or(FactoryError::OutOfRange {
                field: "depth",
                value: i64::from(*value),
            })?,
        _ => return Err(wrong(Factory::Global, 5, facts, "an int")),
    };
    let sort = match &facts[6] {
        Fact::Int(value) => u16::try_from(*value).map_err(|_| FactoryError::OutOfRange {
            field: "sortOrder",
            value: i64::from(*value),
        })?,
        _ => return Err(wrong(Factory::Global, 6, facts, "an int")),
    };

    let mut flags = Flags::NONE;
    for (slot, flag) in [
        (7, Flags::EXCLUSIVE),
        (8, Flags::HIDDEN),
        (9, Flags::AUTOSTART),
        (10, Flags::INSTANT),
        (11, Flags::IMMUTABLE),
    ] {
        match &facts[slot] {
            Fact::Bool(set) => {
                if *set {
                    flags = flags.with(flag);
                }
            }
            _ => return Err(wrong(Factory::Global, slot, facts, "a boolean")),
        }
    }

    Ok(Global {
        id,
        parent,
        branch,
        name,
        subtitle,
        depth,
        sort,
        flags,
    })
}

/// One resource-location slot as the path this port keys by.
fn path(text: &str, slot: usize) -> Result<String, FactoryError> {
    resource_path(text)
        .map(str::to_string)
        .ok_or(FactoryError::NotAnId {
            slot,
            text: text.to_string(),
        })
}

impl Global {
    /// The declaration a shipped row would give: the inverse of [`read`], less the
    /// two text slots the table does not carry.
    ///
    /// A root emits [`Fact::Null`] at slot 1, which is the only value Java's check
    /// can see, so a root's own facts are refused by [`read`] — the round-trip test
    /// in this module's tests is what pins that.
    pub fn of(research: &Research) -> Global {
        Global {
            id: research.id.to_string(),
            parent: research.parent.map(str::to_string),
            branch: research.branch,
            name: String::new(),
            subtitle: String::new(),
            depth: research.depth,
            sort: research.sort,
            flags: research.flags,
        }
    }

    /// The twelve slots this declaration would write, as Java spells a resource
    /// location: `minecolonies:civilian/keen`, `minecolonies:civilian`
    /// (`GlobalResearchFactory.java:72-73`, and `LocalResearchFactory.java:50-51`
    /// for the same format).
    pub fn facts(&self) -> Vec<Fact> {
        vec![
            Fact::Id(research_id(&self.id)),
            match &self.parent {
                Some(parent) => Fact::Id(research_id(parent)),
                None => Fact::Null,
            },
            Fact::Id(branch_id(self.branch)),
            Fact::Text(self.name.clone()),
            Fact::Text(self.subtitle.clone()),
            Fact::Int(i32::from(self.depth)),
            Fact::Int(i32::from(self.sort)),
            Fact::Bool(self.flags.exclusive_child()),
            Fact::Bool(self.flags.hidden()),
            Fact::Bool(self.flags.autostarts()),
            Fact::Bool(self.flags.instant()),
            Fact::Bool(self.flags.immutable()),
        ]
    }

    /// The row this declaration stands for, **and the refusal that says so** when
    /// it stands for another.
    ///
    /// Java's `deserialize` builds whatever the tag says and `addResearch` puts it
    /// in the map, where a second row with one id only logs "Duplicate research
    /// key" and overwrites (`GlobalResearchTree.java:109-114`). This port's table
    /// is compiled in, so it is the authority: a declaration that contradicts it
    /// is [`FactoryError::Disagrees`], field by field, not an overwrite.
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
            "parent",
            self.parent.clone().unwrap_or_default(),
            research.parent.unwrap_or_default().to_string(),
        )?;
        agree(
            &self.id,
            "depth",
            self.depth.to_string(),
            research.depth.to_string(),
        )?;
        agree(
            &self.id,
            "sortOrder",
            self.sort.to_string(),
            research.sort.to_string(),
        )?;
        agree(
            &self.id,
            "flags",
            flags_text(self.flags),
            flags_text(research.flags),
        )?;
        Ok(research)
    }
}

/// The five flags as the letters the table's own encoding uses — `h` `hidden`,
/// `a` `autostart`, `i` `instant`, `n` `no-reset`, `x` `exclusiveChildResearch`
/// (`research::tree`'s field list), concatenated in that order.
pub fn flags_text(flags: Flags) -> String {
    let mut text = String::new();
    for (set, letter) in [
        (flags.hidden(), 'h'),
        (flags.autostarts(), 'a'),
        (flags.instant(), 'i'),
        (flags.immutable(), 'n'),
        (flags.exclusive_child(), 'x'),
    ] {
        if set {
            text.push(letter);
        }
    }
    text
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

    /// The twelve slots in Java's order, read once, with every field checked —
    /// including the two text slots, which the table does not carry.
    #[test]
    fn the_twelve_slots_are_read_in_java_order() {
        let facts = vec![
            Fact::Id("minecolonies:civilian/swift".into()),
            Fact::Id("minecolonies:civilian/agile".into()),
            Fact::Id("minecolonies:civilian".into()),
            Fact::Text("com.minecolonies.research.name.swift".into()),
            Fact::Text("com.minecolonies.research.subtitle.swift".into()),
            Fact::Int(5),
            Fact::Int(1000),
            Fact::Bool(false),
            Fact::Bool(true),
            Fact::Bool(false),
            Fact::Bool(false),
            Fact::Bool(false),
        ];
        let global = read(&facts).expect("twelve slots read");
        assert_eq!(global.id, "civilian/swift");
        assert_eq!(global.parent.as_deref(), Some("civilian/agile"));
        assert_eq!(global.branch, Branch::Civilian);
        assert_eq!(global.name, "com.minecolonies.research.name.swift");
        assert_eq!(global.subtitle, "com.minecolonies.research.subtitle.swift");
        assert_eq!(global.depth, 5);
        assert_eq!(global.sort, 1000);
        assert_eq!(flags_text(global.flags), "h");
    }

    /// Every one of the 217 rows round-trips through the twelve slots **except the
    /// 19 roots**, which cannot: slot 1 demands a `ResourceLocation` and a root's
    /// parent is `null` (`IGlobalResearchFactory.java:32-35`).
    #[test]
    fn every_child_row_round_trips_and_every_root_stops_at_slot_one() {
        let tree = tree();
        let (mut children, mut roots) = (0, 0);
        for research in tree.all() {
            let declared = Global::of(research);
            let back = read(&declared.facts());
            if research.is_root() {
                roots += 1;
                assert_eq!(
                    back,
                    Err(FactoryError::Null {
                        factory: Factory::Global,
                        slot: 1,
                    }),
                    "{} is a root",
                    research.id
                );
            } else {
                children += 1;
                assert_eq!(back, Ok(declared.clone()), "{}", research.id);
                assert_eq!(declared.verify(&tree).map(|row| row.id), Ok(research.id));
            }
        }
        assert_eq!((children, roots), (RESEARCH_COUNT - 19, 19));
    }

    /// The root case, named on one row: `unlockable/stringmesh` is a root, and no
    /// twelve-slot call can express it — the typed overload is the only way, and
    /// `deserialize` uses that one (`GlobalResearchFactory.java:138`).
    #[test]
    fn a_root_has_no_twelve_slot_form() {
        let mesh = row("unlockable/stringmesh");
        assert!(mesh.is_root());
        let facts = Global::of(&mesh).facts();
        assert_eq!(facts[1], Fact::Null, "Java's null parent");
        assert_eq!(
            read(&facts),
            Err(FactoryError::Null {
                factory: Factory::Global,
                slot: 1,
            })
        );
        // The row itself is there, and `verify` on a declaration built from it
        // (the typed path) answers with it.
        assert_eq!(
            Global::of(&mesh).verify(&tree()).map(|row| row.id),
            Ok(mesh.id)
        );
    }

    /// The five booleans are the five flags, in the order 7..11, and `flags_text`
    /// spells them the way the table does. `combat/regeneration` really carries
    /// `x` and a sort order of 2 (`tree::TABLE`, row 533).
    #[test]
    fn the_five_booleans_are_the_five_flags() {
        let regeneration = row("combat/regeneration");
        let declared = Global::of(&regeneration);
        assert_eq!(declared.sort, 2);
        assert_eq!(flags_text(declared.flags), "x");
        assert_eq!(
            read(&declared.facts()),
            Ok(declared.clone()),
            "the exclusive flag survives the round trip"
        );

        let mut facts = declared.facts();
        facts[7] = Fact::Bool(false);
        facts[8] = Fact::Bool(true);
        facts[9] = Fact::Bool(true);
        facts[10] = Fact::Bool(true);
        facts[11] = Fact::Bool(true);
        let all = read(&facts).expect("five flags read");
        assert_eq!(flags_text(all.flags), "hain");
        assert_eq!(all.flags, Flags::HIDDEN.with(Flags::AUTOSTART).with(Flags::INSTANT).with(Flags::IMMUTABLE));
    }

    /// A declaration that contradicts the table is refused in the field it
    /// contradicts — where Java would overwrite the row and log one line.
    #[test]
    fn a_declaration_that_contradicts_the_table_is_refused() {
        let tree = tree();
        let swift = Global::of(&row("civilian/swift"));

        let mut deeper = swift.clone();
        deeper.depth = 4;
        assert_eq!(
            deeper.verify(&tree),
            Err(FactoryError::Disagrees {
                id: "civilian/swift".into(),
                field: "depth",
                declared: "4".into(),
                shipped: "5".into(),
            })
        );

        let mut elsewhere = swift.clone();
        elsewhere.branch = Branch::Combat;
        assert_eq!(
            elsewhere.verify(&tree).map(|row| row.id),
            Err(FactoryError::Disagrees {
                id: "civilian/swift".into(),
                field: "branch",
                declared: "combat".into(),
                shipped: "civilian".into(),
            })
        );

        let gone = Global {
            id: "civilian/nope".into(),
            ..swift
        };
        assert_eq!(
            gone.verify(&tree),
            Err(FactoryError::UnknownRow {
                id: "civilian/nope".into()
            })
        );
    }

    /// A slot of the wrong class names the slot, and the two numbers the port
    /// cannot hold are refused rather than truncated.
    #[test]
    fn a_wrong_slot_and_a_number_out_of_range_are_named() {
        let swift = Global::of(&row("civilian/swift"));
        let mut facts = swift.facts();
        facts[3] = Fact::Int(1);
        assert_eq!(
            read(&facts),
            Err(FactoryError::WrongType {
                factory: Factory::Global,
                slot: 3,
                wanted: "a translation key",
                found: "an int",
            })
        );

        for bad in [0, 7, -1] {
            let mut facts = swift.facts();
            facts[5] = Fact::Int(bad);
            assert_eq!(
                read(&facts),
                Err(FactoryError::OutOfRange {
                    field: "depth",
                    value: i64::from(bad),
                }),
                "depth {bad}"
            );
        }

        let mut facts = swift.facts();
        facts[6] = Fact::Int(70_000);
        assert_eq!(
            read(&facts),
            Err(FactoryError::OutOfRange {
                field: "sortOrder",
                value: 70_000,
            })
        );

        let mut facts = swift.facts();
        facts[2] = Fact::Id("othermod:civilian".into());
        assert_eq!(
            read(&facts),
            Err(FactoryError::UnknownBranch {
                tag: "othermod:civilian".into()
            })
        );
        let mut facts = swift.facts();
        facts[0] = Fact::Id("civilian:".into());
        assert_eq!(
            read(&facts),
            Err(FactoryError::NotAnId {
                slot: 0,
                text: "civilian:".into(),
            })
        );
    }
}
