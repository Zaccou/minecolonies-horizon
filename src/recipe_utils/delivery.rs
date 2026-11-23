//! What one delivery adds to a request's delivery list.
//!
//! Java reference: `core/colony/requestsystem/requests/AbstractRequest.java:402-408`
//! (`addDelivery(ItemStack)`), `:410-414` (`addDelivery(List<ItemStack>)`), and the
//! two helpers they call — `InventoryUtils.processItemStackListAndMerge`
//! (`InventoryUtils.java:2931-2934`), `getMergedCountedStacksFromList`
//! (`:2810-2828`) and `splitMergedCountedStacksIntoMaxContentStacks`
//! (`:2837-2863`).
//!
//! **A delivery list is never "one stack per delivery".** Java appends the stack
//! and then **normalises the whole list** every time (`:405-406`, `:412-413`):
//! equal stacks are summed, and each total is split into as many full stacks as
//! the item's maximum stack size allows, plus the remainder. Two deliveries of 40
//! stone with a limit of 64 therefore leave **two** stacks (64 and 16), not two
//! stacks of 40 and not one of 80. Anything that reads `getDeliveries()` — the
//! damage state, the request's serialized form, the "already on its way" count —
//! sees the split form, so the split is part of the contract and not a
//! presentation detail.
//!
//! **Java's merge key is the item, ignoring the count.** `:2815` compares with
//! `compareItemStacksIgnoreStackSize`, which is item **and NBT**. The port's
//! [`Stack`] carries an item name and a count and no components
//! (`inventory/stack.rs:93-98` says the same), so two damaged diamond pickaxes
//! are one stack here and two in Java. That is a gap in `Stack`, not in this rule,
//! and `RAPPORT.md` §4 records it.
//!
//! **What this file decides.** `getMergedCountedStacksFromList` accumulates into a
//! `HashMap`, so **Java does not define the order of the resulting list** — two
//! runs, even in one JVM, may hand the same contents back in a different order.
//! [`merge_deliveries`] keeps **first appearance** order, which is stable and the
//! only choice a test can state. And a total that would overflow Java's `int`
//! (which wraps, silently, into a negative count) saturates here instead: a saved
//! count of four billion is corruption, and a negative delivery is worse than a
//! clamped one.
//!
//! **One more divergence, on failure.** Java appends the stack *then* normalises
//! (`:405-406`). Nothing there can fail — every item in a stack is registered and
//! every item has a maximum size. Here the split needs
//! [`SlotLimits::max_count`](crate::inventory::SlotLimits) and that registry can
//! answer `None` or `0`, so [`add_delivery`] builds the new list first and replaces
//! the old one only on success: a refusal leaves the delivery list exactly as it
//! was, where Java's would already carry the appended stack.

use crate::inventory::{ItemName, SlotLimits, Stack};

use super::Refusal;

/// Sum equal items and split every total into stacks no larger than the item's
/// limit — `processItemStackListAndMerge` (`InventoryUtils.java:2931-2934`).
///
/// The order is the order items first appear in `deliveries`; see the module note.
pub fn merge_deliveries(
    deliveries: &[Stack],
    limits: &dyn SlotLimits,
) -> Result<Vec<Stack>, Refusal> {
    // `:2810-2828` — one total per item, in first-appearance order.
    let mut totals: Vec<(ItemName, u32)> = Vec::new();
    for stack in deliveries {
        let item = stack.item().clone();
        match totals.iter().position(|(existing, _)| *existing == item) {
            // `position` returns a number, so the borrow of `totals` ends before
            // this arm takes a new one — `iter_mut().find(..)` would keep it alive
            // into the `None` arm and the `push` there would not compile.
            Some(index) => {
                let total = &mut totals[index].1;
                *total = total.saturating_add(stack.count());
            }
            None => totals.push((item, stack.count())),
        }
    }

    // `:2837-2863` — whole stacks, then the remainder.
    let mut merged = Vec::new();
    for (item, total) in totals {
        let limit = limits.max_count(&item).ok_or_else(|| Refusal::UnknownStackLimit {
            item: item.as_str().to_owned(),
        })?;
        if limit == 0 {
            // `:2842-2843` divides by this; a zero would panic there and divides
            // by zero here.
            return Err(Refusal::ZeroStackLimit { item: item.as_str().to_owned() });
        }

        let full = total / limit;
        for _ in 0..full {
            merged.push(build(&item, limit)?);
        }

        let residual = total % limit;
        if residual > 0 {
            merged.push(build(&item, residual)?);
        }
    }

    Ok(merged)
}

/// A stack of a positive count. The refusal cannot fire — every caller checks the
/// count first — and exists because the count came out of a save.
fn build(item: &ItemName, count: u32) -> Result<Stack, Refusal> {
    Stack::new(item.clone(), count).map_err(|_| Refusal::CountNotPositive {
        item: item.as_str().to_owned(),
    })
}

/// Append one delivery and normalise — `addDelivery(ItemStack)` (`:402-408`).
pub fn add_delivery(
    deliveries: &mut Vec<Stack>,
    incoming: Stack,
    limits: &dyn SlotLimits,
) -> Result<(), Refusal> {
    add_deliveries(deliveries, std::slice::from_ref(&incoming), limits)
}

/// Append several deliveries and normalise once — `addDelivery(List<ItemStack>)`
/// (`:410-414`).
///
/// Java calls `addAll` and then merges **once** for the whole list, so three
/// stacks handed in together produce the same result as three separate calls —
/// normalising is idempotent on an already-normalised list.
pub fn add_deliveries(
    deliveries: &mut Vec<Stack>,
    incoming: &[Stack],
    limits: &dyn SlotLimits,
) -> Result<(), Refusal> {
    let mut combined: Vec<Stack> = Vec::with_capacity(deliveries.len() + incoming.len());
    combined.extend(deliveries.iter().cloned());
    combined.extend(incoming.iter().cloned());

    let merged = merge_deliveries(&combined, limits)?;
    *deliveries = merged;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{ItemLimits, SingleLimit};

    const STONE: &str = "minecraft:stone";
    const DIRT: &str = "minecraft:dirt";

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("a constant id")
    }

    fn stack(name: &str, count: u32) -> Stack {
        Stack::new(item(name), count).expect("a non-zero count")
    }

    fn sixty_four() -> SingleLimit {
        SingleLimit(64)
    }

    #[test]
    fn one_delivery_into_an_empty_list_is_one_stack() {
        let mut deliveries = Vec::new();
        add_delivery(&mut deliveries, stack(STONE, 5), &sixty_four()).expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, 5)]);
    }

    #[test]
    fn two_deliveries_of_one_item_are_summed() {
        let mut deliveries = vec![stack(STONE, 5)];
        add_delivery(&mut deliveries, stack(STONE, 7), &sixty_four()).expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, 12)]);
    }

    #[test]
    fn a_total_past_the_limit_splits_into_full_stacks_and_a_remainder() {
        let mut deliveries = vec![stack(STONE, 40)];
        add_delivery(&mut deliveries, stack(STONE, 40), &sixty_four()).expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, 64), stack(STONE, 16)]);
    }

    #[test]
    fn a_total_that_is_an_exact_multiple_leaves_no_remainder() {
        let mut deliveries = Vec::new();
        add_delivery(&mut deliveries, stack(STONE, 128), &sixty_four()).expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, 64), stack(STONE, 64)]);
    }

    #[test]
    fn several_items_keep_the_order_they_first_appeared_in() {
        let mut deliveries = vec![stack(DIRT, 1)];
        add_delivery(&mut deliveries, stack(STONE, 2), &sixty_four()).expect("a known item");
        assert_eq!(deliveries, vec![stack(DIRT, 1), stack(STONE, 2)]);
    }

    #[test]
    fn one_list_of_deliveries_merges_in_one_pass() {
        let incoming = vec![stack(STONE, 40), stack(STONE, 40), stack(DIRT, 64)];
        let mut deliveries = Vec::new();
        add_deliveries(&mut deliveries, &incoming, &sixty_four()).expect("known items");
        assert_eq!(
            deliveries,
            vec![stack(STONE, 64), stack(STONE, 16), stack(DIRT, 64)]
        );
    }

    #[test]
    fn an_empty_list_of_deliveries_changes_nothing() {
        let mut deliveries = vec![stack(STONE, 3)];
        add_deliveries(&mut deliveries, &[], &sixty_four()).expect("nothing to normalise");
        assert_eq!(deliveries, vec![stack(STONE, 3)]);
    }

    #[test]
    fn a_limit_of_one_gives_one_stack_per_item() {
        // Tools are the real case: `getMaxStackSize` answers 1.
        let mut deliveries = Vec::new();
        add_delivery(&mut deliveries, stack(STONE, 3), &SingleLimit(1)).expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, 1), stack(STONE, 1), stack(STONE, 1)]);
    }

    #[test]
    fn an_item_the_registry_does_not_know_is_refused_by_name() {
        let limits = ItemLimits::new(vec![(item(STONE), 64)]);
        let mut deliveries = vec![stack(STONE, 1)];
        let refused = add_delivery(&mut deliveries, stack(DIRT, 1), &limits)
            .expect_err("the registry has no limit for dirt");
        assert_eq!(refused, Refusal::UnknownStackLimit { item: DIRT.to_owned() });
    }

    #[test]
    fn a_refused_delivery_leaves_the_list_untouched() {
        // Java appends first; this port does not, so a caller that reports the
        // refusal also keeps a consistent list.
        let limits = ItemLimits::new(vec![(item(STONE), 64)]);
        let mut deliveries = vec![stack(STONE, 1)];
        assert!(add_delivery(&mut deliveries, stack(DIRT, 9), &limits).is_err());
        assert_eq!(deliveries, vec![stack(STONE, 1)]);
    }

    #[test]
    fn a_limit_of_zero_is_refused_instead_of_dividing_by_it() {
        let mut deliveries = Vec::new();
        let refused = add_delivery(&mut deliveries, stack(STONE, 1), &SingleLimit(0))
            .expect_err("a zero limit has no divisor");
        assert_eq!(refused, Refusal::ZeroStackLimit { item: STONE.to_owned() });
        assert!(deliveries.is_empty());
    }

    #[test]
    fn a_total_past_a_u32_saturates_instead_of_wrapping_negative() {
        // Java's `int` would wrap to a negative count at `:2819`.
        let mut deliveries = vec![stack(STONE, u32::MAX)];
        add_delivery(&mut deliveries, stack(STONE, 1), &SingleLimit(u32::MAX))
            .expect("a known item");
        assert_eq!(deliveries, vec![stack(STONE, u32::MAX)]);
    }

    #[test]
    fn normalising_twice_changes_nothing_more() {
        let limits = sixty_four();
        let once = merge_deliveries(&[stack(STONE, 100)], &limits).expect("a known item");
        let twice = merge_deliveries(&once, &limits).expect("a known item");
        assert_eq!(once, twice);
    }
}
