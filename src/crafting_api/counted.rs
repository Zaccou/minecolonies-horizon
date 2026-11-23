//! `minecolonies:counted` — an ingredient wrapped with a count.
//!
//! Java reference: `api/crafting/CountedIngredient.java` (128 lines).
//!
//! **What it is for.** A vanilla ingredient asks "is this item acceptable in this
//! cell?" and nothing else, so a recipe that wants sixteen cobblestone in one
//! cell has no way to say so. `CountedIngredient` answers the same question and
//! adds one number (`:47-52`); the recipe file writes it around any other
//! ingredient:
//!
//! ```json
//! {
//!     "type": "minecolonies:counted",
//!     "item": { "item": "minecraft:cobblestone" },
//!     "count": 16
//! }
//! ```
//!
//! **The child is any ingredient, not any item.** `Serializer.parse` reads it
//! with `Ingredient.fromJson(json.get("item"))` (`:96`) — the key is named `item`
//! but the value is an ingredient object, so a tag, a list of alternatives or one
//! of this mod's two kinds nests inside. [`CountedIngredient::admits`] therefore
//! delegates to `crate::crafting::Ingredient`, which already answers all five
//! shapes (`src/crafting/ingredient.rs`).
//!
//! **The question does not change, only the number.** The constructor hands the
//! parent `Ingredient` the child's own stacks — `super(Arrays.stream(child.getItems())
//! .map(ItemValue::new))` (`:41`) — so the counted ingredient accepts **exactly**
//! the items the child accepts: a `forge:chests` tag wrapped in `minecolonies:counted`
//! still refuses a furnace. `getItems()` (`:56-66`) only copies those stacks and
//! changes their count.
//!
//! **Where the count goes.** This port's ingredient is a predicate, not a stack
//! list, so the count is offered where a grid matcher needs it —
//! [`CountedIngredient::demand`] — and a caller also carries the same number in
//! `grid::InputSlot::count`, which is how the grid gets its "sixteen in one cell"
//! rule (`grid.rs`). `demand` is read by the tests below only, and says out loud
//! what `InputSlot::count` stores.

use crate::crafting::{Facts, Ingredient, ItemId};

use super::Refusal;

/// The `type` value this ingredient registers under (`:32`).
pub const TYPE: &str = "minecolonies:counted";

/// An ingredient and the number of items one cell must hold of it.
#[derive(Clone, Debug, PartialEq)]
pub struct CountedIngredient {
    /// The wrapped ingredient (`:35`).
    pub child: Ingredient,
    /// How many (`:36`). Always at least one: see [`Self::parse`].
    pub count: u32,
}

impl CountedIngredient {
    pub fn new(child: Ingredient, count: u32) -> Self {
        Self { child, count }
    }

    /// One `{"type": "minecolonies:counted", …}` value.
    ///
    /// | Field | Java | Default |
    /// | --- | --- | --- |
    /// | `item` | the child ingredient, read with `Ingredient.fromJson` (`:96`) | none — `get` answers `null` and `Ingredient.fromJson` throws |
    /// | `count` | `GsonHelper.getAsInt(json, "count", 1)` (`:97`) | 1 |
    ///
    /// **One divergence, stated.** Java accepts `count <= 0` and builds stacks of
    /// that count (`:62`), i.e. stacks that are empty — an ingredient no cell can
    /// ever satisfy, and one the game never complains about. This port refuses it
    /// as [`Refusal::CountedEmpty`]: a recipe that can never be crafted is a
    /// mistake in the file, and no shipped file makes it.
    pub fn parse(value: &mod_api::serde_json::Value) -> Result<Self, Refusal> {
        value.as_object().ok_or(Refusal::NotAnObject)?;
        if !crate::crafting::has(value, "item") {
            return Err(Refusal::MissingField { field: "item" });
        }
        let child = Ingredient::parse(
            value.get("item").ok_or(Refusal::MissingField { field: "item" })?,
            "item",
        )?;
        let count = crate::crafting::int_or(value, "count", 1)?;
        let count = u32::try_from(count).map_err(|_| Refusal::CountedEmpty { found: count })?;
        if count == 0 {
            return Err(Refusal::CountedEmpty { found: 0 });
        }
        Ok(Self { child, count })
    }

    /// Whether one cell holding `item` satisfies the child (`CountedIngredient`
    /// inherits `Ingredient.test` and never narrows it).
    pub fn admits(&self, item: &ItemId, facts: &dyn Facts) -> bool {
        self.child.admits(item, facts)
    }

    /// How many of `item` a cell must hold: the count when the child accepts it,
    /// nothing otherwise.
    ///
    /// This is Java's `getItems()` (`:56-66`) asked one item at a time: the
    /// answer is the count for every member of the child, and there is no answer
    /// for anything else.
    pub fn demand(&self, item: &ItemId, facts: &dyn Facts) -> Option<u32> {
        self.admits(item, facts).then_some(self.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{Food, NoFacts};
    use crate::inventory::ItemName;
    use mod_api::serde_json;

    fn json(text: &str) -> mod_api::serde_json::Value {
        serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    fn item(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a valid name"))
    }

    /// A tag table, and the only honest shape one can have: a tag is a **set of
    /// items**.
    ///
    /// The decisive in-tree site is `CountedIngredient.java:41`:
    /// `super(Arrays.stream(child.getItems()).map(ItemValue::new))` — the counted
    /// ingredient hands the parent `Ingredient` the child's own stacks, so
    /// `Ingredient.test` is a membership test over them and nothing else. A
    /// `forge:chests` tag wrapped in `minecolonies:counted` therefore refuses a
    /// furnace, and `:60-63` changes only the count of the stacks it keeps.
    ///
    /// Two more sites say the same thing about tags in general:
    /// `ItemStackUtils.java:151` — `ISFOOD` is `!stack.is(ModTags.excludedFood)`,
    /// a membership test — and `DefaultItemTagsProvider.java:151-160`, which lists
    /// the members that make that one true (`poisonous_potato`, `rotten_flesh`, …).
    /// An item the tag does not list answers `false`; it never answers "yes
    /// because the tag exists". A table keyed on the tag name alone would accept a
    /// furnace as a chest, which is exactly the red this test used to hide.
    struct Tags(Vec<(&'static str, ItemId)>);

    impl Tags {
        fn of(tag: &'static str, members: &[&str]) -> Self {
            Self(members.iter().map(|name| (tag, item(*name))).collect())
        }
    }

    impl Facts for Tags {
        fn in_tag(&self, tag: &str, item: &ItemId) -> bool {
            self.0
                .iter()
                .any(|(known, member)| *known == tag && member.same_item(item, false))
        }
        fn food(&self, _item: &ItemId) -> Option<Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    #[test]
    fn the_type_name_is_the_one_a_file_writes() {
        assert_eq!(TYPE, "minecolonies:counted");
    }

    #[test]
    fn count_defaults_to_one_and_the_child_is_an_ingredient() {
        // `CountedIngredient.java:97`.
        let counted =
            CountedIngredient::parse(&json(r#"{"item": {"item": "minecraft:cobblestone"}}"#))
                .expect("a counted ingredient");
        assert_eq!(counted.count, 1);
        assert_eq!(counted.child, Ingredient::Item(item("minecraft:cobblestone")));
    }

    #[test]
    fn a_counted_tag_asks_the_same_tag_question_as_the_bare_tag() {
        let counted = CountedIngredient::parse(&json(
            r#"{"item": {"tag": "forge:chests"}, "count": 16}"#,
        ))
        .expect("a counted tag");
        assert_eq!(counted.count, 16);
        assert_eq!(counted.child, Ingredient::Tag("forge:chests".into()));

        let tags = Tags::of("forge:chests", &["minecraft:chest", "minecraft:trapped_chest"]);
        let bare = Ingredient::Tag("forge:chests".into());
        // The table itself is checked first: the red this test was written for came
        // from a double that answered "yes" on the tag's *name*, admitting every
        // item (`CountedIngredient.java:41`: the accepted set is the child's
        // stacks, so a furnace is not in it). A fixture that lies must fail here,
        // not three assertions later.
        assert!(
            !tags.in_tag("forge:chests", &item("minecraft:furnace")),
            "the tag table must refuse a non-member, or this test proves nothing"
        );
        // The point of the type: it adds a count, it does not change the question.
        for probe in ["minecraft:chest", "minecraft:trapped_chest", "minecraft:furnace"] {
            assert_eq!(
                counted.admits(&item(probe), &tags),
                bare.admits(&item(probe), &tags),
                "{probe}: a counted tag must ask what the plain tag asks"
            );
        }
        assert_eq!(counted.demand(&item("minecraft:chest"), &tags), Some(16));
        // A furnace is not among the child's stacks, and the counted ingredient
        // inherits exactly those (`CountedIngredient.java:41`; the tag-membership
        // reading of `stack.is(tag)` is `ItemStackUtils.java:151`).
        assert_eq!(counted.demand(&item("minecraft:furnace"), &tags), None);
        // No tag loaded, no answer: the honest default.
        assert_eq!(counted.demand(&item("minecraft:chest"), &NoFacts), None);
    }

    #[test]
    fn a_count_of_zero_or_less_is_refused_by_name() {
        // Java would build an empty stack here (`:62`); the port refuses.
        assert_eq!(
            CountedIngredient::parse(&json(
                r#"{"item": {"item": "minecraft:cobblestone"}, "count": 0}"#
            )),
            Err(Refusal::CountedEmpty { found: 0 })
        );
        assert_eq!(
            CountedIngredient::parse(&json(
                r#"{"item": {"item": "minecraft:cobblestone"}, "count": -3}"#
            )),
            Err(Refusal::CountedEmpty { found: -3 })
        );
    }

    #[test]
    fn the_child_is_required_and_a_broken_one_keeps_its_reason() {
        assert_eq!(
            CountedIngredient::parse(&json(r#"{"count": 4}"#)),
            Err(Refusal::MissingField { field: "item" })
        );
        // The file-level refusal travels wrapped, so the log keeps both names.
        let broken = CountedIngredient::parse(&json(r#"{"item": {"type": "minecolonies:unknown"}}"#));
        assert!(matches!(broken, Err(Refusal::Ingredient(_))));
    }
}
