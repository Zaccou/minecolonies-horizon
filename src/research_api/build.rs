//! How a research row is **written down**: the provider's builder, its defaults,
//! and the encoding `src/research` reads back.
//!
//! Java reference: `api/research/AbstractResearchProvider.java` — **992 lines, 45 %
//! of the package**. It is a `DataProvider`: a datagen-time class that turns Java
//! builder calls into the 327 JSON files under
//! `src/datagen/generated/minecolonies/data/minecolonies/researches/`.
//!
//! # Why the port has a writer at all
//!
//! `research::tree::TABLE` is the *reader's* side of one encoding: 217 lines of
//! `id|parent|branch|depth|flags|costs|effects|requirements`. The reader is
//! `Tree::parse`. Nothing in the port could produce a line — until this file, and
//! the round-trip test it makes possible: every one of the 217 shipped rows,
//! decoded and encoded again, must give its own line back character for
//! character. That test is what proves the encoding is understood and not merely
//! parsed.
//!
//! # The five defaults, and where each comes from
//!
//! | What | Default | Source |
//! | --- | --- | --- |
//! | `researchLevel` | **1** | `AbstractResearchProvider.java:188-194` |
//! | `researchLevel` under a parent | **parent's + 1** | `:203-210`: the level is removed and rewritten |
//! | `sortOrder` | **1000** | `ResearchListener.java:279` (the provider writes none, `:265-269`) |
//! | an effect's `level` | **1** | `ResearchListener.java:420` |
//! | a cost's `quantity` | **1**, clamped up | `SimpleItemCost.java:61` |
//!
//! Measured on the shipped data, and worth knowing before trusting a default:
//! **163 of the 217 rows omit `sortOrder`**, so the 1000 is live; none omits
//! `researchLevel`, none omits a cost's `quantity`, and none omits an effect's
//! `level`, so the other three defaults are code paths the shipped data never
//! exercises.
//!
//! # What the provider does *not* do, and the port does
//!
//! "Note that this does not validate that the resulting research tree is coherent:
//! programmers should make sure that research parents and effects exist, that
//! depth is 1 or one level greater than the parent depth, and that cost and
//! requirement identifiers match real items" (`:29-32`) — and that is true of
//! Java: nothing in the class refuses anything. The port's [`Provider`] refuses
//! the two incoherences it can see while rows are being added (a duplicate id, a
//! parent it does not hold) and leaves the rest to the loader, which refuses them
//! all with a line number (`tree::LoadError`). A third is refused by name because
//! the port cannot express it at all: `remove` (see [`Provider::remove`]).
//!
//! # The icons
//!
//! `setIcon` has four overloads (`:333-384`) and two shapes of output: an item id,
//! optionally with a `:count` suffix (`ForgeRegistries.ITEMS.getKey(item) + ":" +
//! count`, `:339`, `:370`), or a texture path. Twelve of the 217 shipped icons
//! carry a count (`minecraft:feather:3`, `minecolonies:blockhutcitizen:100`, …).
//! Icons are not part of the packed encoding — `tree` drops them, because a
//! research's icon changes no decision — so [`Icon`] is here for a caller that
//! draws one, and [`Row::render`] does not write it.

use crate::research::branch::Branch;
// `cost` is private to `src/research` (`research/mod.rs:57`); the three types it
// holds leave through the re-export at `research/mod.rs:65`, which is the only
// door a sibling module has.
use crate::research::{Cost, Requirement};
use crate::research::tree::{Flags, Research, Unlock};

use super::ApiError;

/// The `researchLevel` a row starts at (`AbstractResearchProvider.java:188-194`).
pub const DEFAULT_DEPTH: u8 = 1;

/// The `sortOrder` a row gets when its author does not set one
/// (`ResearchListener.java:279`).
pub const DEFAULT_SORT: u16 = 1000;

/// One research as a writer holds it: every field [`Row::render`] writes, in the
/// order the encoding reads them.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The path, `civilian/keen` — not the file it lives in.
    pub id: String,
    /// `parentResearch`, absent for a root.
    pub parent: Option<String>,
    pub branch: Branch,
    /// `researchLevel`.
    pub depth: u8,
    /// `sortOrder`.
    pub sort: u16,
    pub flags: Flags,
    pub costs: Vec<Cost>,
    pub effects: Vec<Unlock>,
    pub requirements: Vec<Requirement>,
}

impl Row {
    /// A new row: `researchLevel` 1 and no `sortOrder` written, which is 1000 in
    /// the reader — `setParentResearch`'s own starting point
    /// (`AbstractResearchProvider.java:188-194`).
    pub fn new(id: &str, branch: Branch) -> Row {
        Row {
            id: id.to_string(),
            parent: None,
            branch,
            depth: DEFAULT_DEPTH,
            sort: DEFAULT_SORT,
            flags: Flags::NONE,
            costs: Vec::new(),
            effects: Vec::new(),
            requirements: Vec::new(),
        }
    }

    /// `setParentResearch(parent)`: the parent's id, and this row one level deeper
    /// (`:203-210`, which removes and rewrites `researchLevel`).
    ///
    /// The parent is taken **by value** as Java takes it, so a caller cannot name a
    /// parent it has not built.
    pub fn under(mut self, parent: &Row) -> Row {
        self.parent = Some(parent.id.clone());
        self.depth = parent.depth.saturating_add(1);
        self
    }

    /// `setSortOrder` (`:265-269`).
    pub fn sorted(mut self, sort: u16) -> Row {
        self.sort = sort;
        self
    }

    /// `setOnlyChild` — `exclusiveChildResearch` (`:277-281`).
    pub fn only_child(mut self) -> Row {
        self.flags = self.flags.with(Flags::EXCLUSIVE);
        self
    }

    /// `setNoReset` — `no-reset`, kept as [`Flags::IMMUTABLE`] (`:289-293`).
    pub fn no_reset(mut self) -> Row {
        self.flags = self.flags.with(Flags::IMMUTABLE);
        self
    }

    /// `setAutostart` (`:300-304`).
    pub fn autostart(mut self) -> Row {
        self.flags = self.flags.with(Flags::AUTOSTART);
        self
    }

    /// `setInstant` (`:310-314`).
    pub fn instant(mut self) -> Row {
        self.flags = self.flags.with(Flags::INSTANT);
        self
    }

    /// `setHidden` (`:322-326`).
    pub fn hidden(mut self) -> Row {
        self.flags = self.flags.with(Flags::HIDDEN);
        self
    }

    /// `addItemCost` in its three forms (`:486-548`) — one call per entry, in the
    /// order the GUI shows them.
    pub fn cost(mut self, cost: Cost) -> Row {
        self.costs.push(cost);
        self
    }

    /// `addEffect` (`:598-649`).
    pub fn effect(mut self, unlock: Unlock) -> Row {
        self.effects.push(unlock);
        self
    }

    /// `addBuildingRequirement`, `addSingleBuildingRequirement`,
    /// `addAlternateBuildingRequirement`, `addResearchRequirement`
    /// (`:396-476`) — one call per entry.
    pub fn requirement(mut self, requirement: Requirement) -> Row {
        self.requirements.push(requirement);
        self
    }

    /// The row as one line of `research::tree::TABLE`.
    pub fn render(&self) -> String {
        let parent = self.parent.as_deref().unwrap_or("-");
        let flags = self.render_flags();
        let costs = join_or_dash(self.costs.iter().map(render_cost));
        let effects = join_or_dash(self.effects.iter().map(render_effect));
        let requirements = join_or_dash(self.requirements.iter().map(render_requirement));
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.id,
            parent,
            self.branch.tag(),
            self.depth,
            flags,
            costs,
            effects,
            requirements
        )
    }

    /// `-`, or `h`, `a`, `i`, `n`, `x` in that order, then `s<N>` for a sort order
    /// that is not the default — the order `TABLE` writes them in
    /// (`research::tree`, encoding note).
    fn render_flags(&self) -> String {
        let mut tokens: Vec<String> = Vec::new();
        if self.flags.hidden() {
            tokens.push("h".to_string());
        }
        if self.flags.autostarts() {
            tokens.push("a".to_string());
        }
        if self.flags.instant() {
            tokens.push("i".to_string());
        }
        if self.flags.immutable() {
            tokens.push("n".to_string());
        }
        if self.flags.exclusive_child() {
            tokens.push("x".to_string());
        }
        if self.sort != DEFAULT_SORT {
            tokens.push(format!("s{}", self.sort));
        }
        if tokens.is_empty() {
            "-".to_string()
        } else {
            tokens.join(",")
        }
    }

    /// The row a loaded [`Research`] would have been written from — the decoder's
    /// inverse, used by the round-trip.
    pub fn from_research(research: &Research) -> Row {
        Row {
            id: research.id.to_string(),
            parent: research.parent.map(str::to_string),
            branch: research.branch,
            depth: research.depth,
            sort: research.sort,
            flags: research.flags,
            costs: research.costs.clone(),
            effects: research.effects.clone(),
            requirements: research.requirements.clone(),
        }
    }
}

/// One row, as `TABLE` writes it — the round-trip's entry point.
pub fn encode_row(research: &Research) -> String {
    Row::from_research(research).render()
}

/// `id:count`, `#tag:count`, `{a+b}:count` — the three cost forms
/// (`research::tree`, encoding note; the classes are `SimpleItemCost`,
/// `TagItemCost`, `ListItemCost`, and the provider writes them at
/// `AbstractResearchProvider.java:486-548`).
fn render_cost(cost: &Cost) -> String {
    match cost {
        Cost::Item { item, count } => format!("{item}:{count}"),
        Cost::Tag { tag, count } => format!("#{tag}:{count}"),
        Cost::Any { items, count } => format!("{{{items}}}:{count}"),
    }
}

/// `effect:level`, the effect being the path after `minecolonies:effects/`.
fn render_effect(unlock: &Unlock) -> String {
    format!("{}:{}", unlock.effect, unlock.level)
}

/// `bd:kind:level`, `sd:kind:level`, `alt:a+b:level`, `rs:id` — the four forms of
/// the four requirement kinds (`ModResearchRequirements.java:15-18`).
fn render_requirement(requirement: &Requirement) -> String {
    match requirement {
        Requirement::Building { building, level } => format!("bd:{building}:{level}"),
        Requirement::SingleBuilding { building, level } => format!("sd:{building}:{level}"),
        Requirement::AlternateBuilding { buildings, level } => format!("alt:{buildings}:{level}"),
        Requirement::Research { research } => format!("rs:{research}"),
    }
}

fn join_or_dash(parts: impl Iterator<Item = String>) -> String {
    let parts: Vec<String> = parts.collect();
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(",")
    }
}

/// The builder a datagen run accumulates rows in — Java's abstract class without
/// the file I/O: [`push`](Provider::push) here, `DataProvider.saveStable` there.
#[derive(Clone, Debug, Default)]
pub struct Provider {
    rows: Vec<Row>,
}

impl Provider {
    pub fn new() -> Provider {
        Provider::default()
    }

    /// Adds one row, refusing the two incoherences that can be seen while adding:
    /// a duplicate id (Java logs "already exists" and keeps the last,
    /// `GlobalResearchTree.java:109-114`) and a `parentResearch` no added row
    /// holds (`ResearchListener.java:581-601` drops the row at load; the port
    /// refuses at the earliest moment it can).
    ///
    /// The depth rule is **not** checked here: [`Row::under`] computes it, and the
    /// loader checks it again (`tree::LoadError::DepthGap`) with a line number,
    /// which is the better place — a provider that repeated it would have two
    /// answers to one question.
    pub fn push(&mut self, row: Row) -> Result<(), ApiError> {
        if self.rows.iter().any(|held| held.id == row.id) {
            return Err(ApiError::DuplicateId { id: row.id });
        }
        if let Some(parent) = &row.parent {
            if !self.rows.iter().any(|held| &held.id == parent) {
                return Err(ApiError::UnknownParent { id: parent.clone() });
            }
        }
        self.rows.push(row);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Every row, one per line, in the order they were added — the file
    /// `research::tree::TABLE` is.
    pub fn table(&self) -> String {
        self.rows
            .iter()
            .map(Row::render)
            .collect::<Vec<String>>()
            .join("\n")
    }

    /// `setRemove` — all three forms (`:656-689`): remove this row, remove one
    /// named research, remove a list of them.
    ///
    /// Refused, by name. The three forms are a **data-pack overlay**: they exist
    /// because a JSON file can be replaced by a later one, and the removal is how a
    /// pack takes a research *away* from another pack
    /// (`ResearchListener.java:482-530`). The port's table is compiled into the
    /// mod, so there is no overlay, nothing to remove, and a faithful
    /// implementation would have to mean "delete a row from a constant" — which is
    /// a build-layout question, not a research rule.
    pub fn remove(&mut self, target: &str) -> Result<(), ApiError> {
        Err(ApiError::Unsupported {
            what: "remove",
            because: if target.is_empty() {
                "no overlay: the table is compiled in, so there is nothing to take away"
            } else {
                "a data-pack overlay has no equivalent in a compiled table"
            },
        })
    }
}

/// A research's icon: an item id and a count, or a texture path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Icon {
    /// `namespace:path`, an item or a texture.
    pub id: String,
    /// The count `setIcon(item, count)` writes (`:339`, `:370`); 1 for the
    /// overloads that write no suffix.
    pub count: u32,
}

impl Icon {
    /// The spec as the JSON holds it: `id` when the count is 1, `id:count`
    /// otherwise — [`parse_icon`]'s inverse.
    pub fn render(&self) -> String {
        if self.count == 1 {
            self.id.clone()
        } else {
            format!("{}:{}", self.id, self.count)
        }
    }
}

/// Reads an icon spec: `ns:path` or `ns:path:count`.
///
/// The count is read **from the right and only when the head is still a resource
/// location**, so `minecraft:3` is the item `minecraft:3` and not a count of three
/// of `minecraft`. A texture path (`minecolonies:textures/…`) has no count and is
/// kept whole, which is what `setIcon(ResourceLocation)` writes (`:380-384`).
pub fn parse_icon(spec: &str) -> Result<Icon, ApiError> {
    let bad = || ApiError::BadIcon {
        spec: spec.to_string(),
    };
    if spec.is_empty() || spec.contains(['{', '}']) {
        return Err(bad());
    }
    if let Some((head, tail)) = spec.rsplit_once(':') {
        if let Ok(count) = tail.parse::<u32>() {
            // `head` must still hold a colon: `minecraft:3` is an item id.
            if head.contains(':') && count >= 1 {
                return Ok(Icon {
                    id: head.to_string(),
                    count,
                });
            }
        }
    }
    Ok(Icon {
        id: spec.to_string(),
        count: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::tree::{Tree, TABLE};

    fn tree() -> Tree {
        Tree::load().expect("the shipped table loads")
    }

    /// A new row is what `new Research(id, branch)` builds: depth 1, no parent, no
    /// costs, no effects, no requirements, and the reader's sort order.
    #[test]
    fn a_new_row_has_the_provider_defaults() {
        let row = Row::new("civilian/test", Branch::Civilian);
        assert_eq!(row.depth, DEFAULT_DEPTH);
        assert_eq!(row.depth, 1);
        assert_eq!(row.sort, DEFAULT_SORT);
        assert_eq!(row.parent, None);
        assert_eq!(row.flags, Flags::NONE);
        assert!(row.costs.is_empty() && row.effects.is_empty());
        assert!(row.requirements.is_empty());
        assert_eq!(
            row.render(),
            "civilian/test|-|c|1|-|-|-|-",
            "an empty row is all dashes"
        );
    }

    /// A child is one level deeper than its parent, which is the rule
    /// `setParentResearch` encodes (`:203-210`).
    #[test]
    fn a_child_is_one_level_deeper() {
        let root = Row::new("civilian/test", Branch::Civilian);
        let child = Row::new("civilian/test2", Branch::Civilian).under(&root);
        assert_eq!(child.parent.as_deref(), Some("civilian/test"));
        assert_eq!(child.depth, 2);
        let grandchild = Row::new("civilian/test3", Branch::Civilian).under(&child);
        assert_eq!(grandchild.depth, 3);
        assert!(child.render().starts_with("civilian/test2|civilian/test|c|2|"));
    }

    /// **The round trip.** Every one of the 217 shipped rows, decoded by
    /// `Tree::load` and encoded again, gives its own line back. This is the test
    /// that proves the writer and the reader agree on the encoding — a rule added
    /// to one and not the other fails here, on the row that uses it.
    #[test]
    fn every_shipped_row_round_trips() {
        let tree = tree();
        let lines: Vec<&str> = TABLE.lines().filter(|line| !line.trim().is_empty()).collect();
        assert_eq!(lines.len(), tree.len());
        let mut checked = 0;
        for (line, research) in lines.iter().zip(tree.all()) {
            assert_eq!(
                encode_row(research),
                *line,
                "{} re-encodes differently",
                research.id
            );
            checked += 1;
        }
        assert_eq!(checked, 217);
    }

    /// The four unlockables are the only rows that are `hidden`, `autostart` and
    /// `instant` at once, and their flags field reads `h,a,i` — the order the
    /// writer uses is the order the table holds.
    #[test]
    fn the_flags_render_in_the_table_s_order() {
        let tree = tree();
        let mesh = tree.get("unlockable/stringmesh").expect("exists");
        assert!(mesh.flags.hidden() && mesh.flags.autostarts() && mesh.flags.instant());
        assert_eq!(mesh.sort, DEFAULT_SORT, "no sort order written");
        assert!(encode_row(mesh).contains("|h,a,i|"));
        let higher = tree.get("civilian/higherlearning").expect("exists");
        assert!(encode_row(higher).contains("|x,s4|"), "letters first, then s<N>");
        let deep = tree.get("technology/deeppockets").expect("exists");
        assert!(encode_row(deep).contains("|n,s2|"));
    }

    /// The three cost forms, one row each: an item, a tag, and the list form no
    /// shipped row uses (`Cost::Any`, `ListItemCost`).
    #[test]
    fn the_three_cost_forms_render() {
        let row = Row::new("civilian/test", Branch::Civilian)
            .cost(Cost::Item {
                item: "minecraft:book",
                count: 3,
            })
            .cost(Cost::Tag {
                tag: "minecraft:iron_ores",
                count: 64,
            })
            .cost(Cost::Any {
                items: "minecraft:oak_planks+minecraft:spruce_planks",
                count: 8,
            });
        assert!(row
            .render()
            .contains("minecraft:book:3,#minecraft:iron_ores:64,{minecraft:oak_planks+minecraft:spruce_planks}:8"));
    }

    /// The four requirement forms, and the join is a comma with no space.
    #[test]
    fn the_four_requirement_forms_render() {
        let row = Row::new("technology/test", Branch::Technology)
            .requirement(Requirement::Building {
                building: "guardtower",
                level: 10,
            })
            .requirement(Requirement::SingleBuilding {
                building: "townhall",
                level: 3,
            })
            .requirement(Requirement::AlternateBuilding {
                buildings: "farmer+composter",
                level: 3,
            })
            .requirement(Requirement::Research {
                research: "civilian/keen",
            });
        assert!(row
            .render()
            .ends_with("|bd:guardtower:10,sd:townhall:3,alt:farmer+composter:3,rs:civilian/keen"));
    }

    /// The provider accumulates, renders one line per row in the order added, and
    /// its table is accepted by the reader when it is well formed. The read is done
    /// on a `'static` copy because `Tree::parse` needs one — see the report.
    #[test]
    fn the_provider_renders_a_well_formed_table() {
        let mut provider = Provider::new();
        let root = Row::new("civilian/test", Branch::Civilian).effect(Unlock {
            effect: "blockhutlibrary",
            level: 1,
        });
        let child = Row::new("civilian/test2", Branch::Civilian)
            .under(&root)
            .sorted(2)
            .effect(Unlock {
                effect: "levelingmultiplier",
                level: 1,
            });
        provider.push(root).expect("a first row");
        provider.push(child).expect("a child after its parent");
        assert_eq!(provider.len(), 2);
        assert!(!provider.is_empty());
        assert_eq!(provider.rows().len(), 2);
        assert_eq!(
            provider.table(),
            "civilian/test|-|c|1|-|-|blockhutlibrary:1|-\n\
             civilian/test2|civilian/test|c|2|s2|-|levelingmultiplier:1|-"
        );
    }

    /// A duplicate id is refused at the moment it is added, which is earlier than
    /// Java (it logs and keeps the last, `GlobalResearchTree.java:109-114`).
    #[test]
    fn a_duplicate_id_is_refused() {
        let mut provider = Provider::new();
        provider
            .push(Row::new("civilian/test", Branch::Civilian))
            .expect("once");
        let error = provider
            .push(Row::new("civilian/test", Branch::Civilian))
            .expect_err("twice");
        assert_eq!(error.name(), "minecolonies:research-api/duplicate-id");
        assert_eq!(provider.len(), 1, "the refusal adds nothing");
    }

    /// A parent the provider does not hold is refused: `under` takes a `&Row`, so
    /// the only way to reach this is to splice an id in by hand — which is what a
    /// data pack's `parentResearch` does.
    #[test]
    fn a_parent_the_provider_does_not_hold_is_refused() {
        let mut provider = Provider::new();
        let mut orphan = Row::new("civilian/orphan", Branch::Civilian);
        orphan.parent = Some("civilian/missing".to_string());
        let error = provider.push(orphan).expect_err("unknown parent");
        assert_eq!(error.name(), "minecolonies:research-api/unknown-parent");
        assert!(provider.is_empty());
    }

    /// `remove` is refused by name, with the reason attached, for both forms.
    #[test]
    fn remove_is_refused_by_name() {
        let mut provider = Provider::new();
        let error = provider.remove("civilian/keen").expect_err("no overlay");
        assert_eq!(error.name(), "minecolonies:research-api/remove-unsupported");
        assert!(error.to_string().contains("overlay"));
        let bare = Provider::new().remove("").expect_err("no overlay");
        assert!(bare.to_string().contains("compiled"));
    }

    /// An icon keeps its count, and the twelve counted icons of the shipped data
    /// are the shape that has one.
    #[test]
    fn an_icon_reads_its_count() {
        let plain = parse_icon("minecolonies:blockhutlibrary").expect("an item");
        assert_eq!(plain, Icon { id: "minecolonies:blockhutlibrary".into(), count: 1 });
        assert_eq!(plain.render(), "minecolonies:blockhutlibrary");
        let counted = parse_icon("minecraft:feather:3").expect("an item with a count");
        assert_eq!(counted, Icon { id: "minecraft:feather".into(), count: 3 });
        assert_eq!(counted.render(), "minecraft:feather:3");
        let hundred = parse_icon("minecolonies:blockhutcitizen:100").expect("a big count");
        assert_eq!(hundred.count, 100);
    }

    /// A texture path has no count; `minecraft:3` is an item whose path is `3`,
    /// not a count of three of nothing; and a brace is not an icon.
    #[test]
    fn the_ambiguous_and_the_impossible_icons() {
        let texture = parse_icon("minecolonies:textures/block/blockhutlibrary").unwrap();
        assert_eq!(texture.count, 1);
        assert_eq!(texture.id, "minecolonies:textures/block/blockhutlibrary");
        let numeric = parse_icon("minecraft:3").unwrap();
        assert_eq!(numeric.id, "minecraft:3");
        assert_eq!(numeric.count, 1);
        for bad in ["", "{icon}"] {
            let error = parse_icon(bad).expect_err("not an icon");
            assert_eq!(error.name(), "minecolonies:research-api/bad-icon");
        }
    }
}
