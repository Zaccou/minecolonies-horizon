//! Two rules with one shape and different answers: does this item stack pay this
//! cost?
//!
//! Java reference: `api/research/IGlobalResearch.java:205-234`, and the one call
//! site that uses both, `core/research/LocalResearchTree.java:187-195`.
//!
//! # Why there are two
//!
//! `attemptBeginResearch` takes the cost out of the **university hut** first, then
//! out of the **player**, and the two halves use a different stack test:
//!
//! ```java
//! InventoryUtils.reduceBuildingThenPlayerInventory(building, player, itemsToTake,
//!     stack -> IGlobalResearch.isUniversityResearchMatch(stack, item),
//!     stack -> IGlobalResearch.isPlayerResearchMatch(stack, item));
//! ```
//!
//! `isUniversityResearchMatch` (`:225-234`) is "same item, and not empty". Nothing
//! else. `isPlayerResearchMatch` (`:205-220`) adds two refusals: an **enchanted**
//! stack does not pay, and a stack with a **custom hover name** does not pay.
//!
//! That asymmetry is the whole point and is not a bug: the university's chest is
//! the colony's, and a colony's named book pays its research bill; the player is a
//! person, and losing a named or enchanted item to a cost they did not read is a
//! loss the mod refuses to take. A cost of `minecraft:book:3` is therefore paid by
//! three unnamed books, or by whatever is in the chest.
//!
//! # What is *not* looked at
//!
//! Neither test looks at the count (the count is the cost's, not the stack's), at
//! durability, or at any component besides enchantments and the name. So a
//! **damaged** diamond pickaxe pays for a diamond cost on both sides, while a
//! renamed one pays only on the university's side.
//!
//! # The port's shape
//!
//! The port has no item NBT — `crate::inventory::Stack` is "an item and a positive
//! count, and knows nothing else" — so the two components are the caller's answer
//! and this module is the rule over them. [`Stack`] is that answer as one value:
//! which item, empty or not, enchanted or not, named or not.

/// An item stack, reduced to the four facts the two match rules read.
///
/// Deliberately not `crate::inventory::Stack`: that one carries a count and this
/// rule never reads it, and that one cannot be empty while Java's test starts with
/// `stack.isEmpty()` (`IGlobalResearch.java:207`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: the four facts `IGlobalResearch`'s two tests read
pub struct Stack<'a> {
    /// `getItem()`, or `None` for an empty stack.
    pub item: Option<&'a str>,
    /// `isEnchanted()` — refused by the player's rule only.
    pub enchanted: bool,
    /// `hasCustomHoverName()` — refused by the player's rule only.
    pub custom_name: bool,
}

impl<'a> Stack<'a> {
    /// An empty slot: no item, so nothing matches (`:207`).
    pub fn empty() -> Stack<'a> {
        Stack::default()
    }

    /// A plain stack of one named item — the shape of every shipped cost.
    pub fn of(item: &'a str) -> Stack<'a> {
        Stack {
            item: Some(item),
            enchanted: false,
            custom_name: false,
        }
    }

    /// The same stack, enchanted.
    pub fn with_enchantments(mut self) -> Stack<'a> {
        self.enchanted = true;
        self
    }

    /// The same stack, renamed.
    pub fn with_custom_name(mut self) -> Stack<'a> {
        self.custom_name = true;
        self
    }

    /// The stack's item name, for the refusal messages of `cost.rs`.
    pub fn item(&self) -> Option<&'a str> {
        self.item
    }
}

/// `isPlayerResearchMatch(stack, cost)` (`:205-220`): same item, not empty, **not
/// enchanted**, **not renamed**.
pub fn player_accepts(stack: &Stack<'_>, cost: &str) -> bool {
    stack.item == Some(cost) && !stack.enchanted && !stack.custom_name
}

/// `isUniversityResearchMatch(stack, cost)` (`:225-234`): same item, not empty.
/// The university's chest does not care about components.
pub fn university_accepts(stack: &Stack<'_>, cost: &str) -> bool {
    stack.item == Some(cost)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOK: &str = "minecraft:book";

    /// The plain case: both rules accept a plain stack of the right item.
    #[test]
    fn a_plain_stack_pays_on_both_sides() {
        let stack = Stack::of(BOOK);
        assert!(player_accepts(&stack, BOOK));
        assert!(university_accepts(&stack, BOOK));
        assert_eq!(stack.item(), Some(BOOK));
    }

    /// The wrong item pays on neither side, and the empty slot pays on neither.
    #[test]
    fn the_wrong_item_and_the_empty_slot_pay_nothing() {
        let stick = Stack::of("minecraft:stick");
        assert!(!player_accepts(&stick, BOOK));
        assert!(!university_accepts(&stick, BOOK));
        let empty = Stack::empty();
        assert!(!player_accepts(&empty, BOOK));
        assert!(!university_accepts(&empty, BOOK));
        assert!(!player_accepts(&empty, ""));
    }

    /// An enchanted stack pays the university and **not** the player. This is the
    /// one difference the two functions exist for.
    #[test]
    fn an_enchanted_stack_pays_the_university_but_not_the_player() {
        let stack = Stack::of(BOOK).with_enchantments();
        assert!(university_accepts(&stack, BOOK));
        assert!(!player_accepts(&stack, BOOK));
    }

    /// A renamed stack, same answer — and the two components are independent: a
    /// stack that is both is refused by the player on the first test it fails
    /// (`:215-219` is one `||`).
    #[test]
    fn a_renamed_stack_pays_the_university_but_not_the_player() {
        let named = Stack::of(BOOK).with_custom_name();
        assert!(university_accepts(&named, BOOK));
        assert!(!player_accepts(&named, BOOK));
        let both = Stack::of(BOOK).with_enchantments().with_custom_name();
        assert!(!player_accepts(&both, BOOK));
        assert!(university_accepts(&both, BOOK));
        assert!(!player_accepts(&both, "minecraft:stick"), "wrong item first");
    }

    /// The name is compared as an id, so a stack of the cost's item under another
    /// name is a different stack — the rules are equality on the item id, and the
    /// vanilla namespace is not filled in here (the caller resolves ids, as
    /// `cost::Cost` already stores them resolved).
    #[test]
    fn the_item_is_compared_verbatim() {
        let bare = Stack::of("book");
        assert!(!player_accepts(&bare, BOOK));
        assert!(player_accepts(&bare, "book"));
    }

    /// The count is not a parameter: two stacks of the same item are the same
    /// answer, because the rule never reads a count. A test states it so a future
    /// reader does not add one.
    #[test]
    fn the_count_is_not_part_of_the_rule() {
        let one = Stack::of(BOOK);
        let many = Stack::of(BOOK);
        assert_eq!(one, many, "the type cannot even carry a count");
    }

    /// `Stack` is `Copy`, so a caller can test a stack without consuming it —
    /// `pay` in `gate.rs` asks the same stack twice, university then player.
    #[test]
    fn a_stack_can_be_tested_twice() {
        let stack = Stack::of(BOOK).with_enchantments();
        let first = university_accepts(&stack, BOOK);
        let second = player_accepts(&stack, BOOK);
        assert!(first);
        assert!(!second);
        assert_eq!(stack, Stack { item: Some(BOOK), enchanted: true, custom_name: false });
    }
}
