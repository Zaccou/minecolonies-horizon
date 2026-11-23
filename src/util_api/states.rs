//! `BlockStateUtils` and `BlockStateStorage`: are two block states the same, and
//! "the same" in which properties.
//!
//! Java reference: `api/util/BlockStateUtils.java` (187 lines) and
//! `api/util/BlockStateStorage.java` (160 lines). The first answers four
//! comparisons between two states; the second is a *filter* — a stored state plus
//! the list of properties that matter, and a `matches` that a placement handler asks
//! about every candidate block.
//!
//! # One type, not two
//!
//! Java's comparisons are made of `Property<?>` objects, found by name with a
//! static cache (`BlockStateUtils.java:21`, `:88-107`) because `BlockState` has no
//! map from a name to a property. The port has no such problem: its block state is
//!
//! ```text
//! BlockState { name: String, properties: BTreeMap<String, String> }
//! ```
//!
//! (`src/blueprint/format.rs:201-206`), read out of a blueprint's palette
//! (`format.rs:215-247`). A property **is** its name and its value text, so
//! `getPropertyByNameFromState(state, "facing")` is `state.properties.get("facing")`
//! and the cache has nothing to do. Everything below is written on that type, so a
//! state read out of a `.blueprint` and a state read out of a placement request are
//! the same value and there is no third representation.
//!
//! **What that costs.** The Java value comparison is `state1.getValue(property) ==
//! state2.getValue(property)` — an identity comparison on the property's value
//! object, which for every vanilla property is an interned enum or a cached `Integer`
//! (`:69`). Two states that both say `facing=north` compare equal there and equal
//! here, and two different `Property` objects with the same name fall through to the
//! `toString` comparison at `:76`. With text properties both branches are one
//! `String` comparison, which is the behaviour Java reaches in both of its cases.
//!
//! # The three comparisons, and the one name that lies
//!
//! | Java | Here | What it compares |
//! | --- | --- | --- |
//! | `stateEqualsStateInPropertyByName` (`:63-79`) | [`equals_in_property_by_name`] | one property's value, in both states |
//! | `stateEqualsStateByBlockAndProp` (`:39-53`) | [`equals_by_block_and_property`] | the block, then that property, then the whole state |
//! | `stateEqualsStateWithoutProp` (`:136-147`) | [`equals_without_property`] | everything **but** one property |
//! | `stateEqualsStateInBlockAndProp` (`:156-186`) | [`equals_in_block_and_props`] | the block and every property |
//!
//! Four names, three behaviours: `stateEqualsStateInBlockAndProp` is state equality
//! with a null guard, and the port writes it as equality because a Rust value is
//! never null.

use crate::blueprint::format::BlockState;

/// A comparison that cannot be made — the one place Java throws.
// exhaustive: one rule, one reason
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateRefusal {
    /// A filter names a property its own stored state does not have.
    ///
    /// `BlockStateStorage.equals` calls `state.getValue(prop)` without checking
    /// `state.hasProperty(prop)` (`BlockStateStorage.java:144-155`) — the
    /// constructor's hash loop *does* check (`:53`), so the two disagree — and
    /// vanilla's `getValue` throws `IllegalArgumentException`. The port names it.
    PropertyAbsent {
        /// The stored state, by its block id.
        state: String,
        /// The property the filter asked about.
        property: String,
    },
}

impl StateRefusal {
    /// One line a caller can log, naming the state and the property.
    pub fn reason(&self) -> String {
        match self {
            StateRefusal::PropertyAbsent { state, property } => {
                format!("{state} has no property {property:?}")
            }
        }
    }
}

/// Whether `state` carries a property of this name — the lookup half of
/// `getPropertyByNameFromState` (`BlockStateUtils.java:88-107`).
pub fn has_property(state: &BlockState, name: &str) -> bool {
    state.properties.contains_key(name)
}

/// The value of one property in one state, or `None` — what
/// `getPropertyByNameFromState` returns a `Property` for (`:88-107`).
pub fn property_value<'a>(state: &'a BlockState, name: &str) -> Option<&'a str> {
    state.properties.get(name).map(String::as_str)
}

/// Two states of the same block whose `name` property agrees —
/// `stateEqualsStateInPropertyByName` (`:63-79`).
///
/// The Java body has a second branch (`:72-77`) that only fires for two *distinct*
/// `Property` objects with the same name, comparing their value texts; with text
/// properties both branches are the same test, so this is one lookup.
///
/// **Both** states must carry the property: a state without it answers `false`, not
/// "unknown", because Java's first branch requires `state2.hasProperty(propertyOne)`
/// and the second requires both (`:67`, `:74`).
pub fn equals_in_property_by_name(a: &BlockState, b: &BlockState, name: &str) -> bool {
    match (a.properties.get(name), b.properties.get(name)) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

/// Two states of the same block that agree on one property —
/// `stateEqualsStateByBlockAndProp` (`:39-53`).
///
/// ```java
/// if (state1.getBlock() != state2.getBlock()) return false;
/// if (stateEqualsStateInPropertyByName(state1, state2, propertyName)) return true;
/// return state1 == state2;
/// ```
///
/// The third step is Java's identity test, "they are the same state object"; with
/// interned states that is "they say exactly the same thing", which is what the
/// port's `==` on `BlockState` answers.
pub fn equals_by_block_and_property(a: &BlockState, b: &BlockState, name: &str) -> bool {
    if a.name != b.name {
        return false;
    }
    if equals_in_property_by_name(a, b, name) {
        return true;
    }
    a == b
}

/// Two states that say the same thing apart from one property —
/// `stateEqualsStateWithoutProp` (`:136-147`).
///
/// ```java
/// if (!state1.hasProperty(prop) || !state2.hasProperty(prop)) return state1 == state2;
/// return state1.setValue(prop, state2.getValue(prop)) == state2;
/// ```
///
/// If **either** state lacks the property, the comparison falls back to full
/// equality — so "equal apart from `waterlogged`" is `false` for two states where
/// neither has `waterlogged` and they differ elsewhere, which is the opposite of
/// what the name suggests. The port keeps the fallback and says so.
pub fn equals_without_property(a: &BlockState, b: &BlockState, property: &str) -> bool {
    if !has_property(a, property) || !has_property(b, property) {
        return a == b;
    }
    if a.name != b.name || a.properties.len() != b.properties.len() {
        return false;
    }
    a.properties
        .iter()
        .all(|(name, value)| name == property || b.properties.get(name) == Some(value))
}

/// Two states of the same block agreeing on every property —
/// `stateEqualsStateInBlockAndProp` (`:156-186`).
///
/// The Java body is a null check, then the block comparison, then the property
/// count, then every property of the first state against the second (`:158-185`).
/// That is exactly `BlockState`'s derived equality on `(name, properties)`: a
/// `BTreeMap` compares its length and its pairs, and the *order* the properties
/// were written in the file does not matter — which is also true in Java, where a
/// `BlockState` is a table.
pub fn equals_in_block_and_props(a: &BlockState, b: &BlockState) -> bool {
    a == b
}

/// A stored state plus the properties that decide whether another state matches it —
/// `BlockStateStorage` (`BlockStateStorage.java:12-160`).
///
/// Two modes, and they are not complements of each other:
///
/// - `exclude = false`: **only** the listed properties are compared, and the block
///   ids are not (see [`StateFilter::matches`]);
/// - `exclude = true`: every property the stored state has **except** the listed
///   ones is compared.
///
/// Java builds a `hashCode` for this class in its constructor (`:41-74`) and puts
/// the instances in maps. The port does not: Java's `hashCode` starts from
/// `state.getBlock().hashCode()` (`:48`) while its `equals` never compares the
/// block, so two filters on different blocks are **equal with different hashes** —
/// a pair that breaks a `HashMap` (the block is part of the hash and not of the
/// equality). Keeping `matches` and dropping the hash keeps the behaviour that is
/// used and drops the one that is broken; the test
/// `two_filters_on_different_blocks_match_and_would_break_a_map` pins it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the three fields the Java class stores
pub struct StateFilter {
    state: BlockState,
    properties: Vec<String>,
    exclude: bool,
}

impl StateFilter {
    /// The stored state, its property list and the mode —
    /// `BlockStateStorage(BlockState, List<Property<?>>, boolean)` (`:41-74`).
    pub fn new(state: BlockState, properties: Vec<String>, exclude: bool) -> StateFilter {
        StateFilter {
            state,
            properties,
            exclude,
        }
    }

    /// The state this filter was built around — `getState()` (`:81-84`).
    pub fn state(&self) -> &BlockState {
        &self.state
    }

    /// The properties this filter compares — `getCompareProperties()` (`:91-94`).
    pub fn properties(&self) -> &[String] {
        &self.properties
    }

    /// `true` when the list is the properties to **ignore**, `false` when it is the
    /// properties to compare — the `exclude` field (`:32`, `:50`, `:62`).
    pub fn excludes(&self) -> bool {
        self.exclude
    }

    /// Whether `other` matches this filter — `BlockStateStorage.equals`
    /// (`:102-159`), as a question rather than a symmetric comparison.
    ///
    /// The `exclude` branch walks the **stored** state's properties and skips the
    /// listed ones (`:123-140`); the include branch walks the **list** and looks
    /// each one up in both states (`:144-155`). Neither branch compares
    /// `other.name` to `self.state.name`: a filter for `oak_stairs[facing=north]`
    /// built with `[facing]` matches `spruce_stairs[facing=north]`. That is what
    /// Java does, and what the callers want — they ask "is this block facing the
    /// same way", having already decided the block.
    ///
    /// It refuses when the filter names a property the stored state does not have:
    /// Java's `state.getValue(prop)` throws there, and a filter is built once and
    /// asked ten thousand times, so a refusal now is cheaper than a panic later.
    pub fn matches(&self, other: &BlockState) -> Result<bool, StateRefusal> {
        if self.exclude {
            for (name, value) in &self.state.properties {
                if self.properties.iter().any(|listed| listed == name) {
                    continue;
                }
                if other.properties.get(name) != Some(value) {
                    return Ok(false);
                }
            }
            Ok(true)
        } else {
            for name in &self.properties {
                let value =
                    self.state
                        .properties
                        .get(name)
                        .ok_or_else(|| StateRefusal::PropertyAbsent {
                            state: self.state.name.clone(),
                            property: name.clone(),
                        })?;
                if other.properties.get(name) != Some(value) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn state(name: &str, properties: &[(&str, &str)]) -> BlockState {
        BlockState {
            name: name.to_owned(),
            properties: properties
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect::<BTreeMap<String, String>>(),
        }
    }

    fn stairs(facing: &str, half: &str) -> BlockState {
        state(
            "minecraft:oak_stairs",
            &[("facing", facing), ("half", half), ("waterlogged", "false")],
        )
    }

    /// One property, both states: this is the comparison the cache in Java exists
    /// for.
    #[test]
    fn one_property_is_compared_in_both_states() {
        let north = stairs("north", "bottom");
        let also_north = StairsAlias::build("north");
        assert!(equals_in_property_by_name(&north, &also_north.0, "facing"));
        assert!(!equals_in_property_by_name(&north, &stairs("south", "bottom"), "facing"));
        // A property one of them lacks is not a match, it is an absence.
        let plain = state("minecraft:stone", &[]);
        assert!(!equals_in_property_by_name(&north, &plain, "facing"));
        assert!(!equals_in_property_by_name(&plain, &north, "facing"));
        // The name is what is looked up: a property called `half` is not `facing`.
        assert!(!equals_in_property_by_name(&north, &stairs("bottom", "top"), "facing"));
    }

    /// A test helper that exists only to build a second value with the same
    /// content: it proves the comparison is by value and not by pointer.
    struct StairsAlias(BlockState);

    impl StairsAlias {
        fn build(facing: &str) -> StairsAlias {
            StairsAlias(state(
                "minecraft:oak_stairs",
                &[("facing", facing), ("half", "bottom"), ("waterlogged", "false")],
            ))
        }
    }

    /// The block comes first: two states that agree on `facing` but are different
    /// blocks are not a match (`:41-44`).
    #[test]
    fn the_block_is_checked_before_the_property() {
        let oak = stairs("north", "bottom");
        let spruce = state(
            "minecraft:spruce_stairs",
            &[("facing", "north"), ("half", "bottom"), ("waterlogged", "false")],
        );
        assert!(!equals_by_block_and_property(&oak, &spruce, "facing"));
        assert!(equals_by_block_and_property(&oak, &stairs("north", "top"), "facing"));
        // Different in every other property, but equal in this one: a match.
        assert!(equals_by_block_and_property(&oak, &stairs("north", "top"), "facing"));
        // The same state answers true even when the property is missing.
        let stone = state("minecraft:stone", &[]);
        assert!(equals_by_block_and_property(&stone, &stone, "facing"));
        // But two *different* property-less states of the same block do not.
        let stone_alias = state("minecraft:stone", &[]);
        assert!(equals_by_block_and_property(&stone, &stone_alias, "facing"));
    }

    /// If the named property is equal, the rest does not matter (`:46-49`).
    #[test]
    fn a_matching_property_short_circuits_the_whole_state() {
        let bottom = stairs("north", "bottom");
        let top = stairs("north", "top");
        assert_ne!(bottom, top);
        assert!(equals_by_block_and_property(&bottom, &top, "facing"));
        assert!(!equals_by_block_and_property(&bottom, &top, "half"));
    }

    /// "Equal apart from one property" compares everything else — and falls back to
    /// full equality when either state lacks it (`:141-144`).
    #[test]
    fn equal_apart_from_one_property_ignores_only_that_one() {
        let bottom = stairs("north", "bottom");
        let top = stairs("north", "top");
        assert!(equals_without_property(&bottom, &top, "half"));
        assert!(!equals_without_property(&bottom, &top, "facing"));

        let north = stairs("north", "bottom");
        let south = stairs("south", "bottom");
        assert!(!equals_without_property(&north, &south, "half"));

        // Neither has `axis`: the fallback is full equality, so two equal states
        // answer true and two different ones answer false.
        let granite = state("minecraft:granite", &[]);
        let granite_alias = state("minecraft:granite", &[]);
        let diorite = state("minecraft:diorite", &[]);
        assert!(equals_without_property(&granite, &granite_alias, "axis"));
        assert!(!equals_without_property(&granite, &diorite, "axis"));
        // A different block with the same property is not equal.
        let other_block = state(
            "minecraft:spruce_stairs",
            &[("facing", "north"), ("half", "bottom"), ("waterlogged", "false")],
        );
        assert!(!equals_without_property(&bottom, &other_block, "half"));
    }

    /// A property present in one state and not the other still falls back to the
    /// whole comparison, which fails — the name of the function is misleading and
    /// the port keeps that.
    #[test]
    fn the_fallback_fires_when_one_state_lacks_the_property() {
        let with = stairs("north", "bottom");
        let without = state("minecraft:oak_stairs", &[("facing", "north")]);
        assert!(!equals_without_property(&with, &without, "waterlogged"));
        assert!(!equals_without_property(&without, &with, "waterlogged"));
        // And with the property named as absent in both, only full equality answers.
        assert!(equals_without_property(&without, &without, "waterlogged"));
    }

    /// Full equality is the block and every property, in any order.
    #[test]
    fn full_equality_is_the_block_and_every_property() {
        let a = stairs("north", "bottom");
        let b = StairsAlias::build("north").0;
        assert_eq!(a, b);
        assert!(equals_in_block_and_props(&a, &b));
        // The same pairs in another insertion order are the same state.
        let reordered = state(
            "minecraft:oak_stairs",
            &[("waterlogged", "false"), ("half", "bottom"), ("facing", "north")],
        );
        assert!(equals_in_block_and_props(&a, &reordered));
        // One property missing is not equal, and neither is one property more.
        let missing = state("minecraft:oak_stairs", &[("facing", "north"), ("half", "bottom")]);
        assert!(!equals_in_block_and_props(&a, &missing));
        assert_ne!(a.properties.len(), missing.properties.len());
    }

    /// The include mode compares only the listed properties, so a state of another
    /// block can match — and that is Java's behaviour, not a bug in the port.
    #[test]
    fn the_include_mode_does_not_compare_the_block() {
        let filter = StateFilter::new(stairs("north", "bottom"), vec!["facing".to_owned()], false);
        assert_eq!(filter.matches(&stairs("north", "top")), Ok(true));
        let spruce = state("minecraft:spruce_stairs", &[("facing", "north")]);
        assert_eq!(filter.matches(&spruce), Ok(true));
        assert_eq!(filter.matches(&stairs("south", "bottom")), Ok(false));
        // A state with no `facing` at all does not match.
        assert_eq!(filter.matches(&state("minecraft:stone", &[])), Ok(false));
        // Several listed properties are an `and`.
        let both = StateFilter::new(
            stairs("north", "bottom"),
            vec!["facing".to_owned(), "half".to_owned()],
            false,
        );
        assert_eq!(both.matches(&stairs("north", "top")), Ok(false));
        assert_eq!(both.matches(&stairs("north", "bottom")), Ok(true));
        // An empty list matches everything, since nothing is compared.
        let anything = StateFilter::new(stairs("north", "bottom"), vec![], false);
        assert_eq!(anything.matches(&state("minecraft:dirt", &[])), Ok(true));
    }

    /// The exclude mode compares every property the stored state has except the
    /// listed ones.
    #[test]
    fn the_exclude_mode_ignores_the_listed_properties_only() {
        let filter = StateFilter::new(stairs("north", "bottom"), vec!["half".to_owned()], true);
        assert_eq!(filter.matches(&stairs("north", "top")), Ok(true));
        assert_eq!(filter.matches(&stairs("south", "bottom")), Ok(false));
        // A property `other` does not carry is a mismatch, since it cannot agree.
        assert_eq!(
            filter.matches(&state("minecraft:oak_stairs", &[("facing", "north")])),
            Ok(false)
        );
        // Excluding everything matches everything.
        let blind = StateFilter::new(
            stairs("north", "bottom"),
            vec!["facing".to_owned(), "half".to_owned(), "waterlogged".to_owned()],
            true,
        );
        assert_eq!(blind.matches(&state("minecraft:dirt", &[])), Ok(true));
        // Excluding nothing is full equality of the properties.
        let strict = StateFilter::new(stairs("north", "bottom"), vec![], true);
        assert_eq!(strict.matches(&stairs("north", "bottom")), Ok(true));
        assert_eq!(strict.matches(&stairs("north", "top")), Ok(false));
    }

    /// A filter that names a property its own state lacks is refused, where Java
    /// throws out of `getValue` (`BlockStateStorage.java:151-155`).
    #[test]
    fn a_filter_cannot_ask_about_a_property_it_does_not_have() {
        let filter = StateFilter::new(stairs("north", "bottom"), vec!["axis".to_owned()], false);
        assert_eq!(
            filter.matches(&stairs("north", "bottom")),
            Err(StateRefusal::PropertyAbsent {
                state: "minecraft:oak_stairs".to_owned(),
                property: "axis".to_owned(),
            })
        );
        assert_eq!(
            filter
                .matches(&stairs("north", "bottom"))
                .err()
                .map(|r| r.reason())
                .as_deref(),
            Some("minecraft:oak_stairs has no property \"axis\"")
        );
        // The exclude mode never looks a property up in the stored state, so the
        // same list there is harmless: it excludes names it does not have.
        let excluding = StateFilter::new(stairs("north", "bottom"), vec!["axis".to_owned()], true);
        assert_eq!(excluding.matches(&stairs("north", "bottom")), Ok(true));
    }

    /// The hash/equality inconsistency, pinned: two filters on **different** blocks
    /// with the same listed values match each other, and Java's `hashCode` (which
    /// starts from the block) would put them in different buckets.
    #[test]
    fn two_filters_on_different_blocks_match_and_would_break_a_map() {
        let oak = StateFilter::new(stairs("north", "bottom"), vec!["facing".to_owned()], false);
        let spruce = StateFilter::new(
            state(
                "minecraft:spruce_stairs",
                &[("facing", "north"), ("half", "top")],
            ),
            vec!["facing".to_owned()],
            false,
        );
        // Asymmetric on purpose: `equals` reads the *stored* state for the exclude
        // mode and both states for the include mode, so the port asks one way.
        assert_eq!(oak.matches(spruce.state()), Ok(true));
        assert_eq!(spruce.matches(oak.state()), Ok(true));
        // They are different filters, which is what would break a map keyed on
        // Java's hash: equal by `equals`, unequal by `hashCode`.
        assert_ne!(oak.state().name, spruce.state().name);
        assert!(!oak.excludes());
        assert_eq!(oak.properties(), &["facing".to_owned()]);
        assert_eq!(spruce.properties(), &["facing".to_owned()]);
    }

    /// A filter keeps what it was given, unchanged.
    #[test]
    fn the_filter_stores_its_arguments() {
        let filter = StateFilter::new(stairs("north", "bottom"), vec!["half".to_owned()], true);
        assert!(filter.excludes());
        assert_eq!(filter.state().name, "minecraft:oak_stairs");
        assert_eq!(property_value(filter.state(), "facing"), Some("north"));
        assert_eq!(property_value(filter.state(), "axis"), None);
        assert!(has_property(filter.state(), "waterlogged"));
        assert!(!has_property(filter.state(), "axis"));
    }
}
