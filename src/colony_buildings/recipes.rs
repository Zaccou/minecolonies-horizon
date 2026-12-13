//! A crafting hut's recipe book: the recipes it has learned, and the ones the
//! player has switched off.
//!
//! Java reference: `core/colony/buildings/modules/AbstractCraftingBuildingModule.java`
//! (1 155 lines). The two lists are fields of that class — `recipes` (`:92`) and
//! `disabledRecipes` (`:97`) — and they are all this file carries: a **value**
//! the caller holds, not a module. [`crate::building::Module`] keeps its
//! `key` + `level` shape untouched, and nothing here calls the world or writes
//! a block.
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the learned recipes | `recipes` (`:92`) | [`RecipeBook::recipes`] |
//! | the disabled recipes | `disabledRecipes` (`:97`) | [`RecipeBook::disabled_recipes`] |
//! | room for more | `hasSpaceForMoreRecipes` (`:147-150`) | [`RecipeBook::has_space`] |
//! | the active count | `getActiveRecipes` (`:155-165`) | [`RecipeBook::active_count`] |
//! | the ceiling at a level | `getMaxRecipes` (`:171-178`, `EXTRA_RECIPE_MULTIPLIER = 5` at `:87`) | [`RecipeBook::max_recipes`], via [`super::capacity::Capacity`] |
//! | may this recipe be added | `canRecipeBeAdded` (`:137-140`) | [`RecipeBook::can_learn`] |
//! | compatible with this module | `isRecipeCompatibleWithCraftingModule` (`:185-190`) | the `compatible` predicate [`RecipeBook::learn`] takes |
//! | switch a recipe off/on | `toggle` (`:939-957`), `isDisabled` (`:1007-1010`) | [`RecipeBook::disable`], [`RecipeBook::enable`], [`RecipeBook::is_disabled`] |
//! | the first recipe that can be filled | `getFirstFulfillableRecipe` (`:770-795`) | [`RecipeBook::first_fulfillable`] |
//! | the two lists on disk | `serializeNBT`/`deserializeNBT` (`:217-265`) | [`RecipeBook::to_compound`], [`RecipeBook::from_compound`] |
//!
//! **The ceiling is read, not recounted.** [`RecipeBook::max_recipes`] picks
//! [`super::capacity::Capacity::Recipes`] or
//! [`super::capacity::Capacity::ManyRecipes`] and calls its `at(level)` — the
//! `2^level` (×5 for the many-recipes modules) formula already lives in
//! `capacity.rs:153-156`. No research strength is taken, so the ceiling is the
//! unresearched one; Java's `getMaxRecipes` (`:171-178`) also folds in the
//! `recipesmultiplier` effect, which a caller with research must add by
//! asking [`super::capacity::Capacity::with_research`] itself.
//!
//! **No token is resolved here.** Java's compatibility test resolves the token
//! through `GenericRecipe.of(token)` and then asks the module
//! (`:185-190`); the port has no `GenericRecipe::of`, so [`RecipeBook::learn`]
//! takes that whole test as a predicate argument. The book never invents a
//! resolution of its own.
//!
//! **What the active count cannot see.** Java's `getActiveRecipes`
//! (`:155-165`) also drops the *automatic* recipes — those whose storage is
//! missing or whose `getRecipeSource()` is not `null`. A token alone does not
//! say whether it is automatic, and this book holds tokens only, so its count
//! is learned-minus-disabled: the half of the Java rule a token list can
//! state.
//!
//! **Pure data.** No world, no clock, no file: the same choice
//! `crate::building` and the rest of `colony_buildings` made.

use mod_api::{Compound, Tag};

use crate::colony_requests::Token;
use crate::crafting::StorageType;
use crate::crafting_api::{ItemStorage, RecipeStorage};
use crate::network::common;

use super::capacity::Capacity;

/// `TAG_RECIPES` (`api/util/constant/NbtTagConstants.java:368`).
pub const TAG_RECIPES: &str = "recipes";
/// `TAG_DISABLED_RECIPES` (`NbtTagConstants.java:373`).
pub const TAG_DISABLED_RECIPES: &str = "disabledrecipes";

/// `SerializationIdentifierConstants.STANDARD_TOKEN_ID`, the factory id a
/// `StandardFactoryController.serialize` record carries for a plain token
/// (`building_settings_api/value.rs:33-36` states the same constant).
const TOKEN_FACTORY_ID: i16 = 0;

/// The recipes one crafting hut knows, and which of them are switched off.
///
/// `recipes` is Java's `recipes` list (`AbstractCraftingBuildingModule.java:92`)
/// and `disabled_recipes` its `disabledRecipes` (`:97`), in learn order. A
/// disabled recipe is still learned — it stops counting against the ceiling
/// (`:155-165`) until it is enabled again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecipeBook {
    recipes: Vec<Token>,
    disabled_recipes: Vec<Token>,
}

impl RecipeBook {
    /// An empty book: nothing learned, nothing disabled.
    pub fn new() -> RecipeBook {
        RecipeBook::default()
    }

    /// The learned recipes, in the order they were learned
    /// (`getRecipes`, `:124-127`).
    pub fn recipes(&self) -> &[Token] {
        &self.recipes
    }

    /// The disabled recipes (`isDisabled` asks about membership, `:1007-1010`).
    pub fn disabled_recipes(&self) -> &[Token] {
        &self.disabled_recipes
    }

    /// Whether `token` is switched off (`isDisabled`, `:1007-1010`).
    pub fn is_disabled(&self, token: Token) -> bool {
        self.disabled_recipes.contains(&token)
    }

    /// How many learned recipes are active: the learned ones, minus the
    /// disabled (`getActiveRecipes`, `:155-165` — minus, here, only the
    /// disabled, for the reason the module doc states).
    pub fn active_count(&self) -> i32 {
        self.recipes
            .iter()
            .filter(|token| !self.disabled_recipes.contains(token))
            .count() as i32
    }

    /// The ceiling at `level`: [`Capacity::Recipes`] (`2^level`), or
    /// [`Capacity::ManyRecipes`] (×5) when `many` — `getMaxRecipes`
    /// (`:171-178`) read through `capacity.rs`, never recounted here.
    pub fn max_recipes(level: i32, many: bool) -> i32 {
        if many {
            Capacity::ManyRecipes.at(level)
        } else {
            Capacity::Recipes.at(level)
        }
    }

    /// Whether one more recipe fits: `getMaxRecipes() > getActiveRecipes()`
    /// (`hasSpaceForMoreRecipes`, `:147-150`).
    pub fn has_space(&self, level: i32, many: bool) -> bool {
        Self::max_recipes(level, many) > self.active_count()
    }

    /// Whether `token` may be learned now: there is space **and** the caller
    /// judges it compatible — Java's `canRecipeBeAdded`
    /// (`hasSpaceForMoreRecipes() && isRecipeCompatibleWithCraftingModule(token)`,
    /// `:137-140`), space first.
    pub fn can_learn(
        &self,
        token: Token,
        level: i32,
        many: bool,
        compatible: impl Fn(Token) -> bool,
    ) -> bool {
        self.has_space(level, many) && compatible(token)
    }

    /// Learn `token`, if there is room and the caller judges it compatible.
    ///
    /// A token already learned changes nothing and answers `Ok` — Java's
    /// `addRecipeToList` returns silently when the list already holds it
    /// (`:898-911`). Otherwise a full book answers [`Refusal::Full`] (the
    /// shape of `super::Refusal::Full`, minus the module key this value does
    /// not know; Java's own refusal is the silent return of
    /// `canLearnRecipe`, `refusal.rs` names it at `:147-151`) and an
    /// incompatible one [`Refusal::Incompatible`], in Java's order: space is
    /// tested before compatibility (`:137-140`).
    pub fn learn(
        &mut self,
        token: Token,
        level: i32,
        many: bool,
        compatible: impl Fn(Token) -> bool,
    ) -> Result<(), Refusal> {
        if self.recipes.contains(&token) {
            return Ok(());
        }
        let capacity = Self::max_recipes(level, many);
        let held = self.active_count();
        if capacity <= held {
            return Err(Refusal::Full { capacity, held });
        }
        if !compatible(token) {
            return Err(Refusal::Incompatible { token });
        }
        self.recipes.push(token);
        Ok(())
    }

    /// Switch `token` off, returning its place to the ceiling: a disabled
    /// recipe no longer counts in [`Self::active_count`] (`:155-165`), so a
    /// full hut has space again.
    ///
    /// Only a learned recipe can be disabled — `toggle` (`:939-957`) takes
    /// its token out of `recipes` first — so an unknown or already-disabled
    /// token changes nothing and answers `false`.
    pub fn disable(&mut self, token: Token) -> bool {
        if !self.recipes.contains(&token) || self.is_disabled(token) {
            return false;
        }
        self.disabled_recipes.push(token);
        true
    }

    /// Switch `token` back on (`toggle`'s removal branch, `:942-951`): it
    /// counts against the ceiling again.
    ///
    /// A token that is not disabled changes nothing and answers `false`.
    pub fn enable(&mut self, token: Token) -> bool {
        let Some(at) = self.disabled_recipes.iter().position(|held| *held == token) else {
            return false;
        };
        self.disabled_recipes.remove(at);
        true
    }

    /// The first learned recipe this hut can fill right now, in learn order:
    /// Java's `getFirstFulfillableRecipe`
    /// (`AbstractCraftingBuildingModule.java:770-795`).
    ///
    /// The walk is Java's, step for step: a disabled token is skipped
    /// (`:774-777`), a token `resolve` does not know is skipped (`:779`), and a
    /// recipe whose primary output and alternate outputs all fail `stack` is
    /// skipped (`:780`). For a multi-output recipe the storage handed on is
    /// the classic retargeting of `getClassicForMultiOutput(stackPredicate)`
    /// (`:787`, ported by [`RecipeStorage::classic_for`]); `can_fulfill` then
    /// stands for `canFullFillRecipe(count, reserved, handlers, building)`
    /// (`:788`), which needs the world and so stays the caller's — this book
    /// resolves no token and checks no inventory itself. The first storage
    /// `can_fulfill` accepts is returned (`:790-791`), or `None` when none
    /// does (`:794`): the book itself never changes here.
    ///
    /// Two shapes differ from the Java text, both forced by the port's types.
    /// The predicate is over [`ItemStorage`], the type
    /// [`RecipeStorage::primary_output`] and [`RecipeStorage::alternate_outputs`]
    /// already answer in — the same translation `classic_for` makes for Java's
    /// `Predicate<ItemStack>` (`RecipeStorage.java:836`) — not over a live
    /// stack a stored output cannot be turned into without losing its item id.
    /// And the answer is owned, because the multi-output retargeting builds
    /// the storage it hands back (`:787-790`). A recipe with no primary output
    /// (`None`, Java's empty stack) is judged on its alternates alone, again
    /// as `classic_for` judges it.
    pub fn first_fulfillable<'a>(
        &self,
        resolve: impl Fn(Token) -> Option<&'a RecipeStorage>,
        stack: impl Fn(&ItemStorage) -> bool,
        mut can_fulfill: impl FnMut(&RecipeStorage) -> bool,
    ) -> Option<RecipeStorage> {
        for token in &self.recipes {
            // `:774-777` — a disabled recipe is passed over.
            if self.is_disabled(*token) {
                continue;
            }
            // `:779` — an unresolvable token is passed over, never fatal.
            let Some(storage) = resolve(*token) else {
                continue;
            };
            // `:780` — the primary output, or else any alternate, must pass.
            let output_matches = storage
                .primary_output()
                .is_some_and(|primary| stack(primary))
                || storage
                    .alternate_outputs()
                    .iter()
                    .any(|alternate| stack(alternate));
            if !output_matches {
                continue;
            }
            // `:787` — a multi-output recipe is tested (and returned) as the
            // classic retargeted at the output that matched.
            let to_test = if storage.storage_type() == StorageType::MultiOutput {
                match storage.classic_for(&stack) {
                    Some(classic) => classic,
                    // Unreachable for a predicate that answers the same twice:
                    // `output_matches` just found such an output.
                    None => continue,
                }
            } else {
                storage.clone()
            };
            // `:788-791` — the first storage the world can fill wins.
            if can_fulfill(&to_test) {
                return Some(to_test);
            }
        }
        None
    }

    /// The book as Java writes it (`serializeNBT`, `:217-230`): both lists
    /// under [`TAG_RECIPES`] and [`TAG_DISABLED_RECIPES`], each token as the
    /// factory record Java writes (`{NType, Data: {Id_MSB, Id_LSB}}`,
    /// `AbstractTokenFactory.java:42-43`).
    pub fn to_compound(&self) -> Compound {
        Compound::from([
            (TAG_RECIPES.into(), token_list(&self.recipes)),
            (
                TAG_DISABLED_RECIPES.into(),
                token_list(&self.disabled_recipes),
            ),
        ])
    }

    /// Read a book back (`deserializeNBT`, `:241-265`).
    ///
    /// An absent key is an empty list — Java guards both reads with
    /// `contains` (`:242`, `:260`) — and a token the list already holds is
    /// not added twice (`:252-254`, `:263-265`). A present key of the wrong
    /// kind, or a record that is not a token this port can read, is
    /// [`Refusal::WrongKind`]: **the port's own**, where Java's getters would
    /// answer their zero and the value would be lost without a trace.
    pub fn from_compound(data: &Compound) -> Result<RecipeBook, Refusal> {
        Ok(RecipeBook {
            recipes: tokens_of(data, TAG_RECIPES)?,
            disabled_recipes: tokens_of(data, TAG_DISABLED_RECIPES)?,
        })
    }
}

/// Why learning or reading a book was refused, named — the same form as
/// [`super::Refusal`]: a namespaced [`Refusal::name`], a `Display` that is the
/// name, and `std::error::Error`. This enum stays local because a book knows
/// neither the module key [`super::Refusal::Full`] carries nor the hut, and
/// the two lists' own reading failures are about tokens, not modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this book's own refusal set, closed on purpose
pub enum Refusal {
    /// The book holds its maximum of active recipes: `canLearnRecipe`
    /// returns silently (`AbstractCraftingBuildingModule.java:147-151`); the
    /// shape is [`super::Refusal::Full`]'s `capacity`/`held` pair.
    Full { capacity: i32, held: i32 },
    /// The caller's compatibility predicate refused the token:
    /// `isRecipeCompatibleWithCraftingModule` answered false (`:185-190`,
    /// the `GenericRecipe.of(token)` step included — see the module doc).
    Incompatible { token: Token },
    /// A present key holding the wrong kind, or a list record that is not a
    /// readable token, under `key`. **The port's own**: Java's
    /// `deserializeNBT` (`:241-265`) would throw or read a zero here.
    WrongKind { key: &'static str },
}

impl Refusal {
    /// A stable name, namespaced like a registry entry so it can never be
    /// mistaken for a sentence.
    pub fn name(self) -> &'static str {
        match self {
            Self::Full { .. } => "building.recipes.refusal.full",
            Self::Incompatible { .. } => "building.recipes.refusal.incompatible",
            Self::WrongKind { .. } => "building.recipes.refusal.wrong_kind",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// A token as the request system saves one: `{NType: 0, Data: {Id_LSB, Id_MSB}}`
/// (`AbstractTokenFactory.java:42-43`, `:55-59`) — the record
/// `StandardFactoryController.serialize` writes into both Java lists
/// (`:219-220`, `:227`).
fn token_tag(token: Token) -> Tag {
    Tag::compound([
        ("NType", Tag::Short(TOKEN_FACTORY_ID)),
        (
            "Data",
            Tag::compound([
                ("Id_LSB", common::long(token.lsb())),
                ("Id_MSB", common::long(token.msb())),
            ]),
        ),
    ])
}

fn token_list(tokens: &[Token]) -> Tag {
    Tag::List(tokens.iter().copied().map(token_tag).collect())
}

/// The tokens under `key`, deduplicated in read order: a token already read
/// is not added twice (`:252-254`, `:263-265`). An absent key is empty
/// (`:242`, `:260`); anything present but unreadable is [`Refusal::WrongKind`].
fn tokens_of(data: &Compound, key: &'static str) -> Result<Vec<Token>, Refusal> {
    if data.get(&key.into()).is_none() {
        return Ok(Vec::new());
    }
    let mut tokens = Vec::new();
    for record in common::records_of(data, key).map_err(|_| Refusal::WrongKind { key })? {
        let token = token_of(record).ok_or(Refusal::WrongKind { key })?;
        if !tokens.contains(&token) {
            tokens.push(token);
        }
    }
    Ok(tokens)
}

/// The token inside one saved record, when it is the standard token factory
/// this port reads (`StandardToken`, `building_settings_api/value.rs:33-36`).
fn token_of(record: &Compound) -> Option<Token> {
    match record.get(&"NType".into()) {
        Some(Tag::Short(TOKEN_FACTORY_ID)) => {}
        _ => return None,
    }
    let inner = common::nested_of(record, "Data").ok()?;
    Some(Token::from_halves(
        common::long_of(&inner, "Id_MSB").ok()?,
        common::long_of(&inner, "Id_LSB").ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(n: u128) -> Token {
        Token::new(n)
    }

    fn out(name: &str) -> ItemStorage {
        ItemStorage::new(
            crate::crafting::ItemId::of(
                crate::inventory::ItemName::new(name).expect("a valid item name"),
            ),
            1,
        )
    }

    fn recipe_with_primary(name: &str) -> RecipeStorage {
        RecipeStorage::builder()
            .with_primary_output(Some(out(name)))
            .build()
            .expect("a valid recipe")
    }

    fn primary_name(recipe: &RecipeStorage) -> Option<String> {
        recipe
            .primary_output()
            .map(|output| output.item().name().as_str().to_owned())
    }

    fn book_with(tokens: &[u128]) -> RecipeBook {
        let mut book = RecipeBook::new();
        for &n in tokens {
            book.learn(tok(n), 3, false, |_| true).unwrap();
        }
        book
    }

    fn lookup<'a>(
        recipes: &'a [(Token, RecipeStorage)],
    ) -> impl Fn(Token) -> Option<&'a RecipeStorage> + 'a {
        move |token| {
            recipes
                .iter()
                .find(|entry| entry.0 == token)
                .map(|entry| &entry.1)
        }
    }

    #[test]
    fn the_ceiling_at_level_one_is_two_plain_recipes() {
        // `Capacity::Recipes` at level 1 (`capacity.rs:153`): 2^1 = 2.
        assert_eq!(RecipeBook::max_recipes(1, false), 2);
        let mut book = RecipeBook::new();
        assert!(book.has_space(1, false));
        book.learn(tok(1), 1, false, |_| true).unwrap();
        book.learn(tok(2), 1, false, |_| true).unwrap();
        assert!(!book.has_space(1, false));
        assert_eq!(
            book.learn(tok(3), 1, false, |_| true),
            Err(Refusal::Full {
                capacity: 2,
                held: 2
            })
        );
        assert_eq!(book.recipes(), &[tok(1), tok(2)]);
    }

    #[test]
    fn the_ceiling_follows_the_level_and_the_many_multiplier() {
        // `2^level` (`:171-178`), ×5 when the module learns many (`:87`).
        assert_eq!(RecipeBook::max_recipes(2, false), 4);
        assert_eq!(RecipeBook::max_recipes(3, false), 8);
        assert_eq!(RecipeBook::max_recipes(1, true), 10);
        assert_eq!(RecipeBook::max_recipes(2, true), 20);
        // A level-2 plain hut takes a third recipe a level-1 hut refused.
        let mut book = RecipeBook::new();
        for n in 1..=3 {
            book.learn(tok(n), 2, false, |_| true).unwrap();
        }
        assert_eq!(book.active_count(), 3);
        assert!(book.has_space(2, false));
    }

    #[test]
    fn a_disabled_recipe_gives_its_place_back() {
        let mut book = RecipeBook::new();
        book.learn(tok(1), 1, false, |_| true).unwrap();
        book.learn(tok(2), 1, false, |_| true).unwrap();
        assert!(book.learn(tok(3), 1, false, |_| true).is_err());

        assert!(book.disable(tok(1)));
        assert!(book.is_disabled(tok(1)));
        assert_eq!(book.active_count(), 1);
        assert!(
            book.has_space(1, false),
            "disabling frees a place (`:155-165`)"
        );

        book.learn(tok(3), 1, false, |_| true).unwrap();
        assert_eq!(book.recipes(), &[tok(1), tok(2), tok(3)]);

        // Enabling takes the place again.
        assert!(book.enable(tok(1)));
        assert!(!book.is_disabled(tok(1)));
        assert_eq!(book.active_count(), 3);
        assert!(!book.has_space(1, false));
    }

    #[test]
    fn an_unknown_token_disables_and_enables_nothing() {
        let mut book = RecipeBook::new();
        book.learn(tok(1), 1, false, |_| true).unwrap();
        assert!(
            !book.disable(tok(99)),
            "not learned: `toggle` cannot name it"
        );
        assert!(!book.enable(tok(99)));
        assert!(
            !book.enable(tok(1)),
            "not disabled: nothing to switch back on"
        );
        assert!(book.disable(tok(1)));
        assert!(
            !book.disable(tok(1)),
            "already disabled: no duplicate entry"
        );
        assert_eq!(book.disabled_recipes(), &[tok(1)]);
        assert_eq!(book.active_count(), 0);
    }

    #[test]
    fn a_recipe_the_predicate_refuses_is_not_learned() {
        // The predicate stands for `isRecipeCompatibleWithCraftingModule`
        // (`:185-190`): `GenericRecipe.of(token)` then `isRecipeCompatible`.
        let mut book = RecipeBook::new();
        assert!(!book.can_learn(tok(7), 1, false, |_| false));
        assert_eq!(
            book.learn(tok(7), 1, false, |_| false),
            Err(Refusal::Incompatible { token: tok(7) })
        );
        assert!(book.recipes().is_empty());
        // The same token is accepted once the predicate admits it.
        book.learn(tok(7), 1, false, |t| t == tok(7)).unwrap();
        assert_eq!(book.recipes(), &[tok(7)]);
    }

    #[test]
    fn learning_a_token_twice_changes_nothing() {
        // `addRecipeToList` returns silently on a token already present
        // (`:898-911`), even on a full book.
        let mut book = RecipeBook::new();
        book.learn(tok(1), 1, false, |_| true).unwrap();
        book.learn(tok(2), 1, false, |_| true).unwrap();
        book.learn(tok(1), 1, false, |_| false).unwrap();
        assert_eq!(book.recipes(), &[tok(1), tok(2)]);
    }

    #[test]
    fn the_compound_round_trips_under_the_java_keys() {
        let mut book = RecipeBook::new();
        book.learn(tok(1), 3, false, |_| true).unwrap();
        book.learn(tok(2), 3, false, |_| true).unwrap();
        book.learn(
            tok(0x1234_5678_9abc_def0_1111_2222_3333_4444),
            3,
            false,
            |_| true,
        )
        .unwrap();
        book.disable(tok(2));

        let data = book.to_compound();
        // `TAG_RECIPES` / `TAG_DISABLED_RECIPES` (`NbtTagConstants.java:368`, `:373`).
        assert!(data.get(&TAG_RECIPES.into()).is_some());
        assert!(data.get(&TAG_DISABLED_RECIPES.into()).is_some());
        assert_eq!(TAG_RECIPES, "recipes");
        assert_eq!(TAG_DISABLED_RECIPES, "disabledrecipes");

        let read = RecipeBook::from_compound(&data).unwrap();
        assert_eq!(read, book);
        assert_eq!(read.active_count(), 2);
    }

    #[test]
    fn a_duplicate_token_on_read_is_not_added_twice() {
        // `deserializeNBT` skips a token already present (`:252-254`, `:263-265`).
        let data = Compound::from([
            (
                TAG_RECIPES.into(),
                Tag::List(vec![
                    token_tag(tok(1)),
                    token_tag(tok(1)),
                    token_tag(tok(2)),
                ]),
            ),
            (
                TAG_DISABLED_RECIPES.into(),
                Tag::List(vec![token_tag(tok(2)), token_tag(tok(2))]),
            ),
        ]);
        let book = RecipeBook::from_compound(&data).unwrap();
        assert_eq!(book.recipes(), &[tok(1), tok(2)]);
        assert_eq!(book.disabled_recipes(), &[tok(2)]);
        assert_eq!(book.active_count(), 1);
    }

    #[test]
    fn an_absent_key_reads_as_an_empty_list() {
        // Both reads are guarded by `contains` (`:242`, `:260`).
        let book = RecipeBook::from_compound(&Compound::default()).unwrap();
        assert_eq!(book, RecipeBook::new());

        let data = Compound::from([(TAG_RECIPES.into(), token_list(&[tok(5)]))]);
        let book = RecipeBook::from_compound(&data).unwrap();
        assert_eq!(book.recipes(), &[tok(5)]);
        assert!(book.disabled_recipes().is_empty());
    }

    #[test]
    fn a_present_key_of_the_wrong_kind_is_refused_by_name() {
        let data = Compound::from([(TAG_RECIPES.into(), common::int(3))]);
        assert_eq!(
            RecipeBook::from_compound(&data),
            Err(Refusal::WrongKind { key: TAG_RECIPES })
        );
        // A record that is not a standard token is the same refusal, on its key.
        let data = Compound::from([(
            TAG_DISABLED_RECIPES.into(),
            Tag::List(vec![Tag::compound([("NType", Tag::Short(9))])]),
        )]);
        assert_eq!(
            RecipeBook::from_compound(&data),
            Err(Refusal::WrongKind {
                key: TAG_DISABLED_RECIPES
            })
        );
    }

    #[test]
    fn every_refusal_has_its_own_namespaced_name() {
        let all = [
            Refusal::Full {
                capacity: 2,
                held: 2,
            },
            Refusal::Incompatible { token: tok(1) },
            Refusal::WrongKind { key: TAG_RECIPES },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().starts_with("building.recipes.refusal."));
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
        }
    }

    #[test]
    fn the_first_fulfillable_recipe_wins_over_a_later_one() {
        // The walk returns the first storage `canFullFillRecipe` accepts
        // (`:786-793`): a later fulfilable recipe is never tested.
        let recipes = vec![
            (tok(1), recipe_with_primary("minecraft:zebra_first")),
            (tok(2), recipe_with_primary("minecraft:apple_second")),
        ];
        let book = book_with(&[1, 2]);
        let seen = std::cell::RefCell::new(Vec::new());
        let found = book
            .first_fulfillable(
                lookup(&recipes),
                |_| true,
                |candidate| {
                    seen.borrow_mut()
                        .push(primary_name(candidate).unwrap_or_default());
                    true
                },
            )
            .expect("the first recipe is fulfilable");
        assert_eq!(
            primary_name(&found).as_deref(),
            Some("minecraft:zebra_first")
        );
        assert_eq!(
            *seen.borrow(),
            vec!["minecraft:zebra_first".to_owned()],
            "the second recipe was never tested (`:790-791`)"
        );
    }

    #[test]
    fn a_non_fulfillable_first_recipe_yields_to_the_second_learned_one() {
        // `canFullFillRecipe` false → continue (`:786-791`); the next recipe
        // that passes is returned (`:793`). The outputs are named so that
        // learn order (`zebra`, then `apple`) is not alphabetical order.
        let recipes = vec![
            (tok(1), recipe_with_primary("minecraft:zebra_first")),
            (tok(2), recipe_with_primary("minecraft:apple_second")),
        ];
        let book = book_with(&[1, 2]);
        let seen = std::cell::RefCell::new(Vec::new());
        let found = book
            .first_fulfillable(
                lookup(&recipes),
                |_| true,
                |candidate| {
                    let name = primary_name(candidate).unwrap_or_default();
                    let fulfilable = name == "minecraft:apple_second";
                    seen.borrow_mut().push(name);
                    fulfilable
                },
            )
            .expect("the second learned recipe is fulfilable");
        assert_eq!(
            primary_name(&found).as_deref(),
            Some("minecraft:apple_second")
        );
        assert_eq!(
            *seen.borrow(),
            vec![
                "minecraft:zebra_first".to_owned(),
                "minecraft:apple_second".to_owned(),
            ],
            "tried in learn order, not content order (`:770-774`)"
        );
    }

    #[test]
    fn a_disabled_recipe_is_skipped_even_when_first_and_fulfillable() {
        // A token in `disabledRecipes` is passed over (`:774-777`), before
        // `canFullFillRecipe` is ever asked about it (`:786-789`).
        let recipes = vec![
            (tok(1), recipe_with_primary("minecraft:disabled_first")),
            (tok(2), recipe_with_primary("minecraft:active_second")),
        ];
        let mut book = book_with(&[1, 2]);
        assert!(book.disable(tok(1)));
        let seen = std::cell::RefCell::new(Vec::new());
        let found = book
            .first_fulfillable(
                lookup(&recipes),
                |_| true,
                |candidate| {
                    seen.borrow_mut()
                        .push(primary_name(candidate).unwrap_or_default());
                    true
                },
            )
            .expect("the enabled second recipe is fulfilable");
        assert_eq!(
            primary_name(&found).as_deref(),
            Some("minecraft:active_second")
        );
        assert_eq!(
            *seen.borrow(),
            vec!["minecraft:active_second".to_owned()],
            "the disabled recipe was never tested"
        );
    }

    #[test]
    fn an_unresolvable_token_is_skipped_without_panicking() {
        // `get(token)` answers `null` → the token is passed over (`:779-780`).
        let recipes = vec![(tok(2), recipe_with_primary("minecraft:known_second"))];
        let book = book_with(&[1, 2]);
        let found = book
            .first_fulfillable(lookup(&recipes), |_| true, |_| true)
            .expect("the resolvable second recipe is fulfilable");
        assert_eq!(
            primary_name(&found).as_deref(),
            Some("minecraft:known_second")
        );
    }

    #[test]
    fn a_recipe_whose_alternate_output_passes_is_retained() {
        // `stackPredicate.test(primary) || anyMatch(alternate)` (`:780`): the
        // primary fails, an alternate passes, and the multi-output recipe is
        // handed on as its classic retargeting (`:787`).
        let multi = RecipeStorage::builder()
            .with_primary_output(Some(out("minecraft:primary")))
            .with_alternate_outputs(vec![out("minecraft:alternate_wanted")])
            .build()
            .expect("a valid recipe");
        let recipes = vec![(tok(1), multi)];
        let book = book_with(&[1]);
        let found = book
            .first_fulfillable(
                lookup(&recipes),
                |storage| storage.item().name().as_str() == "minecraft:alternate_wanted",
                |_| true,
            )
            .expect("the alternate output passes the predicate");
        assert_eq!(
            primary_name(&found).as_deref(),
            Some("minecraft:alternate_wanted"),
            "retargeted on the alternate that matched (`:787`)"
        );
        assert!(
            found.alternate_outputs().is_empty(),
            "the classic form drops the alternates"
        );
    }

    #[test]
    fn no_acceptable_recipe_answers_none_and_the_book_is_unchanged() {
        // Nothing passes `canFullFillRecipe` → `null` (`:770-794`), and the
        // search itself does not touch the learned list.
        let recipes = vec![
            (tok(1), recipe_with_primary("minecraft:first")),
            (tok(2), recipe_with_primary("minecraft:second")),
        ];
        let book = book_with(&[1, 2]);
        let before = book.recipes().to_vec();
        let seen = std::cell::RefCell::new(Vec::new());
        let found = book.first_fulfillable(
            lookup(&recipes),
            |_| true,
            |candidate| {
                seen.borrow_mut()
                    .push(primary_name(candidate).unwrap_or_default());
                false
            },
        );
        assert!(found.is_none());
        assert_eq!(seen.borrow().len(), 2, "both recipes were tested");
        assert_eq!(book.recipes(), before.as_slice());
    }
}
