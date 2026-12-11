//! The crafting API: the recipe **values** a colony's worker compares against a
//! grid, and the answers it gets back.
//!
//! Java reference: `api/crafting/` — 20 files, 3 352 lines. Ten of them are read
//! by `src/crafting/`, which answers *"is this **file** a recipe?"* and owns the
//! two serializers this mod registers (`composting`, `zero_waste`), the crafter
//! recipe formats and the ingredient kinds. What is left is this module, and its
//! question is different in kind: *"does this **value** satisfy that recipe, and
//! if not, why not?"*
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`storage`] | one item, how many, and which comparisons it skips | `ItemStorage` 338, `ImmutableItemStorage` 26, `ExactMatchItemStorage` 35 |
//! | [`counted`] | `minecolonies:counted`, an ingredient with a number | `CountedIngredient` 128 |
//! | [`factory`] | how a storage is built and read back from its compound, count forced to 1 | `ItemStorageFactory` 111, `IItemStorageFactory` 63, `ImmutableItemStorageFactory` 79 |
//! | [`grid`] | does this grid make that recipe, and which cell is wrong | `GenericRecipe` :341-360, `IRecipeStorage` :33-40, `ZeroWasteRecipe` :38 |
//! | [`recipes`] | what a colony stores, what a candidate looks like, and the arithmetic between them | `RecipeStorage` 909, `GenericRecipe` 642, `IGenericRecipe` 153 |
//! | [`refusal`] | every way this layer says no, named | — (the port's own) |
//! | `MANQUANT.md` | what is asked for and cannot be built yet | — |
//!
//! # Where this module sits
//!
//! ```text
//! data file ──crate::crafting::resolve──► Recipe (typed value)
//!                                            │
//!                              crate::recipes_content  (ids, renames, plans)
//!                                            │
//!                                     RecipeStorage          ◄── this module
//!                                            │
//!                              crate::inventory::{Inventory, CraftingRequest}
//! ```
//!
//! `src/crafting` reads files, `src/recipes_content` decides what an id means in
//! 26.3, and this module holds what the rest of the mod passes around once a
//! recipe is a *value*: the storage a colony saved, the generic view a menu shows,
//! and the one verdict a crafter needs before it moves an item.
//!
//! **Nothing here crafts.** No item handler is read, no slot is written, no loot
//! table is rolled and no token is minted — those are `crate::inventory`'s job and
//! the request system's, and `MANQUANT.md` names each missing piece with the file
//! that owns it. What is here is everything a caller can decide *without* a world.
//!
//! # The rule this module is built around
//!
//! A grid that does not make the recipe is refused **with its reason**, never
//! silently: [`Refusal::GridTooSmall`] when the hut's grid is the wrong size,
//! [`Refusal::NoCandidate`] when no cell holds anything the input accepts,
//! [`Refusal::ShortCount`] when a cell holds too few, [`Refusal::Leftover`] when
//! the recipe is satisfied but the grid is not empty. See [`grid::fit`].

pub mod counted;
pub mod factory;
pub mod grid;
pub mod recipes;
pub mod refusal;
pub mod storage;

pub use counted::{CountedIngredient, TYPE as COUNTED_TYPE};
pub use grid::{fit, Choice, Grid, InputSlot, Pick, Requirement};
pub use recipes::{Builder, GenericRecipe, RecipeStorage, BUILD_TOOL};
pub use refusal::{describe, Refusal};
pub use storage::{ExactMatch, Immutable, ItemStorage, AIR};
