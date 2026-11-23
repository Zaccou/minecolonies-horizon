//! "Does this grid make that recipe?" — and if not, which cell is wrong.
//!
//! Java reference: `api/crafting/GenericRecipe.java` (the grid size and the input
//! lists), `api/crafting/IRecipeStorage.java` (why positions are already gone),
//! `api/crafting/RecipeStorage.java:448-526` (how a need is counted) and
//! `api/crafting/ZeroWasteRecipe.java:38` (MineColonies' own shapeless subclass).
//!
//! # The shape rule, and where the shape went
//!
//! A colony's recipe is **position-free before it is ever matched**:
//! `IRecipeStorage.getCleanedInput` merges duplicates and drops the empties
//! (`RecipeStorage.java:348-413`), and `IGenericRecipe.getInputs` says so in as
//! many words — *"As such this does not preserve the original crafting grid
//! layout (if any)"* (`IGenericRecipe.java:80-82`). So the question this file
//! answers is a **shapeless** one: every input satisfied by a distinct non-empty
//! cell, and no cell left over.
//!
//! Vanilla's `ShapelessRecipe` is not in this workspace — `MANQUANT.md` §3 records
//! that, and `src/crafting/zero_waste.rs` hit the same limit — so the rule is
//! stated here in the terms its name gives it and the two in-tree sites that rely
//! on it are cited: `ZeroWasteRecipe extends ShapelessRecipe`
//! (`ZeroWasteRecipe.java:38`) and the port's own matcher for it
//! (`src/crafting/zero_waste.rs:97-119`).
//!
//! # The grid size is a separate refusal, not a shorthand
//!
//! A 3×3 recipe is not "a 2×2 recipe with more inputs": Java picks the size from
//! `recipe.canCraftInDimensions(2, 2) ? 2 : 3` (`GenericRecipe.java:357`) and the
//! interface documents 1..=3 with the meaning spelled out, *"a value of 3 means
//! that it can't be crafted in a 2x2 grid"* (`IGenericRecipe.java:27-36`). A
//! crafting hut holds one grid; asking a 2×2 grid to make a 3×3 recipe fails
//! before any item is compared, and this module says exactly that
//! ([`Refusal::GridTooSmall`]) rather than reporting a missing item.
//!
//! # The one place this port is deliberately stronger than the loop it ports
//!
//! A greedy first-fit search can fail where a different assignment would succeed:
//! two inputs of the same size, one cell holding a tag member that satisfies both.
//! Java's `ShapelessRecipe` is greedy, so it shares that failure. This file tries
//! the greedy pass first and, only when it fails, an exhaustive search; if the
//! exhaustive one finds an assignment the recipe **fits**, and the refusal
//! returned is the greedy failure only when nothing fits at all. The refusal
//! therefore never claims "impossible" about a grid that is possible. No API is
//! invented by this: the question is "does it fit", and the answer is yes or no.

use crate::crafting::{Facts, Ingredient, ItemId};

use super::storage::{Immutable, ItemStorage};
use super::{describe, Refusal};

/// The cells of a crafting grid, row-major, each either empty or holding an item.
///
/// `width` is 2 or 3 for a crafting table and 1 for the two recipes Java forces
/// to a single slot (`GenericRecipe.java:351-354` for smelting,
/// `IGenericRecipe.java:30-34` for a custom recipe, which always reports 1).
#[derive(Clone, Debug)]
pub struct Grid {
    width: u8,
    slots: Vec<Option<ItemStorage>>,
}

impl Grid {
    /// A grid of `width` × `width` cells holding `slots`.
    ///
    /// The two checks are not pedantry: a grid of nine cells declared two wide
    /// would be matched row-major and silently accept a 3×3 arrangement, and a
    /// recipe's `canCraftInDimensions` answer is a number, not a shape.
    pub fn new(width: u8, slots: Vec<Option<ItemStorage>>) -> Result<Self, Refusal> {
        if !(1..=3).contains(&width) {
            return Err(Refusal::GridSize { found: width });
        }
        let expected = usize::from(width) * usize::from(width);
        if slots.len() != expected {
            return Err(Refusal::GridShape {
                width,
                slots: slots.len(),
            });
        }
        Ok(Self { width, slots })
    }

    /// An empty grid of that width.
    pub fn square(width: u8) -> Result<Self, Refusal> {
        let expected = usize::from(width) * usize::from(width);
        Self::new(width, vec![None; expected])
    }

    /// A grid built from occupied cells, in row-major order, the rest empty.
    pub fn from_cells(width: u8, cells: Vec<ItemStorage>) -> Result<Self, Refusal> {
        let expected = usize::from(width) * usize::from(width);
        if cells.len() > expected {
            return Err(Refusal::GridShape {
                width,
                slots: cells.len(),
            });
        }
        let mut slots: Vec<Option<ItemStorage>> = cells.into_iter().map(Some).collect();
        slots.resize(expected, None);
        Self::new(width, slots)
    }

    pub fn width(&self) -> u8 {
        self.width
    }

    pub fn slots(&self) -> &[Option<ItemStorage>] {
        &self.slots
    }

    pub fn cell(&self, index: usize) -> Option<&ItemStorage> {
        self.slots.get(index).and_then(Option::as_ref)
    }

    /// How many cells hold something.
    pub fn occupied(&self) -> usize {
        self.slots.iter().filter(|cell| cell.is_some()).count()
    }

    /// Whether every cell is empty.
    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

/// One input of a recipe: the alternatives a cell may hold, and how many.
///
/// The alternatives are vanilla's `Ingredient` list — a slot built from a tag
/// accepts every member of it, a slot built from a choice accepts each one — plus
/// this mod's two kinds through [`CountedIngredient`](super::CountedIngredient).
#[derive(Clone, Debug, PartialEq)]
pub struct InputSlot {
    pub accepts: Vec<Ingredient>,
    pub count: u32,
}

impl InputSlot {
    /// A slot only one item satisfies, which is what a
    /// [`RecipeStorage`](super::RecipeStorage)'s cleaned input always is
    /// (`GenericRecipe.java:296-298`, one item per slot).
    pub fn one(item: ItemId, count: u32) -> Self {
        Self {
            accepts: vec![Ingredient::Item(item)],
            count,
        }
    }

    /// A slot with alternatives, one of each.
    pub fn alternatives(accepts: Vec<Ingredient>) -> Self {
        Self { accepts, count: 1 }
    }

    pub fn with_count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    /// The first alternative this item satisfies, in file order — the order
    /// `Ingredient.test` would answer in, which matters only for the message:
    /// which alternative matched is reported in [`Pick::matched`].
    pub fn admitted(&self, item: &ItemId, facts: &dyn Facts) -> Option<&Ingredient> {
        self.accepts
            .iter()
            .find(|ingredient| ingredient.admits(item, facts))
    }

    /// The alternatives written the way the file writes them.
    pub fn label(&self) -> String {
        self.accepts
            .iter()
            .map(describe)
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

/// What a recipe asks of a grid: its minimum width and one slot per input.
#[derive(Clone, Debug, PartialEq)]
pub struct Requirement {
    /// 1 to 3 (`IGenericRecipe.java:27-36`).
    pub grid_size: u8,
    /// One entry per occupied input, position-free (`IGenericRecipe.java:80-82`).
    pub slots: Vec<InputSlot>,
}

impl Requirement {
    pub fn new(grid_size: u8, slots: Vec<InputSlot>) -> Result<Self, Refusal> {
        if !(1..=3).contains(&grid_size) {
            return Err(Refusal::GridSize { found: grid_size });
        }
        Ok(Self { grid_size, slots })
    }

    /// The requirement of a stored recipe: one single-item slot per cleaned input
    /// (`GenericRecipe.java:296-298`).
    pub fn from_storage(inputs: &[Immutable], grid_size: u8) -> Result<Self, Refusal> {
        let slots = inputs
            .iter()
            .filter(|input| !input.is_empty())
            .map(|input| InputSlot::one(input.item().clone(), input.amount()))
            .collect();
        Self::new(grid_size, slots)
    }

    /// The requirement of a slot list of alternatives, as a
    /// [`GenericRecipe`](super::GenericRecipe) holds them (`:158-162`).
    pub fn from_items(inputs: &[Vec<ItemStorage>], grid_size: u8) -> Result<Self, Refusal> {
        let slots = inputs
            .iter()
            .filter(|slot| !slot.is_empty())
            .map(|slot| InputSlot {
                accepts: slot
                    .iter()
                    .map(|item| Ingredient::Item(item.item().clone()))
                    .collect(),
                count: slot.first().map_or(1, ItemStorage::amount),
            })
            .collect();
        Self::new(grid_size, slots)
    }
}

/// One cell that satisfies one input.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    /// Index into [`Requirement::slots`].
    pub input: usize,
    /// Index into [`Grid::slots`].
    pub slot: usize,
    /// The item the cell held.
    pub item: ItemId,
    /// How many of it the recipe takes.
    pub taken: u32,
    /// Which alternative of the input accepted it — the resolved choice.
    pub matched: Ingredient,
}

/// A grid that fits, with the resolution of every input.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    picks: Vec<Pick>,
}

impl Choice {
    pub fn picks(&self) -> &[Pick] {
        &self.picks
    }

    /// The cell chosen for input `input`.
    pub fn pick(&self, input: usize) -> Option<&Pick> {
        self.picks.iter().find(|pick| pick.input == input)
    }

    /// How many items the whole recipe consumes.
    pub fn total_taken(&self) -> u32 {
        self.picks.iter().map(|pick| pick.taken).sum()
    }
}

/// Whether `grid` makes `requirement`, and which cell serves which input.
///
/// The checks, in order, because each one names a different mistake:
///
/// 1. the grid is wide enough → [`Refusal::GridTooSmall`]
///    (`GenericRecipe.java:357`);
/// 2. there are at least as many cells as inputs → [`Refusal::TooManyInputs`];
/// 3. an empty grid cannot make a recipe with inputs → [`Refusal::GridEmpty`];
/// 4. every input finds a cell → [`Refusal::NoCandidate`] or
///    [`Refusal::ShortCount`];
/// 5. no cell is left holding something → [`Refusal::Leftover`].
pub fn fit(requirement: &Requirement, grid: &Grid, facts: &dyn Facts) -> Result<Choice, Refusal> {
    if grid.width < requirement.grid_size {
        return Err(Refusal::GridTooSmall {
            needs: requirement.grid_size,
            given: grid.width,
        });
    }
    if requirement.slots.len() > grid.slots.len() {
        return Err(Refusal::TooManyInputs {
            inputs: requirement.slots.len(),
            slots: grid.slots.len(),
        });
    }
    if grid.is_empty() && !requirement.slots.is_empty() {
        return Err(Refusal::GridEmpty);
    }

    let picks = match greedy(requirement, grid, facts) {
        Ok(picks) => picks,
        Err(reason) => {
            // A different assignment may still fit; only if none does is the
            // greedy failure the real answer (module doc).
            let mut used = vec![false; grid.slots.len()];
            let mut picks = Vec::with_capacity(requirement.slots.len());
            if search(requirement, grid, facts, 0, &mut used, &mut picks) {
                picks
            } else {
                return Err(reason);
            }
        }
    };

    let mut used = vec![false; grid.slots.len()];
    for pick in &picks {
        used[pick.slot] = true;
    }
    for (slot, cell) in grid.slots.iter().enumerate() {
        if used[slot] {
            continue;
        }
        if let Some(cell) = cell {
            return Err(Refusal::Leftover {
                slot,
                item: cell.item().to_string(),
            });
        }
    }

    Ok(Choice { picks })
}

/// First fit, in input order: the pass that produces a reason when nothing fits.
fn greedy(requirement: &Requirement, grid: &Grid, facts: &dyn Facts) -> Result<Vec<Pick>, Refusal> {
    let mut used = vec![false; grid.slots.len()];
    let mut picks = Vec::with_capacity(requirement.slots.len());
    for (input, wanted) in requirement.slots.iter().enumerate() {
        let mut chosen: Option<Pick> = None;
        let mut short: Option<Refusal> = None;
        for (slot, cell) in grid.slots.iter().enumerate() {
            if used[slot] {
                continue;
            }
            let Some(cell) = cell else {
                continue;
            };
            let Some(matched) = wanted.admitted(cell.item(), facts) else {
                continue;
            };
            if cell.amount() >= wanted.count {
                chosen = Some(Pick {
                    input,
                    slot,
                    item: cell.item().clone(),
                    taken: wanted.count,
                    matched: matched.clone(),
                });
                break;
            }
            let candidate = Refusal::ShortCount {
                input,
                item: cell.item().to_string(),
                needs: wanted.count,
                has: cell.amount(),
            };
            // Keep the fullest short cell in the message: it is the one the
            // player can act on ("one more in that stack").
            let fuller = match short.as_ref() {
                Some(Refusal::ShortCount { has, .. }) => cell.amount() > *has,
                _ => true,
            };
            if fuller {
                short = Some(candidate);
            }
        }
        match chosen {
            Some(pick) => {
                used[pick.slot] = true;
                picks.push(pick);
            }
            None => {
                return Err(match short {
                    Some(reason) => reason,
                    None => Refusal::NoCandidate {
                        input,
                        wanted: wanted.label(),
                        needs: wanted.count,
                    },
                })
            }
        }
    }
    Ok(picks)
}

/// Exhaustive first-fit-with-backtracking: does *any* assignment satisfy every
/// input? Bounded by the grid, which is at most nine cells, so this is cheap.
fn search(
    requirement: &Requirement,
    grid: &Grid,
    facts: &dyn Facts,
    input: usize,
    used: &mut [bool],
    picks: &mut Vec<Pick>,
) -> bool {
    if input == requirement.slots.len() {
        return true;
    }
    let wanted = &requirement.slots[input];
    for slot in 0..grid.slots.len() {
        if used[slot] {
            continue;
        }
        let Some(cell) = grid.slots[slot].as_ref() else {
            continue;
        };
        let Some(matched) = wanted.admitted(cell.item(), facts) else {
            continue;
        };
        if cell.amount() < wanted.count {
            continue;
        }
        used[slot] = true;
        picks.push(Pick {
            input,
            slot,
            item: cell.item().clone(),
            taken: wanted.count,
            matched: matched.clone(),
        });
        if search(requirement, grid, facts, input + 1, used, picks) {
            return true;
        }
        picks.pop();
        used[slot] = false;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::NoFacts;
    use crate::inventory::ItemName;

    fn item(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a valid name"))
    }

    fn stack(name: &str, count: u32) -> ItemStorage {
        ItemStorage::new(item(name), count)
    }

    fn one(name: &str) -> ItemStorage {
        stack(name, 1)
    }

    fn storage_inputs(items: &[ItemStorage]) -> Vec<Immutable> {
        items.iter().map(ItemStorage::to_immutable).collect()
    }

    fn fits(inputs: &[ItemStorage], width: u8, cells: Vec<ItemStorage>) -> Result<Choice, Refusal> {
        let requirement = Requirement::from_storage(&storage_inputs(inputs), width)
            .expect("a valid requirement");
        let grid = Grid::from_cells(width, cells).expect("a valid grid");
        fit(&requirement, &grid, &NoFacts)
    }

    /// A tag table: (tag, member) pairs, because a tag is a **set of items**.
    ///
    /// `ItemStackUtils.java:151` is the in-tree membership test
    /// (`!stack.is(ModTags.excludedFood)`), and
    /// `DefaultItemTagsProvider.java:151-160` lists what makes one true. A table
    /// keyed on the tag name alone would admit every item the tag does not list —
    /// which is the mistake this type exists to rule out.
    struct Tags(Vec<(&'static str, &'static str)>);

    impl Tags {
        fn of(pairs: &[(&'static str, &'static str)]) -> Self {
            Self(pairs.to_vec())
        }
    }

    impl Facts for Tags {
        fn in_tag(&self, tag: &str, item: &ItemId) -> bool {
            self.0
                .iter()
                .any(|(known, member)| *known == tag && *member == item.name().as_str())
        }
        fn food(&self, _item: &ItemId) -> Option<crate::crafting::Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    #[test]
    fn an_exact_grid_fits_and_names_which_cell_serves_which_input() {
        let inputs = [one("minecraft:oak_planks"), one("minecraft:stick")];
        let choice = fits(
            &inputs,
            2,
            vec![one("minecraft:stick"), one("minecraft:oak_planks")],
        )
        .expect("the two items are there");
        assert_eq!(choice.picks().len(), 2);
        // Input order is the recipe's; the cells are found wherever they are.
        assert_eq!(choice.pick(0).map(|pick| pick.slot), Some(1));
        assert_eq!(choice.pick(1).map(|pick| pick.slot), Some(0));
        assert_eq!(choice.total_taken(), 2);
    }

    #[test]
    fn a_grid_too_narrow_is_refused_with_the_two_widths() {
        // 3 means "cannot be made in a 2x2" (`IGenericRecipe.java:27-36`).
        let inputs = [one("minecraft:oak_planks")];
        let requirement = Requirement::from_storage(&storage_inputs(&inputs), 3).expect("valid");
        let grid = Grid::from_cells(2, vec![one("minecraft:oak_planks")]).expect("valid");
        assert_eq!(
            fit(&requirement, &grid, &NoFacts),
            Err(Refusal::GridTooSmall { needs: 3, given: 2 })
        );
    }

    #[test]
    fn an_item_the_recipe_does_not_take_is_a_leftover_and_the_refusal_names_the_cell() {
        let inputs = [one("minecraft:oak_planks")];
        let choice = fits(
            &inputs,
            2,
            vec![one("minecraft:oak_planks"), one("minecraft:cobblestone")],
        );
        assert_eq!(
            choice,
            Err(Refusal::Leftover {
                slot: 1,
                item: "minecraft:cobblestone".into()
            }),
            "the recipe is satisfied but the grid is not empty"
        );
    }

    #[test]
    fn an_item_that_matches_nothing_is_a_no_candidate_and_the_message_names_the_input() {
        let inputs = [one("minecraft:oak_planks")];
        let choice = fits(&inputs, 2, vec![one("minecraft:cobblestone")]);
        assert_eq!(
            choice,
            Err(Refusal::NoCandidate {
                input: 0,
                wanted: "minecraft:oak_planks".into(),
                needs: 1
            })
        );
    }

    #[test]
    fn a_cell_that_holds_too_few_is_a_short_count_with_both_numbers() {
        // `RecipeStorage.java:505` — the need is `amount * qty`, so a cell has to
        // hold the whole amount: a recipe asking 4 cannot take 2 + 2 from
        // different cells.
        let inputs = [stack("minecraft:oak_planks", 4)];
        let choice = fits(
            &inputs,
            2,
            vec![stack("minecraft:oak_planks", 2), stack("minecraft:oak_planks", 2)],
        );
        assert_eq!(
            choice,
            Err(Refusal::ShortCount {
                input: 0,
                item: "minecraft:oak_planks".into(),
                needs: 4,
                has: 2
            })
        );
    }

    #[test]
    fn one_cell_cannot_serve_two_inputs_even_with_enough_of_the_item() {
        // Vanilla's shapeless match removes one stack per ingredient, so a stack
        // of two is one cell and satisfies one input.
        let inputs = [one("minecraft:stick"), one("minecraft:stick")];
        let requirement = Requirement::new(
            2,
            vec![
                InputSlot::one(item("minecraft:stick"), 1),
                InputSlot::one(item("minecraft:stick"), 1),
            ],
        )
        .expect("valid");
        assert_eq!(inputs.len(), 2);
        let grid = Grid::from_cells(2, vec![stack("minecraft:stick", 8)]).expect("valid");
        assert_eq!(
            fit(&requirement, &grid, &NoFacts),
            Err(Refusal::NoCandidate {
                input: 1,
                wanted: "minecraft:stick".into(),
                needs: 1
            })
        );
    }

    #[test]
    fn an_empty_grid_is_refused_before_any_item_is_looked_for() {
        let inputs = [one("minecraft:oak_planks")];
        assert_eq!(
            fits(&inputs, 2, vec![]),
            Err(Refusal::GridEmpty),
            "no cell, nothing to blame an item for"
        );
    }

    #[test]
    fn a_recipe_with_no_input_fits_only_an_empty_grid() {
        let requirement = Requirement::new(2, vec![]).expect("valid");
        let empty = Grid::square(2).expect("valid");
        let choice = fit(&requirement, &empty, &NoFacts).expect("an empty grid fits");
        assert!(choice.picks().is_empty());

        let occupied = Grid::from_cells(2, vec![one("minecraft:stone")]).expect("valid");
        assert_eq!(
            fit(&requirement, &occupied, &NoFacts),
            Err(Refusal::Leftover {
                slot: 0,
                item: "minecraft:stone".into()
            })
        );
    }

    #[test]
    fn more_inputs_than_cells_is_its_own_refusal() {
        let requirement = Requirement::new(
            2,
            vec![InputSlot::one(item("minecraft:stone"), 1); 5],
        )
        .expect("valid");
        let grid = Grid::square(2).expect("valid");
        assert_eq!(
            fit(&requirement, &grid, &NoFacts),
            Err(Refusal::TooManyInputs {
                inputs: 5,
                slots: 4
            })
        );
    }

    #[test]
    fn a_grid_slot_count_that_is_not_a_square_is_refused() {
        assert_eq!(
            Grid::new(2, vec![None; 3]).err(),
            Some(Refusal::GridShape { width: 2, slots: 3 })
        );
        assert_eq!(
            Grid::new(4, vec![None; 16]).err(),
            Some(Refusal::GridSize { found: 4 })
        );
        assert_eq!(
            Grid::from_cells(2, vec![one("minecraft:stone"); 5]).err(),
            Some(Refusal::GridShape { width: 2, slots: 5 })
        );
    }

    #[test]
    fn a_tag_slot_accepts_a_member_and_the_choice_says_which_alternative_matched() {
        let tags = Tags::of(&[
            ("forge:chests", "minecraft:chest"),
            ("forge:chests", "minecraft:trapped_chest"),
        ]);
        let requirement = Requirement::new(
            2,
            vec![InputSlot::alternatives(vec![
                Ingredient::Tag("forge:chests".into()),
                Ingredient::Item(item("minecraft:barrel")),
            ])],
        )
        .expect("valid");
        let grid = Grid::from_cells(2, vec![one("minecraft:chest")]).expect("valid");
        let choice = fit(&requirement, &grid, &tags).expect("the tag admits a chest");
        let pick = choice.pick(0).expect("one pick");
        assert_eq!(pick.slot, 0);
        assert_eq!(pick.matched, Ingredient::Tag("forge:chests".into()));
        assert_eq!(pick.taken, 1);

        // A furnace is neither a tag member nor a barrel, and the tag does not
        // say "yes" just because it exists (`ItemStackUtils.java:151`).
        let furnace = Grid::from_cells(2, vec![one("minecraft:furnace")]).expect("valid");
        assert_eq!(
            fit(&requirement, &furnace, &tags),
            Err(Refusal::NoCandidate {
                input: 0,
                wanted: "#forge:chests | minecraft:barrel".into(),
                needs: 1
            })
        );
        // A barrel is admitted — by the second alternative, not by the tag.
        let barrel = Grid::from_cells(2, vec![one("minecraft:barrel")]).expect("valid");
        let choice = fit(&requirement, &barrel, &tags).expect("the barrel alternative admits it");
        assert_eq!(
            choice.pick(0).map(|pick| pick.matched.clone()),
            Some(Ingredient::Item(item("minecraft:barrel")))
        );
    }

    #[test]
    fn the_counted_ingredient_is_what_makes_a_cell_need_sixteen() {
        let counted = crate::crafting_api::CountedIngredient::parse(&mod_api::serde_json::from_str(
            r#"{"item": {"item": "minecraft:cobblestone"}, "count": 16}"#,
        )
        .expect("a literal in a test is valid JSON"))
        .expect("a counted ingredient");
        let requirement: Requirement = Requirement::new(
            3,
            vec![InputSlot::alternatives(vec![counted.child.clone()]).with_count(counted.count)],
        )
        .expect("valid");

        let thin = Grid::from_cells(3, vec![stack("minecraft:cobblestone", 15)]).expect("valid");
        assert_eq!(
            fit(&requirement, &thin, &NoFacts),
            Err(Refusal::ShortCount {
                input: 0,
                item: "minecraft:cobblestone".into(),
                needs: 16,
                has: 15
            })
        );
        let enough = Grid::from_cells(3, vec![stack("minecraft:cobblestone", 16)]).expect("valid");
        assert!(fit(&requirement, &enough, &NoFacts).is_ok());
    }

    #[test]
    fn a_greedy_dead_end_does_not_refuse_a_grid_that_fits() {
        // Input 0 accepts anything the tag accepts; input 1 wants the barrel.
        // A greedy pass that gives the barrel to input 0 would then fail on
        // input 1, and the exhaustive pass finds the other assignment.
        let tags = Tags::of(&[
            ("forge:containers", "minecraft:barrel"),
            ("forge:containers", "minecraft:chest"),
        ]);
        let requirement = Requirement::new(
            2,
            vec![
                InputSlot::alternatives(vec![Ingredient::Tag("forge:containers".into())]),
                InputSlot::one(item("minecraft:barrel"), 1),
            ],
        )
        .expect("valid");
        let grid = Grid::from_cells(2, vec![one("minecraft:barrel")]).expect("valid");
        // One cell, two inputs: genuinely impossible.
        assert!(fit(&requirement, &grid, &tags).is_err());

        let two = Grid::from_cells(2, vec![one("minecraft:barrel"), one("minecraft:chest")])
            .expect("valid");
        let choice = fit(&requirement, &two, &tags).expect("a chest can serve the tag");
        // Either the greedy pass or the exhaustive one; both are a fit.
        assert_eq!(choice.picks().len(), 2);
        assert_eq!(choice.total_taken(), 2);
        // The barrel can only serve input 1, so the chest must be the tag's cell.
        assert_eq!(
            choice.pick(0).map(|pick| pick.item.name().as_str()),
            Some("minecraft:chest")
        );
        assert_eq!(
            choice.pick(1).map(|pick| pick.item.name().as_str()),
            Some("minecraft:barrel")
        );
    }
}
