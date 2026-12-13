//! What turns a resolved storage into a *generic* recipe, and how its inputs are
//! filtered for display.
//!
//! Java reference: `core/colony/crafting/GenericRecipeUtils.java:61-68` (`create`),
//! `:79-115` (`filterInputs`), `:117-127` (`isDomumRecipe`),
//! `api/crafting/GenericRecipe.java:81-87` (`withRecipeId`), `:294-309`
//! (`builder(IRecipeStorage)`), `:393-398` (`getPrimaryOutput`),
//! `api/crafting/IGenericRecipe.java:29-32` (a custom recipe's grid size).
//!
//! **The two types are not redefined here.** `crafting_api::recipes` already ports
//! `GenericRecipe` and `RecipeStorage` (`crafting_api/recipes.rs:57`, `:561`), and
//! its `GenericRecipe::from_storage` **is** Java's `builder(IRecipeStorage)`
//! (`:294-309`) — one one-element slot per cleaned input, the primary output
//! followed by the alternates, the grid size and the intermediate carried over.
//! What this file adds is the two things that conversion does not do: the
//! restriction list and the sort level, which `create` applies on top.
//!
//! **The `restrictions` field is Java's, and `create` now writes it.** The class
//! has a `restrictions` supplier (`GenericRecipe.java:52`, `:422-426`) and
//! `crafting_api`'s `GenericRecipe` carries the field (`from_storage` leaves it
//! empty, the supplier's default). [`Restricted`] still carries the pair — the
//! recipe plus the same lines — for the callers that already read them there;
//! `RecipeStorage::generic` is the production caller that takes the recipe
//! alone, restrictions included.
//!
//! **The Domum rule, and why it inverts the default.** For most recipes an
//! ingredient the filter knows nothing about is *kept* — "don't remove what you
//! cannot judge" (`:83-86`). Domum Ornamentum breaks that: one retexturable block
//! recipe carries every material in the game as an alternative for the same slot
//! (`:84-86`), so a don't-care would list all of them. Hence
//! `fallbackAccept = !isDomumRecipe(recipe)` (`:87`).
//!
//! **What "materially textured" needs, and what the port cannot answer.** Java
//! asks the block registry: `output.getItem() instanceof BlockItem` and
//! `blockItem.getBlock() instanceof IMateriallyTexturedBlock` (`:122-125`). The
//! first half is a host call the SDK has (`Host::item_block`,
//! `horizon-mod-vocab/src/host/block_states.rs:56`); the second is Domum's own
//! type, which no crate here can name. So the question is the [`TexturedBlocks`]
//! trait and the two possible providers are in `MANQUANT.md` §1.
//!
//! **Two decisions, both visible in the types.**
//!
//! * `filterInputs` answers **the same object** when nothing changed (`:109-112`),
//!   which Rust cannot express with a return type of `GenericRecipe` without
//!   claiming a copy is the original. [`Filtered`] says which of the two happened.
//! * A slot whose every alternative was rejected keeps its original contents
//!   (`:97-103`) — Java's reason is that another rule may still allow the recipe,
//!   and emptying the slot would claim otherwise. That slot does **not** count as a
//!   modification (`:104` runs after the `continue`), so a recipe filtered down to
//!   only such slots is reported unchanged.

use crate::crafting::CrafterRecipe;
use crate::crafting_api::{GenericRecipe, ItemStorage, RecipeStorage};
use mod_api::Identifier;

use super::restriction::{ResearchTree, Restriction, calculate_restrictions};

/// "Is this item a block whose texture a player picks?" — Java's
/// `getItem() instanceof BlockItem && getBlock() instanceof IMateriallyTexturedBlock`
/// (`:122-125`).
///
/// **Only the second half is unanswerable, and the first half is a host call.**
/// `Host::item_block(item: ItemKey) -> Option<BlockKey>`
/// (`horizon-mod-vocab/src/host/block_states.rs:56`) is exactly Java's
/// `instanceof BlockItem` plus `getBlock()`; what no crate exposes is whether that
/// block implements Domum's `IMateriallyTexturedBlock`. The trait is one method
/// rather than one per check because an implementation needs both halves anyway,
/// and `MANQUANT.md` §1 says which two routes can supply the missing one.
pub trait TexturedBlocks {
    fn is_materially_textured(&self, item: &crate::crafting::ItemId) -> bool;
}

/// A recipe plus the restriction lines Java keeps inside it.
///
/// `recipe` is `crafting_api`'s value, already shaped by
/// `GenericRecipe::from_storage`; `restrictions` is what `calculateRestrictions`
/// produced, the same lines `create` also stored on `recipe.restrictions`, and
/// `recipe.level_sort` has been set to the custom recipe's minimum level
/// (`GenericRecipeUtils.java:62-67`).
#[derive(Clone, Debug)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Restricted {
    /// The generic view of the storage.
    pub recipe: GenericRecipe,
    /// The lines printed under the card, in Java's order.
    pub restrictions: Vec<Restriction>,
}

impl Restricted {
    /// The same pair after [`filter_inputs`], restrictions included.
    ///
    /// Java's rebuild copies the whole recipe — restrictions field and all
    /// (`GenericRecipe.java:62-74`) — so a filtered card keeps its lines. This is
    /// that guarantee, on the two halves the port splits them into.
    pub fn filter_inputs<F>(&self, predicate: F, blocks: &dyn TexturedBlocks) -> Restricted
    where
        F: Fn(&ItemStorage) -> Option<bool>,
    {
        let recipe = match filter_inputs(&self.recipe, predicate, blocks) {
            Filtered::Unchanged => self.recipe.clone(),
            Filtered::Modified(recipe) => recipe,
        };
        Restricted { recipe, restrictions: self.restrictions.clone() }
    }
}

/// `withRecipeId` (`GenericRecipe.java:81-87`): a `null` id, or one whose *path* is
/// empty, becomes no id at all.
///
/// **This step is missing from `crafting_api`'s `from_storage`**, which copies
/// `storage.source` as it stands (`crafting_api/recipes.rs:584-607`). The case is
/// reachable: `Identifier::parse("minecolonies:")` is accepted with an empty path
/// (`horizon-core/src/identifier.rs:55-57`), where Java's `ResourceLocation` would
/// report the same emptiness and `withRecipeId` would drop the id. `create` applies
/// the rule; moving it into `from_storage` would fix every other caller too, and
/// that is a one-line change in a file this module does not own.
pub fn normalise_recipe_id(id: Option<Identifier>) -> Option<Identifier> {
    match id {
        Some(id) if id.path().is_empty() => None,
        other => other,
    }
}

/// `create` (`GenericRecipeUtils.java:61-68`): the storage's own shape, then the
/// custom recipe's restrictions and sort level.
///
/// The shape is `crafting_api::recipes::GenericRecipe::from_storage`; this function
/// is the two `with…` calls Java makes after it, plus the id normalisation those
/// calls include. Java reads the research tree through
/// `IGlobalResearchTree.getInstance()`; here the tree is an argument, so nothing in
/// this module reaches a global.
pub fn create(
    custom: &CrafterRecipe,
    storage: &RecipeStorage,
    tree: &dyn ResearchTree,
) -> Restricted {
    let mut recipe = GenericRecipe::from_storage(storage);
    // `:301` — `withRecipeId(storage.getRecipeSource())`.
    recipe.recipe_id = normalise_recipe_id(recipe.recipe_id.take());
    // `:66` — `withLevelSort(customRecipe.getMinBuildingLevel())`, which is *not*
    // the `-1` `from_storage` leaves behind.
    recipe.level_sort = custom.min_level;
    // `:65` — `withRestrictions(calculateRestrictions(customRecipe))`: the lines
    // land on the recipe itself, not only beside it.
    let restrictions = calculate_restrictions(custom, tree);
    recipe.restrictions = restrictions.clone();
    Restricted { recipe, restrictions }
}

/// `isDomumRecipe` (`:117-127`): a recipe with no output is not one, and an output
/// that is an empty stack is no output (`output.isEmpty()`, `:120`).
pub fn is_domum_recipe(recipe: &GenericRecipe, blocks: &dyn TexturedBlocks) -> bool {
    match recipe.primary_output() {
        Some(output) if !output.is_empty() => blocks.is_materially_textured(output.item()),
        _ => false,
    }
}

/// What [`filter_inputs`] did.
#[derive(Clone, Debug)]
// exhaustive: the two answers Java's identity comparison distinguishes
pub enum Filtered {
    /// Nothing was dropped: Java returns the argument itself (`:109-112`).
    Unchanged,
    /// At least one slot lost an alternative.
    Modified(GenericRecipe),
}

impl Filtered {
    /// Whether an input was dropped.
    pub fn is_modified(&self) -> bool {
        matches!(self, Self::Modified(_))
    }
}

/// Drop every alternative the predicate rejects — `filterInputs` (`:79-115`).
///
/// The predicate is `OptionalPredicate<ItemStack>` in Java: `None` means "no
/// opinion", and what that costs depends on [`is_domum_recipe`]. Java reads the
/// block registry itself; the registry is the `blocks` argument here.
pub fn filter_inputs<F>(
    recipe: &GenericRecipe,
    predicate: F,
    blocks: &dyn TexturedBlocks,
) -> Filtered
where
    F: Fn(&ItemStorage) -> Option<bool>,
{
    // `:87` — Domum keeps only what passes explicitly, everything else keeps what
    // does not fail.
    let fallback_accept = !is_domum_recipe(recipe, blocks);

    let mut new_inputs: Vec<Vec<ItemStorage>> = Vec::with_capacity(recipe.inputs.len());
    let mut modified = false;

    for slot in &recipe.inputs {
        let new_slot: Vec<ItemStorage> = slot
            .iter()
            .filter(|stack| predicate(stack).unwrap_or(fallback_accept))
            .cloned()
            .collect();

        if new_slot.is_empty() && !slot.is_empty() {
            // `:97-103` — never reduce a slot to nothing; another rule may still
            // allow the whole recipe, and this slot is not the one that decided.
            new_inputs.push(slot.clone());
            continue;
        }

        // `:104` — a size comparison, not a content comparison, and it runs only
        // for the slots that got past the guard above.
        modified |= new_slot.len() != slot.len();
        new_inputs.push(new_slot);
    }

    if !modified {
        return Filtered::Unchanged;
    }

    // `:114` — `GenericRecipe.builder(recipe).withInputs(newInputs).build()`: every
    // other field survives, which is what cloning and replacing the one field does.
    let mut rebuilt = recipe.clone();
    rebuilt.inputs = new_inputs;
    Filtered::Modified(rebuilt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::ItemId;
    use crate::crafting_api::Builder;
    use crate::jobs::ToolKind;
    use crate::recipe_utils::restriction::ResearchName;

    const STONE: &str = "minecraft:stone";
    const DIRT: &str = "minecraft:dirt";
    const BRICKS: &str = "domum_ornamentum:bricks";

    /// A block table that answers yes for the items it names and no for the rest.
    struct Textured(Vec<&'static str>);

    impl TexturedBlocks for Textured {
        fn is_materially_textured(&self, item: &ItemId) -> bool {
            let name = item.name().as_str();
            self.0.iter().any(|known| *known == name)
        }
    }

    /// A tree that knows nothing: every research id is the literal.
    struct NoResearch;

    impl ResearchTree for NoResearch {
        fn by_id(&self, _id: &Identifier) -> Option<String> {
            None
        }

        fn by_effect(&self, _id: &Identifier) -> Vec<String> {
            Vec::new()
        }
    }

    fn item(name: &str, amount: u32) -> ItemStorage {
        ItemStorage::new(ItemId::parse("input", name).expect("a constant id"), amount)
    }

    /// An item and its count, which is all a test wants to compare — `ItemStorage`
    /// has no `PartialEq`.
    fn pairs(slot: &[ItemStorage]) -> Vec<(&str, u32)> {
        slot.iter().map(|stack| (stack.item().name().as_str(), stack.amount())).collect()
    }

    fn storage() -> RecipeStorage {
        Builder::default()
            .with_source(Some(Identifier::parse("minecolonies:baker/bread").expect("a constant id")))
            .with_inputs(vec![item(STONE, 3), item(DIRT, 1)])
            .with_primary_output(Some(item("minecraft:bread", 2)))
            .with_alternate_outputs(vec![item("minecraft:toast", 1)])
            .with_grid_size(2)
            .build()
            .expect("a grid size the matching code can use")
    }

    fn custom(min_level: i32, max_level: i32) -> CrafterRecipe {
        CrafterRecipe {
            id: None,
            crafter: "baker".to_owned(),
            inputs: Vec::new(),
            result: Some(ItemId::parse("result", "minecraft:bread").expect("a constant id")),
            count: 2,
            loot_table: None,
            tool: ToolKind::None,
            additional_output: Vec::new(),
            alternate_output: Vec::new(),
            intermediate: Identifier::parse("minecraft:air").expect("a constant id"),
            research_ids: Vec::new(),
            excluded_research_ids: Vec::new(),
            min_level,
            max_level,
            must_exist: false,
            show_tooltip: true,
        }
    }

    /// A generic recipe with chosen slots, drawn from the storage above.
    fn generic(inputs: Vec<Vec<ItemStorage>>) -> GenericRecipe {
        let mut recipe = GenericRecipe::from_storage(&storage());
        recipe.inputs = inputs;
        recipe
    }

    #[test]
    fn create_puts_every_cleaned_input_in_its_own_slot() {
        let restricted = create(&custom(0, 5), &storage(), &NoResearch);
        assert_eq!(restricted.recipe.inputs.len(), 2);
        assert_eq!(pairs(&restricted.recipe.inputs[0]), vec![(STONE, 3)]);
        assert_eq!(pairs(&restricted.recipe.inputs[1]), vec![(DIRT, 1)]);
    }

    #[test]
    fn create_keeps_the_primary_output_first_and_the_alternate_after() {
        let restricted = create(&custom(0, 5), &storage(), &NoResearch);
        let outputs: Vec<(&str, u32)> = restricted
            .recipe
            .main_outputs
            .iter()
            .map(|stack| (stack.item().name().as_str(), stack.amount()))
            .collect();
        assert_eq!(outputs, vec![("minecraft:bread", 2), ("minecraft:toast", 1)]);
        assert_eq!(
            restricted.recipe.primary_output().map(|stack| stack.amount()),
            Some(2)
        );
    }

    #[test]
    fn create_sorts_the_card_at_the_custom_recipes_minimum_level() {
        // `from_storage` leaves -1 (`GenericRecipe.java:53`); `create` overwrites it.
        assert_eq!(
            GenericRecipe::from_storage(&storage()).level_sort,
            -1,
            "the conversion on its own must still leave Java's -1"
        );
        let restricted = create(&custom(4, 5), &storage(), &NoResearch);
        assert_eq!(restricted.recipe.level_sort, 4);
    }

    #[test]
    fn create_attaches_the_restriction_lines_of_the_custom_recipe() {
        let restricted = create(&custom(4, 5), &storage(), &NoResearch);
        assert_eq!(
            restricted.restrictions,
            vec![Restriction::LevelRange { min: 4, max: 5 }]
        );
    }

    #[test]
    fn create_attaches_nothing_when_the_levels_say_nothing() {
        let restricted = create(&custom(0, 5), &storage(), &NoResearch);
        assert!(restricted.restrictions.is_empty());
    }

    #[test]
    fn create_carries_the_storages_grid_size_and_source() {
        let restricted = create(&custom(0, 5), &storage(), &NoResearch);
        assert_eq!(restricted.recipe.grid_size, 2);
        assert_eq!(
            restricted.recipe.recipe_id.as_ref().map(|id| id.to_string()),
            Some("minecolonies:baker/bread".to_owned())
        );
    }

    #[test]
    fn an_id_with_an_empty_path_is_dropped_by_create() {
        // `withRecipeId` (`GenericRecipe.java:81-87`), which `from_storage` omits.
        let storage = Builder::default()
            .with_source(Some(
                Identifier::parse("minecolonies:").expect("an empty path is accepted"),
            ))
            .with_inputs(vec![item(STONE, 1)])
            .build()
            .expect("a grid size the matching code can use");
        assert!(
            GenericRecipe::from_storage(&storage).recipe_id.is_some(),
            "the conversion keeps it, which is the gap `create` closes"
        );
        let restricted = create(&custom(0, 5), &storage, &NoResearch);
        assert_eq!(restricted.recipe.recipe_id, None);
        assert_eq!(normalise_recipe_id(None), None);
    }

    #[test]
    fn a_recipe_with_no_output_is_not_domum() {
        let mut recipe = generic(vec![]);
        recipe.main_outputs.clear();
        assert!(!is_domum_recipe(&recipe, &Textured(vec![BRICKS])));
    }

    #[test]
    fn an_empty_primary_output_is_no_output_at_all() {
        // `:120` — `output.isEmpty()` answers before the block registry is asked.
        let mut recipe = generic(vec![]);
        recipe.main_outputs = vec![item(BRICKS, 0)];
        assert!(!is_domum_recipe(&recipe, &Textured(vec![BRICKS])));
    }

    #[test]
    fn a_textured_output_is_domum_and_a_plain_one_is_not() {
        let table = Textured(vec![BRICKS]);
        let mut domum = generic(vec![]);
        domum.main_outputs = vec![item(BRICKS, 1)];
        let mut plain = generic(vec![]);
        plain.main_outputs = vec![item(STONE, 1)];
        assert!(is_domum_recipe(&domum, &table));
        assert!(!is_domum_recipe(&plain, &table));
    }

    #[test]
    fn filtering_nothing_reports_unchanged() {
        let recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        let filtered = filter_inputs(&recipe, |_| Some(true), &Textured(Vec::new()));
        assert!(!filtered.is_modified());
    }

    #[test]
    fn a_rejected_alternative_leaves_its_slot() {
        let recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        let filtered = filter_inputs(
            &recipe,
            |stack| Some(stack.item().name().as_str() == STONE),
            &Textured(Vec::new()),
        );
        match filtered {
            Filtered::Modified(rebuilt) => {
                assert_eq!(pairs(&rebuilt.inputs[0]), vec![(STONE, 1)]);
            }
            Filtered::Unchanged => panic!("one alternative was dropped"),
        }
    }

    #[test]
    fn a_silent_predicate_keeps_the_alternative_on_an_ordinary_recipe() {
        // `fallbackAccept = !isDomumRecipe`, and this recipe is not Domum, so the
        // `None` on DIRT keeps it and nothing is dropped.
        let recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        let filtered = filter_inputs(
            &recipe,
            |stack| match stack.item().name().as_str() {
                STONE => Some(true),
                _ => None,
            },
            &Textured(vec![BRICKS]),
        );
        assert!(!filtered.is_modified());
    }

    #[test]
    fn a_silent_predicate_drops_the_alternative_on_a_domum_recipe() {
        // Same predicate, Domum output: the `None` on DIRT now drops it.
        let mut recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        recipe.main_outputs = vec![item(BRICKS, 1)];
        let filtered = filter_inputs(
            &recipe,
            |stack| match stack.item().name().as_str() {
                STONE => Some(true),
                _ => None,
            },
            &Textured(vec![BRICKS]),
        );
        match filtered {
            Filtered::Modified(rebuilt) => {
                assert_eq!(pairs(&rebuilt.inputs[0]), vec![(STONE, 1)]);
            }
            Filtered::Unchanged => panic!("Domum keeps only what passes explicitly"),
        }
    }

    #[test]
    fn a_slot_that_would_be_emptied_keeps_its_inputs_and_does_not_count_as_modified() {
        // `:97-103`: the guard restores the slot, and `:104` never runs for it.
        let recipe = generic(vec![vec![item(STONE, 1)]]);
        let filtered = filter_inputs(&recipe, |_| Some(false), &Textured(Vec::new()));
        assert!(!filtered.is_modified());
    }

    #[test]
    fn a_domum_slot_that_would_be_emptied_still_keeps_its_inputs() {
        let mut recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        recipe.main_outputs = vec![item(BRICKS, 1)];
        let filtered = filter_inputs(&recipe, |_| None, &Textured(vec![BRICKS]));
        assert!(!filtered.is_modified());
    }

    #[test]
    fn a_rebuild_keeps_the_id_the_grid_the_level_and_the_outputs() {
        let mut recipe = generic(vec![vec![item(STONE, 1), item(DIRT, 1)]]);
        recipe.level_sort = 4;
        let filtered = filter_inputs(
            &recipe,
            |stack| Some(stack.item().name().as_str() == DIRT),
            &Textured(Vec::new()),
        );
        let rebuilt = match filtered {
            Filtered::Modified(rebuilt) => rebuilt,
            Filtered::Unchanged => panic!("one alternative was dropped"),
        };
        assert_eq!(rebuilt.level_sort, 4);
        assert_eq!(rebuilt.grid_size, recipe.grid_size);
        assert_eq!(
            rebuilt.recipe_id.as_ref().map(|id| id.to_string()),
            recipe.recipe_id.as_ref().map(|id| id.to_string())
        );
        assert_eq!(rebuilt.main_outputs.len(), recipe.main_outputs.len());
    }

    #[test]
    fn an_empty_slot_stays_empty_and_is_not_a_modification() {
        // `0 != 0` is false at `:104`.
        let recipe = generic(vec![Vec::new()]);
        let filtered = filter_inputs(&recipe, |_| Some(false), &Textured(Vec::new()));
        assert!(!filtered.is_modified());
    }

    #[test]
    fn filtering_a_restricted_recipe_keeps_its_lines() {
        let restricted = create(&custom(3, 3), &storage(), &NoResearch);
        let mut recipe = restricted.recipe.clone();
        recipe.inputs = vec![vec![item(STONE, 1), item(DIRT, 1)]];
        let pair = Restricted { recipe, restrictions: restricted.restrictions };
        let filtered = pair.filter_inputs(
            |stack| Some(stack.item().name().as_str() == STONE),
            &Textured(Vec::new()),
        );
        assert_eq!(filtered.restrictions, vec![Restriction::OneLevel(3)]);
        assert_eq!(pairs(&filtered.recipe.inputs[0]), vec![(STONE, 1)]);
    }

    #[test]
    fn filtering_a_restricted_recipe_that_does_not_change_keeps_the_same_recipe() {
        let restricted = create(&custom(3, 3), &storage(), &NoResearch);
        let filtered = restricted.filter_inputs(|_| Some(true), &Textured(Vec::new()));
        assert_eq!(filtered.recipe.inputs.len(), restricted.recipe.inputs.len());
        assert_eq!(filtered.restrictions, restricted.restrictions);
    }

    #[test]
    fn a_named_research_reaches_the_line_and_not_just_its_id() {
        struct OneResearch;
        impl ResearchTree for OneResearch {
            fn by_id(&self, id: &Identifier) -> Option<String> {
                Some(format!("named:{}", id.path()))
            }
            fn by_effect(&self, _id: &Identifier) -> Vec<String> {
                Vec::new()
            }
        }
        let mut recipe = custom(0, 5);
        recipe.research_ids = vec![Identifier::parse("minecolonies:research/farm").expect("an id")];
        let restricted = create(&recipe, &storage(), &OneResearch);
        assert_eq!(
            restricted.restrictions,
            vec![Restriction::Required(ResearchName::Named(
                "named:research/farm".to_owned()
            ))]
        );
    }
}
