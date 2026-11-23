//! Where in a citizen's 27 slots an item is, how many there are, and whether
//! anything fits any more.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenInventoryHandler.java`
//! (62 lines, 7 methods, two of them overloads) and `core/entity/citizen/
//! citizenhandlers/CitizenInventoryHandler.java` (106 lines) — which is seven
//! one-line delegations to `InventoryUtils`, so the **rules** are `InventoryUtils`
//! and the **surface** is all this handler adds.
//!
//! **The seven methods are four questions.** `findFirstSlotInInventoryWith(Item)`
//! and `(Block)` are one lookup with two spellings, and the same for the count,
//! the test and — with only one spelling — `isInventoryFull`. Java itemizes them
//! because a caller may hold a `Block`; the port has no `Block` type and says so,
//! so the block overload is `MANQUANT.md` §2 and not a second function here.
//!
//! **`-1` is `None`, and the conversion is explicit.** Java's "no slot" is
//! `-1`, which is also what a caller passes to `setStackInSlot` to mean nothing.
//! [`first_slot`] answers `Option<usize>` and [`java_slot`] is the one place the
//! sentinel exists, so a caller that needs Java's number asks for it by name.
//!
//! **`is_full` means every slot holds something.** `ItemHandlerHelper`-style
//! fullness (`InventoryCitizen.hasSpace`) is a slot test, not a capacity test: an
//! inventory of 27 slots each holding one plank is full, and nothing can be added
//! even though 1 701 items would fit. `crate::inventory::Inventory::is_full` has
//! the same meaning and the same doc, so this handler is a thin view over it
//! rather than a second rule.
//!
//! **Nothing here ticks, reads or writes.** The slots belong to the entity's
//! container; `crate::inventory::engine` is the only file in the crate that calls
//! the host, and this handler works on the working copy it reads.

use crate::inventory::{Inventory, ItemName};

/// `InventoryCitizen.INVENTORY_SIZE` (`api/inventory/InventoryCitizen.java:40`):
/// **27** for every citizen, whatever its job. The research
/// `citizen_inv_slots` raises it in steps of nine (`:549-553`), which is the
/// caller's number, not this constant's.
pub const SLOTS: usize = 27;

/// `findFirstSlotInInventoryWith` (`:254-270`), in slot order. Java's `-1` is
/// [`java_slot`]'s.
pub fn first_slot(inventory: &Inventory<'_>, item: &ItemName) -> Option<usize> {
    inventory.first_slot_of(item)
}

/// `getItemCountInInventory` (`:278-294`): every slot, summed.
pub fn count(inventory: &Inventory<'_>, item: &ItemName) -> u32 {
    inventory.count(item)
}

/// `hasItemInInventory` (`:302-318`): the same question as [`first_slot`], asked
/// as a boolean because that is how Java asks it.
pub fn has(inventory: &Inventory<'_>, item: &ItemName) -> bool {
    inventory.first_slot_of(item).is_some()
}

/// `isInventoryFull` (`:320-324`): `!hasSpace()` — every slot occupied.
pub fn is_full(inventory: &Inventory<'_>) -> bool {
    inventory.is_full()
}

/// Java's `-1` for "no slot", in the one place the sentinel exists.
pub fn java_slot(found: Option<usize>) -> i32 {
    found.map_or(-1, |slot| slot as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{SingleLimit, Stack};

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("a valid registry name")
    }

    fn stack(name: &str, count: u32) -> Stack {
        Stack::new(item(name), count).expect("a legal stack")
    }

    #[test]
    fn the_first_slot_is_the_lowest_index_and_a_missing_item_is_java_minus_one() {
        let limits = SingleLimit(64);
        let mut inventory = Inventory::new(SLOTS, &limits);
        inventory.insert(&stack("minecraft:oak_planks", 4)).unwrap();
        inventory.insert(&stack("minecraft:stone", 2)).unwrap();
        inventory.insert(&stack("minecraft:oak_planks", 1)).unwrap();

        let found = first_slot(&inventory, &item("minecraft:oak_planks"));
        assert_eq!(found, Some(0), "slot order, not the biggest stack");
        assert_eq!(java_slot(found), 0);
        assert_eq!(first_slot(&inventory, &item("minecraft:carrot")), None);
        assert_eq!(java_slot(None), -1);
    }

    #[test]
    fn the_count_sums_every_slot_that_holds_the_item() {
        let limits = SingleLimit(64);
        let mut inventory = Inventory::new(SLOTS, &limits);
        inventory.insert(&stack("minecraft:oak_planks", 4)).unwrap();
        inventory.insert(&stack("minecraft:oak_planks", 3)).unwrap();
        inventory.insert(&stack("minecraft:stone", 9)).unwrap();
        assert_eq!(count(&inventory, &item("minecraft:oak_planks")), 7);
        assert_eq!(count(&inventory, &item("minecraft:carrot")), 0);
    }

    #[test]
    fn has_and_first_slot_answer_the_same_question_two_ways() {
        let limits = SingleLimit(64);
        let mut inventory = Inventory::new(SLOTS, &limits);
        assert!(!has(&inventory, &item("minecraft:stone")));
        inventory.insert(&stack("minecraft:stone", 1)).unwrap();
        assert!(has(&inventory, &item("minecraft:stone")));
        assert_eq!(
            has(&inventory, &item("minecraft:stone")),
            first_slot(&inventory, &item("minecraft:stone")).is_some()
        );
    }

    #[test]
    fn a_full_inventory_is_one_where_no_slot_is_empty_even_if_stacks_have_room() {
        let limits = SingleLimit(64);
        let mut inventory = Inventory::new(2, &limits);
        inventory.insert(&stack("minecraft:oak_planks", 1)).unwrap();
        assert!(!is_full(&inventory), "one slot is still empty");
        inventory.insert(&stack("minecraft:stone", 1)).unwrap();
        assert!(
            is_full(&inventory),
            "two slots holding one item each: 126 more would fit, and none goes in"
        );
        assert_eq!(
            inventory.insert(&stack("minecraft:carrot", 1)),
            Err(crate::inventory::Refusal::InventoryFull),
            "the caller is told nothing moved"
        );
    }

    #[test]
    fn the_slot_count_is_the_twenty_seven_of_every_citizen() {
        assert_eq!(SLOTS, 27, "InventoryCitizen.java:40");
        let limits = SingleLimit(64);
        assert_eq!(Inventory::new(SLOTS, &limits).len(), 27);
    }
}
