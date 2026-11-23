//! The three registries, the seven kinds they hold, and the one dispatch rule
//! that ties them together.
//!
//! Java reference: `api/research/ModResearchCosts.java` (104 lines),
//! `ModResearchEffects.java` (73), `ModResearchRequirements.java` (106), and the
//! seven classes of `api/research/{costs,requirements}/` whose constructors the
//! registry entries point at.
//!
//! # What a registry entry *is*
//!
//! A `ResearchCostEntry` is a registry name plus **two readers**: one from NBT,
//! one from JSON (`ModResearchCosts.java:60-104`). The entry itself holds no
//! value; it is the pair `(id, how to read me)`. So the port carries the table —
//! id, field names, tag names, the file and the lines each one is read at — and
//! leaves the *reading* to the caller that already holds a JSON object or a
//! compound. That is not a shortcut: the loader that reads the 217 files is
//! `src/research/tree.rs`, and it reads the shipped data at compile time, so a
//! second reader here would never run.
//!
//! # The order of a lookup, which is the rule
//!
//! `parseResearchRequirements` looks a `type` up in the **requirement** registry
//! first, then in the **cost** registry, and adds the entry to whichever list
//! answered (`ResearchListener.java:327-355`). Two arrays, one namespace, one
//! lookup order: [`dispatch`] is that order and nothing else.
//!
//! # An effect's id is not its kind's id
//!
//! The trap worth writing down: a research grants an effect whose id is
//! `minecolonies:effects/levelingmultiplier`
//! (`ResearchConstants.java:105-181`), while the **registry entry** that reads
//! it is `minecolonies:global` (`ModResearchEffects.java:16`) — the only entry
//! in that registry. `dispatch` therefore refuses `minecolonies:effects/…`: it
//! is an instance, not a kind. [`effect_id_of`] is the derivation that gets from
//! a block or a research to the instance id, `"ns:effects/" + path`
//! (`AbstractResearchProvider.java:644`, `IResearchManager.java:57`).

use crate::research::branch::{Branch, BranchKind};
use crate::research::progress::MOD_ID;

use super::{ApiError, Family};

/// The registry name of a simple item cost (`ModResearchCosts.java:15`).
pub const ITEM_SIMPLE_ID: &str = "minecolonies:item_simple";
/// The registry name of a list-of-items cost (`:16`).
pub const ITEM_LIST_ID: &str = "minecolonies:item_list";
/// The registry name of a tag cost (`:17`).
pub const ITEM_TAG_ID: &str = "minecolonies:item_tag";
/// The registry name of a building requirement (`ModResearchRequirements.java:15`).
pub const BUILDING_REQ_ID: &str = "minecolonies:building";
/// The registry name of the "one of these buildings" requirement (`:16`).
pub const ALTERNATE_BUILDING_REQ_ID: &str = "minecolonies:alternate-building";
/// The registry name of the "one building at this level" requirement (`:17`).
pub const SINGLE_BUILDING_REQ_ID: &str = "minecolonies:single-building";
/// The registry name of the "another research" requirement (`:18`).
pub const RESEARCH_REQ_ID: &str = "minecolonies:research";
/// The registry name of the one effect kind (`ModResearchEffects.java:16`).
pub const GLOBAL_EFFECT_ID: &str = "minecolonies:global";

/// Every entry of the effect registry. One, and it will stay one: the class it
/// reads, `GlobalResearchEffect`, is the only implementation of `IResearchEffect`
/// in either tree (`grep -rn "implements IResearchEffect" api/ core/`).
pub const EFFECT_KINDS: &[&str] = &[GLOBAL_EFFECT_ID];

/// The `quantity` default on the JSON path: `getAsInt(json, "quantity", 1)`
/// (`SimpleItemCost.java:61`, `TagItemCost.java:62`, `ListItemCost.java:71`).
pub const QUANTITY_DEFAULT: i32 = 1;

/// The `level` default of an effect entry: `getAsInt(json, "level", 1)`
/// (`ResearchListener.java:420`).
pub const EFFECT_LEVEL_DEFAULT: u8 = 1;

/// `base-time` for a branch whose file does not say: `1.0`
/// (`GlobalResearchBranch.java:119`).
pub const BRANCH_TIME_DEFAULT: f64 = 1.0;

/// `sortOrder` for a branch whose file does not say. **1000, not 0**:
/// `GlobalResearchBranch.java:122-123`, against the interface's promise of 0
/// (`IGlobalResearchBranch.java:35-40`).
pub const BRANCH_SORT_DEFAULT: u16 = 1000;

/// Which of the three cost entries a `type` string names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three entries `ModResearchCosts` registers
pub enum CostKind {
    /// `minecolonies:item_simple` — `quantity` of **one** item.
    SimpleItem,
    /// `minecolonies:item_list` — `quantity` of anything in `items`.
    ListItem,
    /// `minecolonies:item_tag` — `quantity` of anything in `tag`.
    TagItem,
}

impl CostKind {
    pub const ALL: [CostKind; 3] = [
        CostKind::SimpleItem,
        CostKind::ListItem,
        CostKind::TagItem,
    ];

    /// The registry id, as the data writes it in `type`.
    pub fn id(self) -> &'static str {
        match self {
            CostKind::SimpleItem => ITEM_SIMPLE_ID,
            CostKind::ListItem => ITEM_LIST_ID,
            CostKind::TagItem => ITEM_TAG_ID,
        }
    }

    pub fn of(id: &str) -> Option<CostKind> {
        CostKind::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// The one field that carries the item(s), besides `quantity`:
    /// `item` (`SimpleItemCost.java:25`), `items` (`ListItemCost.java:29`),
    /// `tag` (`TagItemCost.java:26`).
    pub fn item_field(self) -> &'static str {
        match self {
            CostKind::SimpleItem => "item",
            CostKind::ListItem => "items",
            CostKind::TagItem => "tag",
        }
    }

    /// The keys `writeToNBT` writes, and `readFromNBT` reads back. `cost-count`
    /// is on all three (`ResearchConstants.java:37-41`).
    pub fn nbt_keys(self) -> &'static [&'static str] {
        match self {
            CostKind::SimpleItem => &["cost-item", "cost-count"],
            CostKind::ListItem => &["cost-items", "cost-count"],
            CostKind::TagItem => &["cost-tag", "cost-count"],
        }
    }

    /// Where the reader lives, so a caller who needs the exact behaviour has the
    /// file instead of a summary of it.
    pub fn source(self) -> &'static str {
        match self {
            CostKind::SimpleItem => "api/research/costs/SimpleItemCost.java:40-90",
            CostKind::ListItem => "api/research/costs/ListItemCost.java:40-105",
            CostKind::TagItem => "api/research/costs/TagItemCost.java:40-97",
        }
    }
}

/// Which of the four requirement entries a `type` string names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four entries `ModResearchRequirements` registers
pub enum RequirementKind {
    /// `minecolonies:building` — the **sum** of the levels of that building kind.
    Building,
    /// `minecolonies:single-building` — **one** building at that level.
    SingleBuilding,
    /// `minecolonies:alternate-building` — the `building` reading, on any of the
    /// listed kinds (`BuildingAlternatesResearchRequirement.java:144-155`).
    AlternateBuilding,
    /// `minecolonies:research` — another research is finished.
    Research,
}

impl RequirementKind {
    /// The four ids, **in the order the mod registers them**: `building`, then
    /// `alternate-building`, then `single-building`, then `research`
    /// (`apiimp/initializer/ModResearchRequirementInitializer.java:23-27`), which
    /// is also the order the four constants are declared in
    /// (`ModResearchRequirements.java:15-18`).
    ///
    /// It is **declaration order, not alphabetical**: alphabetically the list
    /// would start `alternate-building`, `building`, `research`, `single-building`.
    ///
    /// The order is only observable where the list is enumerated — [`Self::of`] is a
    /// `find` over ids that never collide, so no lookup answer depends on it.
    pub const ALL: [RequirementKind; 4] = [
        RequirementKind::Building,
        RequirementKind::AlternateBuilding,
        RequirementKind::SingleBuilding,
        RequirementKind::Research,
    ];

    pub fn id(self) -> &'static str {
        match self {
            RequirementKind::Building => BUILDING_REQ_ID,
            RequirementKind::SingleBuilding => SINGLE_BUILDING_REQ_ID,
            RequirementKind::AlternateBuilding => ALTERNATE_BUILDING_REQ_ID,
            RequirementKind::Research => RESEARCH_REQ_ID,
        }
    }

    pub fn of(id: &str) -> Option<RequirementKind> {
        RequirementKind::ALL
            .into_iter()
            .find(|kind| kind.id() == id)
    }

    /// The JSON fields this kind reads, in the order the constructors read them.
    /// The alternate form names `alternate-buildings`, plural and hyphenated,
    /// where the two building forms name `building`
    /// (`BuildingAlternatesResearchRequirement.java:47` and `:90`; `BuildingResearchRequirement.java:40`).
    pub fn json_fields(self) -> &'static [&'static str] {
        match self {
            RequirementKind::Building | RequirementKind::SingleBuilding => &["building", "level"],
            RequirementKind::AlternateBuilding => &["alternate-buildings", "level"],
            RequirementKind::Research => &["research"],
        }
    }

    /// The tag names each `writeToNBT` writes.
    ///
    /// The two building forms share one class and are told apart **by NBT**:
    /// `BuildingResearchRequirement` reads `requirement-type` and compares it with
    /// `minecolonies:single-building` (`BuildingResearchRequirement.java:71`), so a
    /// `building` entry written without that key reads as *not* single. The
    /// alternate form writes no type at all — its registry entry is the type
    /// (`BuildingAlternatesResearchRequirement.java:157-169`).
    pub fn nbt_keys(self) -> &'static [&'static str] {
        match self {
            RequirementKind::Building | RequirementKind::SingleBuilding => {
                &["requirement-type", "building-name", "building-lvl"]
            }
            RequirementKind::AlternateBuilding => &["building-lvl", "building-list", "building-name"],
            RequirementKind::Research => &["id"],
        }
    }

    pub fn source(self) -> &'static str {
        match self {
            RequirementKind::Building | RequirementKind::SingleBuilding => {
                "api/research/requirements/BuildingResearchRequirement.java:60-153"
            }
            RequirementKind::AlternateBuilding => {
                "api/research/requirements/BuildingAlternatesResearchRequirement.java:60-171"
            }
            RequirementKind::Research => {
                "api/research/requirements/ResearchResearchRequirement.java:36-84"
            }
        }
    }
}

/// What one `type` string in a research's arrays resolves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two lists a `type` can land in
pub enum Dispatched {
    Cost(CostKind),
    Requirement(RequirementKind),
}

/// The one lookup: **requirements first, costs second**, unknown refused
/// (`ResearchListener.java:327-355`).
pub fn dispatch(type_id: &str) -> Result<Dispatched, ApiError> {
    if let Some(kind) = RequirementKind::of(type_id) {
        return Ok(Dispatched::Requirement(kind));
    }
    if let Some(kind) = CostKind::of(type_id) {
        return Ok(Dispatched::Cost(kind));
    }
    // Java checks the two registries in that order and then logs; the family a
    // refusal names is the one the *last* registry would have answered, so the
    // error says "cost" and the message carries the id.
    Err(ApiError::UnknownKind {
        family: Family::Cost,
        tag: type_id.to_string(),
    })
}

/// Whether `type_id` is the one effect kind.
pub fn is_effect_kind(type_id: &str) -> bool {
    EFFECT_KINDS.contains(&type_id)
}

/// A count read on the **JSON** path: the default is 1 and anything below 1 is
/// clamped up to 1 — `Math.max(getAsInt(json, quantity, 1), 1)`
/// (`SimpleItemCost.java:61`). Zero is legal input and an impossible cost, and
/// Java's answer is one, not zero.
pub fn quantity_from_json(value: Option<i32>) -> u32 {
    let value = value.unwrap_or(QUANTITY_DEFAULT).max(1);
    // `max(1)` bounds it below; `u32` is wider than the `i32` the value came in.
    value as u32
}

/// A count read on the **NBT** path: `compound.getInt(TAG_COST_COUNT)`
/// (`SimpleItemCost.java:50`) has **no default and no clamp**, so an absent key
/// is 0 and a negative stays negative. Neither is a cost this port can hold —
/// `research::Cost` counts in `u32` and `tree` refuses a zero — so both are
/// [`ApiError::QuantityInvalid`] instead of silently becoming one.
pub fn quantity_from_nbt(value: Option<i32>) -> Result<u32, ApiError> {
    match value {
        Some(found) if found >= 1 => Ok(found as u32),
        other => Err(ApiError::QuantityInvalid {
            found: other.unwrap_or(0),
        }),
    }
}

/// A branch type tag as the enum reads it: `"default"` and `"unlockables"`, and
/// **anything else is `DEFAULT`** (`ResearchBranchType.java:37-46`) — a data pack
/// with a typo in `branch-type` gets the tree view, not an error.
pub fn branch_kind(tag: &str) -> BranchKind {
    match tag {
        "unlockables" => BranchKind::Unlockables,
        _ => BranchKind::Default,
    }
}

/// The tag a branch type writes back (`ResearchBranchType.java:13`, `:20`).
pub fn branch_tag(kind: BranchKind) -> &'static str {
    match kind {
        BranchKind::Default => "default",
        BranchKind::Unlockables => "unlockables",
    }
}

/// The effect id a block derives: `"ns:effects/" + path`, the registry name
/// split at its colon (`AbstractResearchProvider.java:642-645`, and the same
/// format documented on `IResearchManager.java:53-58`).
///
/// A bare name takes the vanilla namespace, as every `ResourceLocation` does:
/// `stone` is `minecraft:stone`.
pub fn effect_id_of(block: &str) -> Result<String, ApiError> {
    let (namespace, path) = split_id(block)?;
    Ok(format!("{namespace}:effects/{path}"))
}

/// The id a colony's save writes for a research: `minecolonies:` and the path
/// (`LocalResearchFactory.java:50-51`, where both the id and the branch are
/// `ResourceLocation.toString()`).
pub fn research_id(path: &str) -> String {
    format!("{MOD_ID}:{path}")
}

/// The id a colony's save writes for a branch: `minecolonies:civilian`.
pub fn branch_id(branch: Branch) -> String {
    research_id(branch.path())
}

/// The separator a cost's label joins its items with: `Component.literal(" / ")`
/// (`IResearchCost.java:35-40`).
pub const COST_JOIN: &str = " / ";

/// The label of an item or list cost: every item, joined — the default
/// `getTranslatedName` (`IResearchCost.java:33-41`).
///
/// Java joins the **translated descriptions** of the items
/// (`ComponentUtils.formatList(items.stream().map(Item::getDescription).toList(), …)`);
/// the port has no translation table, so it joins the ids and says so.
pub fn cost_label(items: &[&str]) -> String {
    items.join(COST_JOIN)
}

/// The label of a **tag** cost, which overrides the default with a translation
/// key: `com.minecolonies.coremod.research.tags.<tag>` (`TagItemCost.java:84-87`).
///
/// `tag.location()` prints as `namespace:path`, so the key holds a colon:
/// `com.minecolonies.coremod.research.tags.minecraft:iron_ores`.
pub fn tag_label(tag: &str) -> String {
    format!("com.minecolonies.coremod.research.tags.{tag}")
}

/// `Some((namespace, path))`, with the vanilla default applied and the empty
/// path refused — `Identifier::parse` accepts `""` (`Identifier::from_parts` only
/// checks characters), and a research can never be named by it.
fn split_id(text: &str) -> Result<(&str, &str), ApiError> {
    let (namespace, path) = match text.split_once(':') {
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", text),
    };
    if path.is_empty() || namespace.is_empty() || path.contains(':') {
        return Err(ApiError::NotAResourceLocation {
            text: text.to_string(),
        });
    }
    Ok((namespace, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seven ids, spelled exactly as the data spells them
    /// (`grep '"type"' researches/` counts 240 `item_simple`, 7 `item_tag`,
    /// 159 `building`, 23 `single-building`, 4 `alternate-building`, 0 of the
    /// other two).
    ///
    /// The costs come in `ModResearchCosts.java:15-17` order and the requirements
    /// in **registration** order (`ModResearchRequirementInitializer.java:23-27`:
    /// building, alternate-building, single-building, research) — that order is
    /// deliberate, not the alphabetical one.
    #[test]
    fn the_seven_ids_are_the_registry_names() {
        assert_eq!(
            CostKind::ALL.map(CostKind::id),
            [
                "minecolonies:item_simple",
                "minecolonies:item_list",
                "minecolonies:item_tag"
            ]
        );
        assert_eq!(
            RequirementKind::ALL.map(RequirementKind::id),
            [
                "minecolonies:building",
                "minecolonies:alternate-building",
                "minecolonies:single-building",
                "minecolonies:research"
            ]
        );
    }

    /// Every id round-trips through its own reader.
    #[test]
    fn every_kind_reads_its_own_id_back() {
        for kind in CostKind::ALL {
            assert_eq!(CostKind::of(kind.id()), Some(kind));
        }
        for kind in RequirementKind::ALL {
            assert_eq!(RequirementKind::of(kind.id()), Some(kind));
        }
    }

    /// `dispatch` answers for all seven, and refuses the one id that is an
    /// *effect* kind rather than a cost or a requirement.
    #[test]
    fn dispatch_covers_seven_ids_and_refuses_the_rest() {
        for kind in CostKind::ALL {
            assert_eq!(dispatch(kind.id()), Ok(Dispatched::Cost(kind)));
        }
        for kind in RequirementKind::ALL {
            assert_eq!(dispatch(kind.id()), Ok(Dispatched::Requirement(kind)));
        }
        for refused in [GLOBAL_EFFECT_ID, "minecolonies:effects/levelingmultiplier", ""] {
            let error = dispatch(refused).expect_err("not a cost, not a requirement");
            assert_eq!(error.name(), "minecolonies:research-api/unknown-kind");
        }
    }

    /// The order is requirements first: the ids do not collide today, so the
    /// order is only observable through the refusal's family name, which is what
    /// this pins.
    #[test]
    fn a_refused_type_is_named_as_a_cost() {
        match dispatch("minecolonies:nope") {
            Err(ApiError::UnknownKind { family, tag }) => {
                assert_eq!(family, Family::Cost);
                assert_eq!(tag, "minecolonies:nope");
            }
            other => panic!("expected UnknownKind, got {other:?}"),
        }
    }

    /// The effect registry holds one id, and it is not an effect *instance*.
    #[test]
    fn the_effect_kind_is_global_and_the_instances_are_not_kinds() {
        assert!(is_effect_kind("minecolonies:global"));
        assert!(!is_effect_kind("minecolonies:effects/levelingmultiplier"));
        assert_eq!(
            effect_id_of("minecolonies:levelingmultiplier").unwrap(),
            "minecolonies:effects/levelingmultiplier"
        );
    }

    /// `effect_id_of` on a block: the namespace is kept, the path is prefixed.
    /// `minecolonies:blockhutlibrary` is the library's hut block, and
    /// `civilian/keen` grants exactly `minecolonies:effects/blockhutlibrary`
    /// (`researches/civilian/keen.json`), which is the derivation working.
    #[test]
    fn a_block_derives_its_effect_id() {
        assert_eq!(
            effect_id_of("minecolonies:blockhutlibrary").unwrap(),
            "minecolonies:effects/blockhutlibrary"
        );
        let tree = crate::research_api::Tree::load().expect("the shipped table loads");
        let keen = tree.get("civilian/keen").expect("civilian/keen exists");
        assert_eq!(keen.effects[0].effect, "blockhutlibrary");
        assert_eq!(
            effect_id_of("stone").unwrap(),
            "minecraft:effects/stone",
            "a bare name is in the vanilla namespace"
        );
    }

    /// A block id that is not a resource location is refused, not guessed.
    #[test]
    fn a_bad_block_id_is_refused() {
        for bad in ["minecolonies:", ":", "a:b:c"] {
            let error = effect_id_of(bad).expect_err("{bad} is not an id");
            assert_eq!(
                error.name(),
                "minecolonies:research-api/not-a-resource-location"
            );
        }
    }

    /// The JSON quantity: absent is 1, zero is 1, negative is 1, and a real
    /// number is itself (`Math.max(…, 1)`).
    #[test]
    fn the_json_quantity_clamps_up_to_one() {
        assert_eq!(quantity_from_json(None), 1);
        assert_eq!(quantity_from_json(Some(0)), 1);
        assert_eq!(quantity_from_json(Some(-7)), 1);
        assert_eq!(quantity_from_json(Some(128)), 128);
        assert_eq!(quantity_from_json(Some(QUANTITY_DEFAULT)), 1);
    }

    /// The NBT quantity has no default and no clamp, so the port refuses what it
    /// cannot hold instead of importing a zero.
    #[test]
    fn the_nbt_quantity_refuses_what_the_json_path_would_clamp() {
        assert_eq!(quantity_from_nbt(Some(3)), Ok(3));
        assert_eq!(
            quantity_from_nbt(None),
            Err(ApiError::QuantityInvalid { found: 0 })
        );
        assert_eq!(
            quantity_from_nbt(Some(0)),
            Err(ApiError::QuantityInvalid { found: 0 })
        );
        assert_eq!(
            quantity_from_nbt(Some(-2)),
            Err(ApiError::QuantityInvalid { found: -2 })
        );
    }

    /// The branch type: two tags, and a typo is `DEFAULT` — the interface says
    /// "if no matching string is found, defaults to DEFAULT", and that is a
    /// promise the implementation keeps, unlike two of its neighbours.
    #[test]
    fn an_unknown_branch_type_falls_back_to_default() {
        assert_eq!(branch_kind("unlockables"), BranchKind::Unlockables);
        assert_eq!(branch_kind("default"), BranchKind::Default);
        assert_eq!(branch_kind("unlockable"), BranchKind::Default);
        assert_eq!(branch_kind(""), BranchKind::Default);
        assert_eq!(branch_tag(BranchKind::Unlockables), "unlockables");
        assert_eq!(branch_tag(BranchKind::Default), "default");
    }

    /// The four shipped branches round-trip their own kind, and the one that is
    /// not `DEFAULT` is the unlockable branch.
    #[test]
    fn the_shipped_branches_round_trip_their_kind() {
        for info in crate::research::BRANCHES {
            assert_eq!(branch_kind(branch_tag(info.kind)), info.kind);
        }
        let unlockable = Branch::Unlockable.info();
        assert_eq!(unlockable.kind, BranchKind::Unlockables);
        let unlocked: Vec<Branch> = crate::research::BRANCHES
            .iter()
            .filter(|info| info.kind == BranchKind::Unlockables)
            .map(|info| info.branch)
            .collect();
        assert_eq!(unlocked, vec![Branch::Unlockable], "one of the four");
    }

    /// A research's saved id is its path with the mod's namespace, which is what
    /// `LocalResearchFactory` writes for both the id and the branch.
    #[test]
    fn the_saved_ids_carry_the_mod_namespace() {
        assert_eq!(research_id("civilian/keen"), "minecolonies:civilian/keen");
        assert_eq!(branch_id(Branch::Civilian), "minecolonies:civilian");
        assert_eq!(branch_id(Branch::Unlockable), "minecolonies:unlockable");
    }

    /// The two labels a cost carries: the default joins with " / ", the tag form
    /// is a translation key that holds the tag's colon (`TagItemCost.java:84-87`).
    #[test]
    fn the_cost_labels_are_a_join_and_a_key() {
        assert_eq!(
            cost_label(&["minecraft:iron_ore", "minecraft:deepslate_iron_ore"]),
            "minecraft:iron_ore / minecraft:deepslate_iron_ore"
        );
        assert_eq!(cost_label(&["minecraft:book"]), "minecraft:book");
        assert_eq!(
            tag_label("minecraft:iron_ores"),
            "com.minecolonies.coremod.research.tags.minecraft:iron_ores"
        );
        assert!(COST_JOIN.contains(' '), "a spaced slash, not a slash");
    }

    /// The defaults this file states are the ones the *code* uses, not the ones
    /// the interfaces promise.
    #[test]
    fn the_defaults_are_the_code_s_not_the_javadoc_s() {
        assert_eq!(BRANCH_TIME_DEFAULT, 1.0);
        assert_eq!(BRANCH_SORT_DEFAULT, 1000, "the javadoc says 0");
        assert_eq!(EFFECT_LEVEL_DEFAULT, 1);
        // The three tree branches declare 1.0; the unlockable one declares 0.0
        // (`researches/unlockable.json`), which is why its researches finish on
        // their first study action.
        for info in crate::research::BRANCHES {
            let expected = if info.kind == BranchKind::Unlockables {
                0.0
            } else {
                BRANCH_TIME_DEFAULT
            };
            assert_eq!(info.base_time, expected, "{}", info.branch.path());
        }
    }
}
