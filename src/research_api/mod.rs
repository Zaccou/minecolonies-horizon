//! The **API surface** of a research: what a mod may *say* about one, what it may
//! *ask*, and where the promise and the code disagree.
//!
//! Java reference: `api/research/` — **16 files at the top level (15 without
//! `package-info.java`), 2 219 lines**, plus the four
//! classes of `core/research/` and the three of `api/research/{costs,requirements}/`
//! that answer for them.
//!
//! **One sentence.** `src/research` answers *"does this research hold, and what
//! happens when you start it"*; this module answers *"what does the mod's
//! interface promise, what can a caller look up, and which promise is a lie"*.
//!
//! # What was already there, measured
//!
//! Six of those files are **rules**, and their rules live in `src/research`:
//!
//! | Java file | Lines | The port of its rule |
//! | --- | --- | --- |
//! | `IGlobalResearch` | 234 | `research::gate::may_begin` / `may_start` (the five refusals) |
//! | `ILocalResearch` | 68 | `research::progress::{Progress, State}` |
//! | `IResearchCost` | 53 | `research::Cost` (`cost` is private; use the re-export) |
//! | `IResearchEffect` | 62 | `research::effect::EffectCategory`, `progress::Effects` |
//! | `IResearchRequirement` | 40 | `research::Requirement` (same re-export) |
//! | `ResearchBranchType` | 48 | `research::branch::BranchKind` |
//!
//! Nine are left. **Eight** of them are this module — 1 652 of the package's
//! 2 219 lines, and `AbstractResearchProvider` alone is 992, 45 % of the package,
//! a *data generator* rather than a rule. The ninth, `IGlobalResearchBranch`
//! (59 lines), is **data**: the four branch declarations are
//! `research::branch::{BRANCHES, BranchInfo}`, and the two defaults that
//! interface states incorrectly (see below) are pinned by tests here rather than
//! restated there.
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`registry`] | which kinds exist, by id, and what each one's fields are called | `ModResearchCosts` 104, `ModResearchEffects` 73, `ModResearchRequirements` 106 |
//! | [`global`] | lookups on the tree every colony shares: by branch, by id, by effect, the reset cost | `IGlobalResearchTree` 167 |
//! | [`local`] | lookups on one colony's record of it, and the effect strengths that follow | `ILocalResearchTree` 109, `IResearchEffectManager` 36 |
//! | [`accepts`] | whether an item stack pays a cost — and why the answer differs for the player and the university | `IGlobalResearch` :205-234 (the two statics) |
//! | [`build`] | how a row is written down: the provider's builder, its defaults, its encoding | `AbstractResearchProvider` 992 |
//! | `MANQUANT.md` | what the SDK cannot express, and what it costs | — |
//! | `RAPPORT.md` | the four premises of the Java its own code contradicts | — |
//!
//! [`accepts`] is the part of the six above that had no home: `canResearch`
//! is a rule and lives in `gate`, but the two `static` match tests of
//! `IGlobalResearch` are about paying, not about starting, and `cost.rs` never
//! reads a stack.
//!
//! # The dispatch rule, which is the whole point of `ModResearch*`
//!
//! A research's JSON has two arrays, `costs` and `requirements`, and **one
//! `type` string is looked up in two registries in a fixed order**: the
//! requirement registry first, then the cost registry
//! (`core/datalistener/ResearchListener.java:327-355`). A `type` that names
//! neither is dropped with a warning (`:355`). That is why
//! [`registry::dispatch`] returns one enum for both families and why the seven
//! ids it accepts are a closed set: three costs, four requirements.
//!
//! The legacy path — an **item cost** written inside the `requirements` array —
//! is still read (`:341-353` adds it to the cost list) and is **dead in the
//! shipped data**: measured over the 217 researches, the `requirements` arrays
//! hold 186 entries, none of them a cost type, and the `costs` arrays hold 247
//! entries (240 `item_simple`, 7 `item_tag`, 0 `item_list`). The port therefore
//! carries one cost list per research, as `src/research` already does.
//!
//! # The refusals are not in this package
//!
//! A brief about "the API of a research" expects the refusals — parent absent,
//! cost impossible, already done — to come from here. They do not: none of these
//! sixteen files has one. `canResearch` returns a `boolean`
//! (`IGlobalResearch.java:27`), `hasEnoughResources` a `boolean` (`:43`), and the
//! *named* answers ("alreadystarted", "costnotavailable", "requirementnotmet")
//! are translation keys sent from `core/research/LocalResearchTree.java:167-219`.
//! The port's names are [`Refusal`], in `src/research/gate.rs`, and this module
//! re-exports it rather than declaring a second one.
//!
//! # Four premises that the Java contradicts
//!
//! Each is stated once here, pinned by a test in the file that owns it, and
//! argued in `RAPPORT.md`.
//!
//! 1. **"the effect is 1 by default"** — `IResearchEffectManager.java:12-17`
//!    promises "1 by default for researches effects which do not have values
//!    configured"; `core/research/ResearchEffectManager.java:21-30` returns **0**
//!    for an effect it does not hold, and has no other branch. [`local::strength`]
//!    is the code's answer.
//! 2. **"the branch sort order defaults to 0"** — `IGlobalResearchBranch.java:35-40`
//!    says so; `core/research/GlobalResearchBranch.java:123` sets **1000**, with
//!    the comment "branches without a declared sortOrder will float to the bottom".
//!    The same 1000 is the research default (`ResearchListener.java:279`).
//! 3. **"a missing effect defaults to strength 10, or true"** — the provider's
//!    javadoc (`AbstractResearchProvider.java:55-60`); the loader **drops the
//!    effect** and logs (`ResearchListener.java:456-465`), and `src/research` goes
//!    one step further and refuses the row at load (`tree::LoadError::EffectLevelAboveMax`).
//! 4. **"the provider validates nothing"** — it says so
//!    (`AbstractResearchProvider.java:29-32`), and that is true of Java; the port's
//!    [`build::Provider`] refuses the two incoherences it can see without a full
//!    tree load (a duplicate id, a parent it does not hold) and says which ones it
//!    cannot.
//!
//! What is **not** here, and what each gap costs, is in `MANQUANT.md`; the two
//! that shape this module are the **server config** (so the reset cost is parsed
//! but never read: [`global::reset_costs`] takes the list as an argument) and the
//! **record's own branch and depth** (so a save whose row moved reads its branch
//! from the tree, not from the record).

pub mod accepts;
pub mod build;
pub mod global;
pub mod local;
pub mod registry;

/// The three registries the mod fills, one per family of value a research
/// carries. `IMinecoloniesAPI` exposes them as
/// `getResearchCostRegistry`, `getResearchRequirementRegistry` and
/// `getResearchEffectRegistry` (`api/IMinecoloniesAPI.java:76-80`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the three families the four registries are grouped into
pub enum Family {
    Cost,
    Requirement,
    Effect,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::Cost => "cost",
            Family::Requirement => "requirement",
            Family::Effect => "effect",
        }
    }
}

/// Why this layer said no, named.
///
/// A variant is **not** a `lang` key: those live in `assets/minecolonies/lang/`,
/// which this module does not own. The name is for logs and tests, namespaced so
/// it can never be mistaken for a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum ApiError {
    /// A `type` string that neither registry holds
    /// (`ResearchListener.java:355`: logged and dropped).
    UnknownKind { family: Family, tag: String },
    /// An item count of zero or below. The JSON path clamps to one
    /// (`SimpleItemCost.java:61`), the **NBT** path keeps whatever `getInt`
    /// returned (`:50`) and the port cannot represent it, so it refuses.
    QuantityInvalid { found: i32 },
    /// A `parentResearch` the provider was never given.
    UnknownParent { id: String },
    /// Two rows with one id (`GlobalResearchTree.java:109-114`: last wins, error
    /// logged).
    DuplicateId { id: String },
    /// Text that is not a resource location: no path, or a second colon.
    NotAResourceLocation { text: String },
    /// An icon spec that is not `ns:path` or `ns:path:count`
    /// (`AbstractResearchProvider.java:339`, `:370`).
    BadIcon { spec: String },
    /// A server config string that does not parse as `ns:item` or
    /// `ns:item{nbt}` (`GlobalResearchTree.java:305-323` logs and skips; the
    /// port refuses, because a silently dropped reset price is a free undo).
    BadResetCost { spec: String },
    /// Something Java can do and this port cannot.
    Unsupported {
        what: &'static str,
        because: &'static str,
    },
}

impl ApiError {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            ApiError::UnknownKind { .. } => "minecolonies:research-api/unknown-kind",
            ApiError::QuantityInvalid { .. } => "minecolonies:research-api/quantity-invalid",
            ApiError::UnknownParent { .. } => "minecolonies:research-api/unknown-parent",
            ApiError::DuplicateId { .. } => "minecolonies:research-api/duplicate-id",
            ApiError::NotAResourceLocation { .. } => {
                "minecolonies:research-api/not-a-resource-location"
            }
            ApiError::BadIcon { .. } => "minecolonies:research-api/bad-icon",
            ApiError::BadResetCost { .. } => "minecolonies:research-api/bad-reset-cost",
            ApiError::Unsupported { what, .. } => match *what {
                "remove" => "minecolonies:research-api/remove-unsupported",
                _ => "minecolonies:research-api/unsupported",
            },
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::UnknownKind { family, tag } => {
                write!(formatter, "{}: no {} kind named {tag}", self.name(), family.name())
            }
            ApiError::QuantityInvalid { found } => {
                write!(formatter, "{}: a count of {found}", self.name())
            }
            ApiError::UnknownParent { id } => {
                write!(formatter, "{}: no row named {id}", self.name())
            }
            ApiError::DuplicateId { id } => write!(formatter, "{}: {id}", self.name()),
            ApiError::NotAResourceLocation { text } => {
                write!(formatter, "{}: {text}", self.name())
            }
            ApiError::BadIcon { spec } => write!(formatter, "{}: {spec}", self.name()),
            ApiError::BadResetCost { spec } => write!(formatter, "{}: {spec}", self.name()),
            ApiError::Unsupported { what, because } => {
                write!(formatter, "{}: {what} — {because}", self.name())
            }
        }
    }
}

/// The four branch ids, as the tree keys them, in `sortOrder` order.
pub use crate::research::branch::BRANCHES;
/// What a branch declares.
pub use crate::research::branch::BranchInfo;
/// Why the tree said no — the port's own names, declared next to their rules.
pub use crate::research::gate::Refusal;
/// The deepest `researchLevel` the data uses (`ResearchConstants.java:74`).
pub use crate::research::MAX_DEPTH;
/// The four branches, as an enum: `minecolonies:civilian` and its three siblings.
pub use crate::research::branch::Branch;
/// One loaded research, and the table it came from.
pub use crate::research::tree::{Research, Tree};

#[cfg(test)]
mod tests {
    use super::*;

    /// The seven kinds are a closed set: three costs and four requirements
    /// (`ModResearchCosts.java:15-17`, `ModResearchRequirements.java:15-18`), and
    /// **one** effect kind (`ModResearchEffects.java:16`).
    #[test]
    fn the_registries_hold_seven_kinds_and_one_effect() {
        assert_eq!(registry::CostKind::ALL.len(), 3);
        assert_eq!(registry::RequirementKind::ALL.len(), 4);
        assert_eq!(registry::EFFECT_KINDS.len(), 1);
        assert_eq!(
            registry::CostKind::ALL.len() + registry::RequirementKind::ALL.len(),
            7
        );
    }

    /// The re-exports point at the rules that already exist; a test that names
    /// them fails to compile if `src/research` moves one, which is the point.
    #[test]
    fn the_reexports_reach_the_existing_rules() {
        let tree = Tree::load().expect("the shipped table loads");
        assert_eq!(tree.len(), crate::research::RESEARCH_COUNT);
        assert_eq!(BRANCHES.len(), crate::research::BRANCH_COUNT);
        assert_eq!(MAX_DEPTH, crate::research::MAX_DEPTH);
        assert!(matches!(
            Refusal::NotRunning { id: "x".into() }.name(),
            "minecolonies:research/not-running"
        ));
    }

    /// `Family` is a name, and the name is what `ApiError` prints — the three
    /// strings are the file names of the three registries in Java, singular.
    #[test]
    fn the_families_are_named() {
        assert_eq!(Family::Cost.name(), "cost");
        assert_eq!(Family::Requirement.name(), "requirement");
        assert_eq!(Family::Effect.name(), "effect");
    }

    /// Every `ApiError` name is namespaced, so a name can never be read as a
    /// translated sentence, and the `Display` carries the name first.
    #[test]
    fn every_api_error_names_itself() {
        let cases = [
            ApiError::UnknownKind {
                family: Family::Cost,
                tag: "minecolonies:item_list".into(),
            },
            ApiError::QuantityInvalid { found: 0 },
            ApiError::UnknownParent { id: "civilian/x".into() },
            ApiError::DuplicateId { id: "civilian/x".into() },
            ApiError::NotAResourceLocation { text: "a:b:c".into() },
            ApiError::BadIcon { spec: "x".into() },
            ApiError::BadResetCost { spec: "x".into() },
            ApiError::Unsupported {
                what: "remove",
                because: "no overlay",
            },
        ];
        for error in cases {
            let name = error.name();
            assert!(
                name.starts_with("minecolonies:research-api/"),
                "{name} is not namespaced"
            );
            assert!(error.to_string().starts_with(name));
        }
    }
}
