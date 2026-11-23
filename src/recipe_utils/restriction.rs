//! The lines a custom recipe prints under its JEI card, and how a research id
//! becomes something a player can read.
//!
//! Java reference: `core/colony/crafting/GenericRecipeUtils.java:32-59`
//! (`calculateRestrictions`), `:129-151` (`getResearchDisplayName`),
//! `api/util/constant/TranslationConstants.java:746` (the key prefix),
//! `api/util/constant/BuildingConstants.java:11` (the level ceiling),
//! `core/colony/crafting/CustomRecipe.java` (the six fields read).
//!
//! **Four keys, and the order they are printed in.** A recipe prints at most one
//! *level* line and then one line per research — required ones in the order the
//! file lists them, then excluded ones (`:46-57`). The level line is a **single**
//! case: an exact level, a range, or nothing at all (`:36-45`).
//!
//! **The level rule has a hole that looks like a bug and is the rule.** `min ==
//! max` prints "only at level N". Otherwise a line is printed when `min > 1` **or**
//! `max < 5` — so `1..5`, the default pair (`CustomRecipe` leaves `min` at 0 and
//! `max` at 5), prints *nothing*, and `0..5` prints nothing either. A port that
//! printed a range for every unequal pair would put a line under 154 shipped
//! recipes that have none.
//!
//! **A research id is resolved twice, in this order.** First as a research id
//! (`getResearch`); if that misses, as an *effect* id (`getResearchForEffect`);
//! if that misses too the line is the literal `???` (`:150`), which is what a
//! datapack can produce by removing a research an effect still names.
//!
//! **What this file decides.** `getResearchForEffect` answers a `Set`, so when two
//! researches share an effect Java prints an **arbitrary** one of them
//! (`:146`, `iterator().next()`). [`display_name`] keeps the first name the tree
//! lists and [`ResearchTree::by_effect`] is documented to be a list, not a set, so
//! the caller decides the order once instead of the answer changing per run.

use mod_api::Identifier;

use crate::compatibility::Documented;
use crate::crafting::CrafterRecipe;

/// The four keys, spelled out. Java builds each one by concatenating
/// [`PARTIAL_JEI_INFO`](crate::compatibility::recipes::PARTIAL_JEI_INFO) with the
/// suffix at the call site (`:38`, `:43`, `:49`, `:55`); a test asserts the
/// prefix, so a key renamed on one side is a red test rather than a blank line.
pub const ONE_LEVEL_KEY: &str = "com.minecolonies.coremod.jei.onelevelrestriction";
/// The `min..max` key (`:43`).
pub const LEVEL_RANGE_KEY: &str = "com.minecolonies.coremod.jei.levelrestriction";
/// The "needs this research" key (`:49`).
pub const REQUIRED_RESEARCH_KEY: &str = "com.minecolonies.coremod.jei.minresearch";
/// The "excluded by this research" key (`:55`).
pub const EXCLUDED_RESEARCH_KEY: &str = "com.minecolonies.coremod.jei.maxresearch";

/// The literal Java prints for a research id it cannot resolve (`:150`).
pub const UNKNOWN_RESEARCH: &str = "???";

/// The highest building level a recipe is normally unlocked at:
/// `CONST_DEFAULT_MAX_BUILDING_LEVEL` (`api/util/constant/BuildingConstants.java:11`).
///
/// **Not the same constant as
/// [`MAX_BUILDING_LEVEL`](crate::compatibility::recipes::MAX_BUILDING_LEVEL)**, and
/// the pair is kept apart on purpose: that one is `Constants.java:20` and belongs
/// to the JEI column arithmetic, this one is `BuildingConstants.java:11` and is the
/// number the restriction rule compares against. Both are 5 today; a test asserts
/// they still agree, so the day one of them moves the other is not silently wrong.
pub const LEVEL_CEILING: Documented<i32> =
    Documented::new(5, "api/util/constant/BuildingConstants.java:11");

/// What a restriction line says, with the numbers still numbers.
///
/// Java hands `Component.translatable(key, args…)` to the client and the language
/// file formats it (`:38-56`). This port has no `Component` and does not own the
/// language file, so a restriction is its key plus its arguments, and
/// [`Arguments`] is the typed form of the numbers Java passes.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four keys of `:38-56`, and a fifth would need a Java line
pub enum Restriction {
    /// `onelevelrestriction`, one number (`:38-39`).
    OneLevel(i32),
    /// `levelrestriction`, two numbers (`:43-44`).
    LevelRange { min: i32, max: i32 },
    /// `minresearch`, one name (`:49-50`).
    Required(ResearchName),
    /// `maxresearch`, one name (`:55-56`).
    Excluded(ResearchName),
}

impl Restriction {
    /// The translation key this line uses.
    pub fn key(&self) -> &'static str {
        match self {
            Self::OneLevel(_) => ONE_LEVEL_KEY,
            Self::LevelRange { .. } => LEVEL_RANGE_KEY,
            Self::Required(_) => REQUIRED_RESEARCH_KEY,
            Self::Excluded(_) => EXCLUDED_RESEARCH_KEY,
        }
    }

    /// The arguments the key is given, in Java's order.
    pub fn arguments(&self) -> Arguments<'_> {
        match self {
            Self::OneLevel(level) => Arguments::Level(*level),
            Self::LevelRange { min, max } => Arguments::Range { min: *min, max: *max },
            Self::Required(name) | Self::Excluded(name) => Arguments::Research(name),
        }
    }
}

/// The arguments behind a restriction key, typed instead of `Object...`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one shape per key that carries arguments
pub enum Arguments<'a> {
    /// The single level of [`Restriction::OneLevel`].
    Level(i32),
    /// The two levels of [`Restriction::LevelRange`].
    Range { min: i32, max: i32 },
    /// The name of a research line, which is either the tree's name or `???`.
    Research(&'a ResearchName),
}

/// What the tree calls a research, or that it could not say.
///
/// `Named` holds the text the tree reported — Java's `research.getName()` is a
/// `Component` (`:138`), and the port has no way to flatten one, so the tree hands
/// over whatever string it resolved. `Unknown` is Java's literal (`:150`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: Java's two outcomes for an id, a name or the literal
pub enum ResearchName {
    /// The tree knows the id.
    Named(String),
    /// The tree knows neither the id nor the effect.
    Unknown,
}

impl ResearchName {
    /// The text a player sees: the name, or `???`.
    pub fn literal(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::Unknown => UNKNOWN_RESEARCH,
        }
    }
}

/// The two questions `getResearchDisplayName` asks the global research tree.
///
/// `by_id` is `getResearch(researchId)` (`:135`). `by_effect` is
/// `getResearchForEffect(effectId)` (`:142`), whose Java answer is a `Set`; this
/// trait answers a `Vec` because a set has no order to preserve and the port has
/// to fix one somewhere — the caller's insertion order is the only honest choice.
pub trait ResearchTree {
    /// The name this id is registered under, if it is a research id.
    fn by_id(&self, id: &Identifier) -> Option<String>;
    /// The names of the researches bound to this effect id, in the caller's own
    /// order.
    fn by_effect(&self, id: &Identifier) -> Vec<String>;
}

/// A research id as a player reads it — Java's `getResearchDisplayName`
/// (`:129-151`), in the same three steps.
pub fn display_name(id: &Identifier, tree: &dyn ResearchTree) -> ResearchName {
    if let Some(name) = tree.by_id(id) {
        return ResearchName::Named(name);
    }
    if let Some(first) = tree.by_effect(id).into_iter().next() {
        return ResearchName::Named(first);
    }
    ResearchName::Unknown
}

/// The restriction list of a custom recipe — Java's `calculateRestrictions`
/// (`:32-59`).
///
/// Java reads the tree through a singleton; this reads it through the argument, so
/// the same recipe can be rendered against two different tree states in a test.
pub fn calculate_restrictions(
    custom: &CrafterRecipe,
    tree: &dyn ResearchTree,
) -> Vec<Restriction> {
    let mut restrictions = Vec::new();

    // `:36-45` — one level, else a range, else nothing.
    if custom.min_level == custom.max_level {
        restrictions.push(Restriction::OneLevel(custom.min_level));
    } else if custom.min_level > 1 || custom.max_level < LEVEL_CEILING.value {
        restrictions.push(Restriction::LevelRange {
            min: custom.min_level,
            max: custom.max_level,
        });
    }

    // `:46-51` — required researches, in file order.
    for id in &custom.research_ids {
        restrictions.push(Restriction::Required(display_name(id, tree)));
    }

    // `:52-57` — excluded researches, in file order, after the required ones.
    for id in &custom.excluded_research_ids {
        restrictions.push(Restriction::Excluded(display_name(id, tree)));
    }

    restrictions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::ItemId;
    use crate::jobs::ToolKind;

    /// A tree that answers from two tables and nothing else.
    struct Table {
        ids: Vec<(String, String)>,
        effects: Vec<(String, Vec<String>)>,
    }

    impl Table {
        fn empty() -> Table {
            Table { ids: Vec::new(), effects: Vec::new() }
        }

        fn id(mut self, id: &str, name: &str) -> Table {
            self.ids.push((id.to_owned(), name.to_owned()));
            self
        }

        fn effect(mut self, id: &str, names: &[&str]) -> Table {
            self.effects
                .push((id.to_owned(), names.iter().map(|name| (*name).to_owned()).collect()));
            self
        }
    }

    impl ResearchTree for Table {
        fn by_id(&self, id: &Identifier) -> Option<String> {
            let wanted = format!("{}:{}", id.namespace(), id.path());
            self.ids
                .iter()
                .find(|(key, _)| *key == wanted)
                .map(|(_, name)| name.clone())
        }

        fn by_effect(&self, id: &Identifier) -> Vec<String> {
            let wanted = format!("{}:{}", id.namespace(), id.path());
            self.effects
                .iter()
                .find(|(key, _)| *key == wanted)
                .map(|(_, names)| names.clone())
                .unwrap_or_default()
        }
    }

    fn identifier(text: &str) -> Identifier {
        Identifier::parse(text).expect("a constant id")
    }

    /// The 16 fields of `CustomRecipe`, at the two defaults a file leaves them:
    /// `min-building-level` 0 and `max-building-level` 5 (`crafter.rs:264-265`).
    fn custom(min_level: i32, max_level: i32) -> CrafterRecipe {
        CrafterRecipe {
            id: None,
            crafter: "baker".to_owned(),
            inputs: Vec::new(),
            result: Some(ItemId::parse("result", "minecraft:bread").expect("a constant id")),
            count: 1,
            loot_table: None,
            tool: ToolKind::None,
            additional_output: Vec::new(),
            alternate_output: Vec::new(),
            intermediate: identifier("minecraft:air"),
            research_ids: Vec::new(),
            excluded_research_ids: Vec::new(),
            min_level,
            max_level,
            must_exist: false,
            show_tooltip: true,
        }
    }

    #[test]
    fn an_exact_level_prints_one_line_and_no_range() {
        let tree = Table::empty();
        let restrictions = calculate_restrictions(&custom(3, 3), &tree);
        assert_eq!(restrictions, vec![Restriction::OneLevel(3)]);
    }

    #[test]
    fn a_minimum_above_one_prints_the_range() {
        let tree = Table::empty();
        assert_eq!(
            calculate_restrictions(&custom(2, 5), &tree),
            vec![Restriction::LevelRange { min: 2, max: 5 }]
        );
    }

    #[test]
    fn a_maximum_below_five_prints_the_range() {
        let tree = Table::empty();
        assert_eq!(
            calculate_restrictions(&custom(1, 4), &tree),
            vec![Restriction::LevelRange { min: 1, max: 4 }]
        );
    }

    #[test]
    fn one_to_five_prints_nothing_at_all() {
        let tree = Table::empty();
        assert!(calculate_restrictions(&custom(1, 5), &tree).is_empty());
    }

    #[test]
    fn zero_to_five_prints_nothing_either_which_is_the_files_default() {
        // `min-building-level` is 0 when a file omits it (`crafter.rs:264`), and
        // `0 > 1` is false, so Java prints no level line for 154 shipped recipes.
        let tree = Table::empty();
        assert!(calculate_restrictions(&custom(0, 5), &tree).is_empty());
    }

    #[test]
    fn required_researches_come_after_the_level_line_in_file_order() {
        let tree = Table::empty()
            .id("minecolonies:research/one", "First")
            .id("minecolonies:research/two", "Second");
        let mut recipe = custom(0, 5);
        recipe.research_ids = vec![
            identifier("minecolonies:research/one"),
            identifier("minecolonies:research/two"),
        ];
        assert_eq!(
            calculate_restrictions(&recipe, &tree),
            vec![
                Restriction::Required(ResearchName::Named("First".to_owned())),
                Restriction::Required(ResearchName::Named("Second".to_owned())),
            ]
        );
    }

    #[test]
    fn excluded_researches_come_last() {
        let tree = Table::empty().id("minecolonies:research/off", "Off");
        let mut recipe = custom(6, 6);
        recipe.excluded_research_ids = vec![identifier("minecolonies:research/off")];
        assert_eq!(
            calculate_restrictions(&recipe, &tree),
            vec![
                Restriction::OneLevel(6),
                Restriction::Excluded(ResearchName::Named("Off".to_owned())),
            ]
        );
    }

    #[test]
    fn an_effect_id_resolves_to_the_first_of_its_researches() {
        let tree = Table::empty().effect("minecolonies:effect/farm", &["A", "B"]);
        assert_eq!(
            display_name(&identifier("minecolonies:effect/farm"), &tree),
            ResearchName::Named("A".to_owned())
        );
    }

    #[test]
    fn a_research_id_wins_over_an_effect_of_the_same_name() {
        // `:135-147`: `getResearch` is tried first and returns.
        let tree = Table::empty()
            .id("minecolonies:research/x", "By id")
            .effect("minecolonies:research/x", &["By effect"]);
        assert_eq!(
            display_name(&identifier("minecolonies:research/x"), &tree),
            ResearchName::Named("By id".to_owned())
        );
    }

    #[test]
    fn an_effect_with_no_research_and_no_id_is_the_literal_question_marks() {
        let tree = Table::empty().effect("minecolonies:effect/orphan", &[]);
        assert_eq!(
            display_name(&identifier("minecolonies:effect/orphan"), &tree),
            ResearchName::Unknown
        );
        assert_eq!(ResearchName::Unknown.literal(), "???");
    }

    #[test]
    fn every_key_carries_the_jei_prefix() {
        let prefix = crate::compatibility::recipes::PARTIAL_JEI_INFO.value;
        let all = [
            Restriction::OneLevel(1),
            Restriction::LevelRange { min: 1, max: 2 },
            Restriction::Required(ResearchName::Unknown),
            Restriction::Excluded(ResearchName::Unknown),
        ];
        for restriction in &all {
            assert!(
                restriction.key().starts_with(prefix),
                "{} misses {prefix}",
                restriction.key()
            );
        }
        assert_eq!(all[0].key(), ONE_LEVEL_KEY);
        assert_eq!(all[1].key(), LEVEL_RANGE_KEY);
        assert_eq!(all[2].key(), REQUIRED_RESEARCH_KEY);
        assert_eq!(all[3].key(), EXCLUDED_RESEARCH_KEY);
    }

    #[test]
    fn the_arguments_of_a_restriction_are_the_numbers_the_key_formats() {
        let name = ResearchName::Named("Farming".to_owned());
        assert_eq!(Restriction::OneLevel(4).arguments(), Arguments::Level(4));
        assert_eq!(
            Restriction::LevelRange { min: 2, max: 3 }.arguments(),
            Arguments::Range { min: 2, max: 3 }
        );
        assert_eq!(
            Restriction::Excluded(name.clone()).arguments(),
            Arguments::Research(&name)
        );
    }

    #[test]
    fn the_level_ceiling_still_agrees_with_the_jei_column_constant() {
        // Two Java constants with the same value today; the test is the alarm.
        assert_eq!(
            LEVEL_CEILING.value,
            crate::compatibility::recipes::MAX_BUILDING_LEVEL.value
        );
        assert_eq!(LEVEL_CEILING.source, "api/util/constant/BuildingConstants.java:11");
    }
}
