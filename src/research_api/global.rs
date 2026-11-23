//! The queries the mod makes on the tree **every colony shares**.
//!
//! Java reference: `api/research/IGlobalResearchTree.java` (167 lines) and its
//! one implementation `core/research/GlobalResearchTree.java`.
//!
//! # What the interface is for
//!
//! Eleven of its fifteen methods are lookups, and they fall into three groups:
//! **by id** (with or without the branch — the interface says "avoid using
//! [the one without] when branch is available", `IGlobalResearchTree.java:43`),
//! **by effect** (`getEffectsForResearch`, `hasResearchEffect`,
//! `getResearchForEffect`), and **by position in the tree**
//! (`getPrimaryResearch`, the roots of one branch).
//!
//! Two are not lookups at all: `getResearchResetCosts` reads a server config
//! (`GlobalResearchTree.java:296-343`), and
//! `isResearchRequirementsFulfilled` is `all()` with a `null` guard
//! (`:209-215`).
//!
//! # The branch-keyed lookup, which the port has to spell out
//!
//! Java keeps `Map<branch, Map<id, research>>` (`:38`) and `getResearch(branch,
//! id)` is two `get`s (`:61`). The port keys its rows by id alone
//! (`research::tree::Tree::get`), because the loader refuses two rows with one
//! id — so the **only** thing the branch argument can still decide is whether the
//! row agrees with the branch the caller asked for. It can disagree: `civilian/moq`
//! is a **technology** research whose file sits in `civilian/`. [`lookup`] returns
//! `None` for the wrong branch, which is what Java's map does, and a test uses
//! exactly that row.
//!
//! # What is not here
//!
//! `addResearch`, `addBranchData`, `reset` and the two network methods are the
//! **loader's** side (`ResearchListener` and `GlobalResearchTreeMessage`), not a
//! consumer's: the port's tree is a compile-time table, so there is nothing to
//! add, reload or send. `getAutostartResearches` is a copy of a set the manager
//! keeps (`:53`, filled at `:118`) and the port's equivalent is
//! `crate::manager_06::autostart::Pending::from_tree`, which owns the whole
//! autostart loop; duplicating its filter here would give two answers to one
//! question.

use crate::research::branch::{Branch, BranchInfo};
// `cost` is private to `src/research` (`research/mod.rs:57`); `Buildings` and
// `Requirement` leave through the re-export at `research/mod.rs:65`.
use crate::research::{Buildings, Requirement};
use crate::research::effect;
use crate::research::tree::{Research, Tree, Unlock};

use super::ApiError;

/// One research, by branch **and** id — `getResearch(branch, id)`
/// (`GlobalResearchTree.java:61`).
///
/// `None` when the row exists in another branch: the branch argument is a claim
/// about the row, not a hint.
pub fn lookup<'a>(tree: &'a Tree, branch: Branch, id: &str) -> Option<&'a Research> {
    tree.get(id).filter(|research| research.branch == branch)
}

/// One research by id, on any branch — `getResearch(id)`
/// (`GlobalResearchTree.java:65-76`), the form the interface says to avoid.
///
/// Java walks a `HashMap` and returns the first branch that holds the id; the
/// order is undefined, and it can only matter if one id is in two branches, which
/// the loader refuses (`tree::LoadError::DuplicateId`). So this is `Tree::get`
/// and the note is the whole port.
pub fn lookup_any<'a>(tree: &'a Tree, id: &str) -> Option<&'a Research> {
    tree.get(id)
}

/// `hasResearch(branch, id)` (`:78-81`): the same question as [`lookup`], asked
/// for a boolean.
pub fn has(tree: &Tree, branch: Branch, id: &str) -> bool {
    lookup(tree, branch, id).is_some()
}

/// `getBranches()` (`:150-152`): the four ids, in `sortOrder` order.
///
/// Java copies whatever keys the map holds, which is the order the data was read;
/// the port's four rows are ordered by `sortOrder` (50, 100, 150, 200), which is
/// also the order the university lists them in.
///
/// # Why a `static` holds the slice
///
/// `research::BRANCHES` is a **`const`** (`src/research/branch.rs:96`), and `rustc`
/// inlines a `const` at every use site: two uses of it are two distinct promoted
/// allocations. The control run of 23/11/2026 printed exactly that — `0x55ce135cde20`
/// against `0x55ce136a9148` — so comparing the `as_ptr()` of two *uses* says nothing
/// about how many definitions exist. [`BRANCH_SLICE`] is a `static`: one pointer,
/// evaluated once, so "one slice, two names" is a claim the compiler can keep.
static BRANCH_SLICE: &[BranchInfo] = crate::research::BRANCHES;

pub fn branches() -> &'static [BranchInfo] {
    BRANCH_SLICE
}

/// `getPrimaryResearch(branch)` (`:169-179`): the roots of one branch, **sorted
/// by id**, not by `sortOrder` — the comparator is `Comparator.comparing(id)`.
///
/// A branch the tree does not hold answers an empty list (`:171-174`), and so
/// does a branch this enum does not have: there are four.
pub fn primary_of<'a>(tree: &'a Tree, branch: Branch) -> Vec<&'a Research> {
    let mut roots: Vec<&Research> = tree
        .roots()
        .filter(|research| research.branch == branch)
        .collect();
    roots.sort_by(|left, right| left.id.cmp(right.id));
    roots
}

/// `getEffectsForResearch(id)` (`:276-288`): the effects one research grants.
///
/// Java searches the branches for the id and returns the row's list, or an empty
/// list. Every shipped row grants exactly one effect (`src/research`'s count: 217
/// rows, one `Unlock` each), and the slice is returned as it is stored — the
/// caller who wants one takes `research.unlock()`.
pub fn effects_of(research: &Research) -> &[Unlock] {
    &research.effects
}

/// `getResearchForEffect(id)` (`:138-142`): every research that grants one
/// effect.
///
/// Java returns the `Set` it keeps (`:58`, filled in `addResearch`), whose order
/// is a `HashSet`'s. The port returns the rows in table order, which is stable and
/// therefore better for a test; the *set* is the same.
pub fn for_effect<'a>(tree: &'a Tree, effect: &str) -> Vec<&'a Research> {
    tree.of_effect(effect).collect()
}

/// `hasResearchEffect(id)` (`:144-148`): is any research granting this effect?
///
/// Java asks whether its `researchEffectsIds` map has the key, and that map is
/// filled from the researches, not from the effect registry — so an effect no
/// research grants answers `false`. Measured on the shipped data the two readings
/// coincide: the 106 categories of `researches/effects/` are the 106 effect ids the
/// 217 rows grant, with none left over on either side. The tree wins here, because
/// it is the question Java asks.
pub fn has_effect(tree: &Tree, effect: &str) -> bool {
    tree.of_effect(effect).next().is_some()
}

/// `isResearchRequirementsFulfilled(requirements, colony)` (`:209-215`): every
/// entry, and **an empty or absent list is fulfilled** (`:211-214`).
///
/// The `finished` closure is Java's `hasCompletedResearch` reading, including its
/// trap: a `minecolonies:research` requirement naming a research the tree does not
/// hold counts as met (`LocalResearchTree.java:74-85`), so a caller passes
/// `|id| tree.get(id).is_none() || progress.is_finished(id)`, exactly as
/// `gate::requirements_met` does.
pub fn requirements_fulfilled(
    requirements: &[Requirement],
    standing: &Buildings,
    finished: &dyn Fn(&str) -> bool,
) -> bool {
    requirements
        .iter()
        .all(|requirement| requirement.met_with(standing, finished))
}

/// One entry of the undo price, read out of the server config list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResetCost {
    /// The item id, `namespace:path`, with the vanilla namespace filled in.
    pub item: String,
    /// The `{…}` NBT suffix, braces included, when the config wrote one.
    ///
    /// Java keeps the raw text and parses it with `TagParser`
    /// (`GlobalResearchTree.java:328`, `:329`); the port has no NBT text parser, so it
    /// keeps the text and a caller who wants to compare stacks has to parse it
    /// itself. That is the `ignoreNbt` flag Java sets to `true` for a **tagless**
    /// entry and `false` when there is a tag (`:329`, `:339`).
    pub tag: Option<String>,
}

impl ResetCost {
    /// `ItemStorage(stack, false, true)` for a tagless entry: the match ignores
    /// NBT (`GlobalResearchTree.java:339`).
    pub fn ignores_nbt(&self) -> bool {
        self.tag.is_none()
    }
}

/// The undo price, from the server config list — `getResearchResetCosts`
/// (`GlobalResearchTree.java:296-343`).
///
/// The config is not read here (a wasm mod has no config store), so the list is
/// an argument. The shipped default is one entry,
/// `minecolonies:ancienttome:1` (`ServerConfiguration.java:147`) — **three**
/// segments, where the third is a count the parser never reads: an entry is one
/// item, and the undo charges one `ItemStorage` per line. [`parse_reset_cost`]
/// keeps that behaviour and says so.
pub fn reset_costs(config: &[&str]) -> Result<Vec<ResetCost>, ApiError> {
    config.iter().copied().map(parse_reset_cost).collect()
}

/// One config line: `ns:item`, `item`, `ns:item{tag}`, and Java's
/// `ns:item:count`.
///
/// The parse, line by line from `GlobalResearchTree.java:299-341`:
///
/// - the NBT suffix starts at the first `{` **only if it is not the first
///   character** (`:301-303`: `indexOf("{") > 0`), so a line starting with `{` is
///   an item id and then fails the unknown-item test;
/// - the id is split on `:`, and one segment means the vanilla namespace
///   (`:304-311`);
/// - **a third segment is dropped**: the default config writes
///   `minecolonies:ancienttome:1`, the split has three parts, and the code reads
///   parts 0 and 1 (`:317`). A fourth segment is logged as an error and then
///   read the same way (`:312-315`) — a silent mispricing, which is why the port
///   refuses it here instead of logging;
/// - an item the registry does not know is skipped (`:319-323`); the port has no
///   item registry, so it cannot skip and keeps the id for the caller to resolve.
///   The one shape it *can* recognise as unreadable is a brace left inside the
///   item part — the `{`-at-index-0 line above — and it refuses that instead of
///   handing out an item id that contains NBT syntax.
pub fn parse_reset_cost(spec: &str) -> Result<ResetCost, ApiError> {
    let bad = || ApiError::BadResetCost {
        spec: spec.to_string(),
    };
    let (item_part, tag) = match spec.find('{') {
        Some(index) if index > 0 => (&spec[..index], Some(spec[index..].to_string())),
        _ => (spec, None),
    };
    if item_part.is_empty() || item_part.contains(['{', '}']) {
        return Err(bad());
    }
    let segments: Vec<&str> = item_part.split(':').collect();
    let item = match segments.as_slice() {
        [path] if !path.is_empty() => format!("minecraft:{path}"),
        [namespace, path] if !namespace.is_empty() && !path.is_empty() => {
            format!("{namespace}:{path}")
        }
        [namespace, path, _count] if !namespace.is_empty() && !path.is_empty() => {
            format!("{namespace}:{path}")
        }
        _ => return Err(bad()),
    };
    Ok(ResetCost { item, tag })
}

/// The category a short effect id names, re-exported from `src/research` so a
/// caller of this module does not have to know where the 106 rows live.
pub fn category(effect_id: &str) -> Option<&'static effect::EffectCategory> {
    effect::category(effect_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::branch::Branch;
    // Re-export of `cost::Cost`, same door as the parent module.
    use crate::research::Cost;

    fn tree() -> Tree {
        Tree::load().expect("the shipped table loads")
    }

    /// The id is the same in both branches and the row knows its own branch:
    /// `civilian/moq` declares `minecolonies:technology` while its file sits in
    /// `civilian/` (`tree::TABLE`, row 40, and `ResearchListener.java:256` keys by
    /// the field, never by the folder).
    #[test]
    fn the_branch_argument_is_a_claim_about_the_row() {
        let tree = tree();
        let moq = lookup(&tree, Branch::Technology, "civilian/moq");
        assert_eq!(moq.map(|research| research.id), Some("civilian/moq"));
        assert_eq!(moq.map(|research| research.branch), Some(Branch::Technology));
        assert!(lookup(&tree, Branch::Civilian, "civilian/moq").is_none());
        assert!(!has(&tree, Branch::Civilian, "civilian/moq"));
        assert!(has(&tree, Branch::Technology, "civilian/moq"));
        assert!(lookup_any(&tree, "civilian/moq").is_some());
    }

    /// A row that does not exist is `None` in both forms, and `has` is false.
    ///
    /// `civilian/keen` is **not** such a row, and an earlier version of this test
    /// asked for it as absent — which is false against the shipped data:
    /// `researches/civilian/keen.json:2` declares `"branch":
    /// "minecolonies:civilian"` and `:24` `"researchLevel": 1`, so it is a civilian
    /// **root**, and the sibling test `the_primary_research_is_sorted_by_id` lists
    /// it. `has(tree, Civilian, "civilian/keen")` is `true` in Java too
    /// (`GlobalResearchTree.java:78-81`: the branch map contains the branch, and
    /// the branch map contains the id).
    ///
    /// There is no prefix rule and no default that accepts too much here: [`lookup`]
    /// is `Tree::get` — an exact id — filtered by branch, and the same assertions on
    /// `civilian/nope` never moved.
    #[test]
    fn an_unknown_row_is_absent_from_both_forms() {
        let tree = tree();
        for absent in ["civilian/nope", "civilian/nosuchrow", "combat/keen"] {
            assert!(lookup(&tree, Branch::Civilian, absent).is_none());
            assert!(lookup_any(&tree, absent).is_none());
            assert!(!has(&tree, Branch::Civilian, absent));
        }
        // An existing row asked of the wrong branch is absent, which is the other
        // half of the branch argument being a claim.
        assert!(!has(&tree, Branch::Technology, "civilian/keen"));
    }

    /// The four branches, and `branches()` is the same slice
    /// `research::BRANCHES` is — one source, two names.
    ///
    /// Two assertions, because one address cannot carry both claims: `ptr::eq`
    /// against [`BRANCH_SLICE`] proves the function hands out **one** stored slice
    /// (never a per-call copy), and the slice equality proves that slice is the
    /// shipped four rows, in the shipped order. Comparing the `as_ptr()` of two uses
    /// of the `const` `research::BRANCHES` cannot do either: a `const` is inlined per
    /// use site (`src/research/branch.rs:96`), so the two addresses differ even
    /// though there is exactly one definition.
    #[test]
    fn the_four_branches_are_the_shipped_slice() {
        assert_eq!(branches().len(), 4);
        assert!(
            std::ptr::eq(branches(), BRANCH_SLICE),
            "one slice, one address: the function returns the stored slice"
        );
        assert_eq!(
            branches(),
            crate::research::BRANCHES,
            "the shipped four rows, row for row and in the same order"
        );
        let order: Vec<u16> = branches().iter().map(|info| info.sort).collect();
        assert_eq!(order, vec![50, 100, 150, 200], "sortOrder order");
    }

    /// Six civilian roots, and they come back **sorted by id**, not by the table's
    /// file order — `GlobalResearchTree.java:175-177` sorts by id.
    #[test]
    fn the_primary_research_is_sorted_by_id() {
        let tree = tree();
        let civilian = primary_of(&tree, Branch::Civilian);
        let ids: Vec<&str> = civilian.iter().map(|research| research.id).collect();
        assert_eq!(
            ids,
            vec![
                "civilian/ambition",
                "civilian/firstaid",
                "civilian/higherlearning",
                "civilian/keen",
                "civilian/remembrance",
                "civilian/stamina",
            ]
        );
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(ids, sorted);
        assert!(civilian.iter().all(|research| research.is_root()));
    }

    /// The four branches hold 6, 5, 7 and 1 roots — 19 in all, which is
    /// `research::ROOT_COUNT`.
    #[test]
    fn every_branch_answers_its_own_roots() {
        let tree = tree();
        let counts: Vec<usize> = [
            Branch::Civilian,
            Branch::Combat,
            Branch::Technology,
            Branch::Unlockable,
        ]
        .into_iter()
        .map(|branch| primary_of(&tree, branch).len())
        .collect();
        assert_eq!(counts, vec![6, 5, 7, 1]);
        assert_eq!(counts.iter().sum::<usize>(), crate::research::ROOT_COUNT);
    }

    /// One effect, one granting research is the common case; the effect every
    /// ladder has a row for is the multi-row one. `levelingmultiplier` is granted by
    /// **five** rows, one per level of the civilian ladder —
    /// `civilian/diligent` (1), `studious` (2), `scholarly` (3), `reflective` (4),
    /// `academic` (5): `researches/civilian/{diligent,studious,scholarly,
    /// reflective,academic}.json`, `"level"` field. `academic` is the depth-6 row
    /// (`researchLevel: 6`) and is where an earlier four-item expectation stopped.
    ///
    /// Java answers a `Set` (`GlobalResearchTree.java:138-141`, filled at `:123`),
    /// whose order is undefined; the port answers table order, which is stable, and
    /// that order happens to be this alphabetical one.
    #[test]
    fn an_effect_is_granted_by_the_rows_that_name_it() {
        let tree = tree();
        let rows = for_effect(&tree, "levelingmultiplier");
        let ids: Vec<&str> = rows.iter().map(|research| research.id).collect();
        assert_eq!(
            ids,
            vec![
                "civilian/academic",
                "civilian/diligent",
                "civilian/reflective",
                "civilian/scholarly",
                "civilian/studious",
            ]
        );
        let mut levels: Vec<u8> = rows
            .iter()
            .flat_map(|research| research.effects.iter())
            .filter(|unlock| unlock.effect == "levelingmultiplier")
            .map(|unlock| unlock.level)
            .collect();
        levels.sort_unstable();
        assert_eq!(levels, vec![1, 2, 3, 4, 5], "one row per level, 1 to 5");
        assert!(rows.iter().all(|research| research
            .effects
            .iter()
            .any(|unlock| unlock.effect == "levelingmultiplier")));
        assert_eq!(effects_of(rows[0]), &rows[0].effects[..]);
    }

    /// `hasResearchEffect` is filled from the researches, and on the shipped data
    /// that set is exactly the 106 categories: a test on both sides, so a row or a
    /// category added alone breaks it.
    #[test]
    fn every_declared_effect_is_granted_and_no_other() {
        let tree = tree();
        for declared in crate::research::EFFECTS {
            assert!(
                has_effect(&tree, declared.id),
                "{} is declared and granted by no row",
                declared.id
            );
            assert!(category(declared.id).is_some());
        }
        let granted: std::collections::BTreeSet<&str> = tree
            .all()
            .flat_map(|research| research.effects.iter().map(|unlock| unlock.effect))
            .collect();
        assert_eq!(granted.len(), crate::research::EFFECT_COUNT);
        assert!(!has_effect(&tree, "nosucheffect"));
        assert!(category("nosucheffect").is_none());
    }

    /// An empty requirements list is fulfilled — `isResearchRequirementsFulfilled`
    /// returns true before it looks at anything (`:211-214`). The `finished`
    /// closure here answers "nothing is finished", so the test would fail on a
    /// non-empty list.
    #[test]
    fn no_requirements_are_always_fulfilled() {
        let standing = Buildings::new();
        let nothing = |_: &str| false;
        assert!(requirements_fulfilled(&[], &standing, &nothing));

        let keen = Requirement::Building {
            building: "residence",
            level: 3,
        };
        assert!(!requirements_fulfilled(&[keen], &standing, &nothing));
        let mut built = Buildings::new();
        built.add("residence", 3);
        assert!(requirements_fulfilled(&[keen], &built, &nothing));
    }

    /// A research requirement naming a row the tree does not hold is fulfilled,
    /// which is the trap `gate::requirements_met` carries as well
    /// (`LocalResearchTree.java:74-85`).
    #[test]
    fn a_requirement_naming_no_row_is_fulfilled() {
        let tree = tree();
        let standing = Buildings::new();
        let finished = |id: &str| tree.get(id).is_none();
        let gone = Requirement::Research {
            research: "civilian/removedbyadatapack",
        };
        assert!(requirements_fulfilled(&[gone], &standing, &finished));
        let present = Requirement::Research {
            research: "civilian/keen",
        };
        assert!(!requirements_fulfilled(&[present], &standing, &finished));
    }

    /// The shipped default, `minecolonies:ancienttome:1`, parses to the item and
    /// **loses its count**: the third segment is not a count the code reads.
    #[test]
    fn the_shipped_reset_cost_drops_its_count() {
        let cost = parse_reset_cost("minecolonies:ancienttome:1").expect("the default parses");
        assert_eq!(cost.item, "minecolonies:ancienttome");
        assert_eq!(cost.tag, None);
        assert!(cost.ignores_nbt());
    }

    /// One segment takes the vanilla namespace, two are taken as written.
    #[test]
    fn a_bare_name_is_vanilla() {
        assert_eq!(parse_reset_cost("emerald").unwrap().item, "minecraft:emerald");
        assert_eq!(
            parse_reset_cost("minecraft:emerald").unwrap().item,
            "minecraft:emerald"
        );
    }

    /// The `{…}` suffix is kept whole, braces included, and a tagless entry is the
    /// one that ignores NBT (`GlobalResearchTree.java:324-340`).
    #[test]
    fn a_tag_is_kept_whole_and_changes_the_match() {
        let cost = parse_reset_cost("minecraft:emerald{Enchantments:[{}]}").unwrap();
        assert_eq!(cost.item, "minecraft:emerald");
        assert_eq!(cost.tag.as_deref(), Some("{Enchantments:[{}]}"));
        assert!(!cost.ignores_nbt());
    }

    /// A line that starts with `{` is not read as a tag (`indexOf("{") > 0`), and
    /// a fourth segment is a mispricing Java logs and then reads anyway — the port
    /// refuses both.
    #[test]
    fn the_lines_java_misreads_are_refused() {
        for bad in ["", "{tag}", "a:b:c:d", "minecolonies:"] {
            let error = parse_reset_cost(bad).expect_err("must refuse");
            assert_eq!(error.name(), "minecolonies:research-api/bad-reset-cost");
        }
    }

    /// A whole config: the values of two lines, in order, and the first bad line
    /// stops the list.
    #[test]
    fn a_config_is_read_line_by_line() {
        let costs = reset_costs(&["minecolonies:ancienttome:1", "emerald"]).unwrap();
        assert_eq!(
            costs.iter().map(|cost| cost.item.as_str()).collect::<Vec<_>>(),
            vec!["minecolonies:ancienttome", "minecraft:emerald"]
        );
        assert!(reset_costs(&["emerald", "a:b:c:d"]).is_err());
        assert_eq!(reset_costs(&[]).unwrap(), vec![]);
    }

    /// A cost of the tree and a cost of the reset price are different things: the
    /// first is an `IResearchCost` from the JSON, the second an `ItemStorage` with
    /// an NBT-aware match. A test pins that the port keeps them apart.
    #[test]
    fn the_tree_cost_and_the_reset_cost_are_not_the_same_type() {
        let tree = tree();
        let keen = tree.get("civilian/keen").expect("civilian/keen exists");
        assert_eq!(
            keen.costs,
            vec![Cost::Item {
                item: "minecraft:book",
                count: 3
            }]
        );
        assert_eq!(
            parse_reset_cost("minecolonies:ancienttome:1").unwrap().item,
            "minecolonies:ancienttome"
        );
    }
}
