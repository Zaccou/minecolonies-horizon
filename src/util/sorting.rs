//! `SortingUtils`: the order a warehouse sorts into, and how many slots that takes.
//!
//! Java reference: `core/util/SortingUtils.java` (193 lines, four private
//! methods and one public one). `sort(CombinedItemHandler)` empties an inventory
//! slot by slot, merges the exact stacks into a `HashMap`, sorts the entries by
//! `(creative tab, item id, damage)` and pushes them back with a slot-skipping
//! heuristic. The *inventory* half is the host's (`getLastIndex`, `insertItem`,
//! `serializeNBT` for the rollback); the *order* and the *count* are decisions,
//! and they are the two things a warehouse has to get right.
//!
//! So this file is three functions and one comparison:
//!
//! | Rule | Java |
//! | --- | --- |
//! | merge two stacks of the same item | `:46-62` (`HashMap` accumulation) |
//! | how many slots an amount needs | `:186-189` (`Math.ceil(amount / maxStack)`) |
//! | what order the entries go in | `:143-161` (`compare`) |
//! | the total, and the per-tab subtotals | `:180-192` (`calcRequiredSlots`) |
//!
//! # The push, now that an inventory handle exists
//!
//! `pushIntoInv` (`:90-134`) is ported as [`push_into`]: it walks the inventory
//! with a slot cursor, retries an insertion five times ("`Could not insert full
//! stack into slot`", `:108-117`) and then *jumps* the cursor to the last index
//! of the current tab when two ratios say the tab is worth abandoning
//! (`:123-133`). Two stated deviations: the port's
//! [`CombinedItemHandler::insert_item`] spills across every handler, so the
//! per-slot insert Java calls is spelled out here over `get_stack_in_slot` /
//! `set_stack_in_slot` / `locate`; and after five failed attempts Java logs and
//! silently drops the chunk, where this port returns [`PushRefusal`] naming the
//! first slot it tried for that chunk.
//!
//! # Two numbers the caller supplies, and why they are numbers
//!
//! `compare` sorts by the **creative tab** of a stack
//! (`IColonyManager.getInstance().getCompatibilityManager().getCreativeTabKey(entry)`)
//! and then by the **integer registry id** of its item
//! (`((ForgeRegistry<Item>) ForgeRegistries.ITEMS).getID(item)`). Neither is a
//! name: a tab is a server-side grouping, and an id is Forge's registration order,
//! which decides the visual order of the warehouse and is what makes sorting a
//! warehouse look stable across sessions. Both arrive as fields, so this file
//! neither invents them nor pretends a string sort would do.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::inventory::{CombinedItemHandler, Stack};

/// One exact stack after the merge: what Java's `ExactMatchItemStorage` keys on,
/// plus the three numbers `compare` reads.
///
/// The identity of the stack itself (item, damage value, NBT) is **not** here:
/// it is the caller's map key, because an NBT payload has no hash this file could
/// compute without assuming one. [`group`] takes whatever key the caller already
/// compares exactly.
// exhaustive: the five fields `compare` and `calcRequiredSlots` read
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortEntry {
    /// How many of the item the merge accumulated (`:58-62`).
    pub amount: u32,
    /// `stack.getMaxStackSize()` (`:186`): **never** `0`, see [`required_slots`].
    pub max_stack: u32,
    /// `getCreativeTabKey(entry)` (`:145-146`): the group the entry belongs to.
    pub creative_tab: i32,
    /// `getId(entry.getItem())` (`:153-159`): Forge's registry id of the item.
    pub item_id: i32,
    /// `entry.getDamageValue()` (`:158`): the last tie-break.
    pub damage: i32,
}

/// The merge half of `sort`: accumulate an amount per exact key
/// (`SortingUtils.java:46-62`).
///
/// ```java
/// final ExactMatchItemStorage storage = new ExactMatchItemStorage(inv.getStackInSlot(i));
/// int amount = storage.getAmount();
/// if (map.containsKey(storage)) { amount += map.remove(storage); }
/// map.put(storage, amount);
/// ```
///
/// Two stacks of the same key — same item, same damage, same NBT — become one
/// entry carrying both counts. A `BTreeMap` rather than a `HashMap` so that two
/// sorts of the same warehouse produce the **same** order before [`compare`] runs;
/// Java's `HashMap` does not, and its sort only looks stable because `compare`
/// breaks every tie it can.
///
/// An empty stack contributes nothing: Java skips them before this point
/// (`:51-54`), so a `0` amount never reaches the map.
pub fn group<K: Ord>(stacks: impl IntoIterator<Item = (K, u32)>) -> BTreeMap<K, u32> {
    let mut merged: BTreeMap<K, u32> = BTreeMap::new();
    for (key, amount) in stacks {
        if amount == 0 {
            continue;
        }
        *merged.entry(key).or_insert(0) += amount;
    }
    merged
}

/// How many slots `amount` of a stack that holds `max_stack` takes:
/// `Math.ceil((double) entry.getValue() / entry.getKey().getItemStack().getMaxStackSize())`
/// (`SortingUtils.java:186`, and again at `:188`).
///
/// The `ceil` is why the answer is not `amount / max_stack`: 65 of a 64-stack is
/// **two** slots, and 128 is still two.
///
/// `None` for `max_stack == 0`, which is the port's refusal: Java divides
/// `double`s, so a zero gives `Infinity`, `Math.ceil(Infinity)` is `Infinity`, and
/// the `sum += ` at `:186` narrows it to `Integer.MAX_VALUE` — a warehouse that
/// asks for two billion slots instead of saying what is wrong. No item reports a
/// max stack of zero (`Host::max_stack_size`, and vanilla's floor is 1), so the
/// refusal only fires on a caller's own arithmetic bug.
pub fn required_slots(amount: u32, max_stack: u32) -> Option<u32> {
    if max_stack == 0 {
        return None;
    }
    Some(amount.div_ceil(max_stack))
}

/// The order the entries are pushed in: `compare` (`SortingUtils.java:143-161`).
///
/// ```java
/// if (creativeTabId1 != creativeTabId2) return creativeTabId1 - creativeTabId2;
/// final int id1 = getId(t1.getKey().getItem());
/// final int id2 = getId(t2.getKey().getItem());
/// if (id1 == id2) return t1.getKey().getDamageValue() - t2.getKey().getDamageValue();
/// return id1 - id2;
/// ```
///
/// Three keys, in that order: **tab**, then **registry id**, then **damage**.
/// The damage comparison only happens when the ids are equal, which is the one
/// branch that is easy to flatten wrongly — a single tuple sort
/// `(tab, id, damage)` gives the same answer, and that is what this is.
///
/// Java returns `a - b` and relies on the caller; a difference of two `i32`s can
/// overflow, so the port uses [`Ord`] and cannot.
pub fn compare(a: &SortEntry, b: &SortEntry) -> Ordering {
    (a.creative_tab, a.item_id, a.damage).cmp(&(b.creative_tab, b.item_id, b.damage))
}

/// The slots the whole map needs: the `AtomicInteger.sum` of
/// `calcRequiredSlots` (`SortingUtils.java:180-192`).
///
/// `None` propagates [`required_slots`]' refusal: one entry with a stack size of
/// zero makes the total meaningless, and answering a partial sum would be worse
/// than answering nothing.
pub fn required_slot_total(entries: impl IntoIterator<Item = SortEntry>) -> Option<u32> {
    let mut total = 0u32;
    for entry in entries {
        total = total.checked_add(required_slots(entry.amount, entry.max_stack)?)?;
    }
    Some(total)
}

/// The slots each creative tab needs: the `Map<Integer, Integer>` half of
/// `calcRequiredSlots` (`:182-189`).
///
/// ```java
/// creativeTabs.put(index, creativeTabs.getOrDefault(index, 0) + (int) Math.ceil(amount / maxStack));
/// ```
///
/// This is what `pushIntoInv` counts **down** (`:120`) to decide a tab is done
/// (`:123`); returned as a map, it is also what a UI needs to show how much of the
/// warehouse each tab will take.
pub fn slots_per_tab(entries: impl IntoIterator<Item = SortEntry>) -> Option<BTreeMap<i32, u32>> {
    let mut tabs: BTreeMap<i32, u32> = BTreeMap::new();
    for entry in entries {
        let slots = required_slots(entry.amount, entry.max_stack)?;
        let held = tabs.entry(entry.creative_tab).or_insert(0);
        *held = held.checked_add(slots)?;
    }
    Some(tabs)
}

/// The entries in the order `sort` pushes them — `entries.stream().sorted(SortingUtils::compare)`
/// (`SortingUtils.java:68-69`).
///
/// Stable, like Java's `Stream.sorted`: two entries that compare equal keep the
/// order they came in, which for a `BTreeMap` source means their key order.
pub fn sort_order(entries: &mut [SortEntry]) {
    entries.sort_by(compare);
}

/// Why [`push_into`] refused: the port's own refusal set, closed on purpose,
/// like `CombinedNbtRefusal` in the inventory layer.
///
/// Java (`SortingUtils.java:108-117`) only logs "`Could not insert full stack
/// into slot, remaining:<stack>`" five times and then abandons the chunk: the
/// caller is never told which slot was faulty, or that anything was lost.
/// [`PushRefusal::CouldNotInsert`] names the first slot tried for the chunk and
/// hands back what is left of it, so a caller can stop, roll back, or report —
/// the same rollback `sort` already does on any exception (`:72-76`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushRefusal {
    /// Five attempts at five successive slots each left a remainder
    /// (`SortingUtils.java:108-117`): `first_slot` is the first slot tried for
    /// this chunk, `remaining` what is left of it after the fifth attempt.
    CouldNotInsert {
        /// The first slot the cursor tried for the chunk that would not land.
        first_slot: usize,
        /// What is left of the chunk after the fifth attempt.
        remaining: Stack,
    },
    /// `entry.max_stack == 0`: Java would build a zero-sized chunk, subtract
    /// nothing, and spin in the `while (tempSize > 0)` loop forever
    /// (`:102-106`). [`required_slots`] already refuses the same zero.
    ZeroMaxStackSize,
}

impl PushRefusal {
    /// A stable name, for a log line or a test, namespaced like a registry
    /// entry. Port-only vocabulary: Java defines no refusal type here.
    pub fn name(&self) -> &'static str {
        match self {
            Self::CouldNotInsert { .. } => "sorting.push.could_not_insert",
            Self::ZeroMaxStackSize => "sorting.push.zero_max_stack_size",
        }
    }
}

impl std::fmt::Display for PushRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CouldNotInsert {
                first_slot,
                remaining,
            } => write!(
                f,
                "could not insert full stack into slot {first_slot}, remaining: {}x{}",
                remaining.count(),
                remaining.item()
            ),
            Self::ZeroMaxStackSize => f.write_str(self.name()),
        }
    }
}

impl std::error::Error for PushRefusal {}

/// One-slot insert, the port of Java's `inv.insertItem(slot, stack, false)`
/// (`SortingUtils.java:110`; `CombinedItemHandler.java:237-252`).
///
/// The port's [`CombinedItemHandler::insert_item`] instead walks every handler
/// and spills (`combined.rs` module doc): using it here would land a chunk in
/// whichever handler had room, not in the cursor's slot, and the tab-jump
/// arithmetic would be reading a cursor that no longer means anything. So the
/// slot is read, merged into at most `cap` (the entry's `max_stack`, the chunk
/// size Java built at `:105`), and written back; `None` is the empty remainder
/// Java tests with `tempStack.isEmpty()` (`:111`).
///
/// `Some(incoming)` whole when the slot is past the end, holds another item,
/// is already at `cap`, or refuses the write — a handler limit below `cap`
/// included: `CombinedItemHandler` exposes no per-slot limit to ask, so a
/// too-big-for-this-handler stack is refused whole rather than split here.
fn insert_at_slot(
    inv: &mut CombinedItemHandler,
    slot: usize,
    incoming: &Stack,
    cap: u32,
) -> Option<Stack> {
    match inv.get_stack_in_slot(slot).cloned() {
        None => {
            if inv.locate(slot).is_none() {
                return Some(incoming.clone());
            }
            if inv.set_stack_in_slot(slot, Some(incoming.clone())) {
                None
            } else {
                Some(incoming.clone())
            }
        }
        Some(mut held) => {
            let (moved, rest) = held.merge(incoming.clone(), cap);
            if moved == 0 {
                return rest;
            }
            if inv.set_stack_in_slot(slot, Some(held)) {
                rest
            } else {
                Some(incoming.clone())
            }
        }
    }
}

/// Push one entry's amount into `inv`, slot by slot: `pushIntoInv`
/// (`SortingUtils.java:90-134`), the loop `sort` drives entry by entry
/// (`:68-69`).
///
/// ```java
/// while (tempSize > 0) {
///     tempStack.setCount(Math.min(tempSize, tempStack.getMaxStackSize()));
///     slotLimit = inv.getLastIndex(currentSlot.get());
///     for (int i = 0; i < 5; i++) {
///         tempStack = inv.insertItem(currentSlot.getAndIncrement(), tempStack, false);
///         if (tempStack.isEmpty()) break;
///         Log.getLogger().error("Could not insert full stack into slot, remaining:" + tempStack);
///     }
///     requiredSlots.decrementAndGet();
///     creativeTabs.put(creativeTabId, creativeTabs.get(creativeTabId) - 1);
/// }
/// ```
///
/// - `prototype` is the entry's stack (`entry.getKey().getItemStack()`, `:100`):
///   only its item is read; each chunk's count is `min(remaining, entry.max_stack)`.
/// - `current_slot` is Java's `AtomicInteger` cursor: it advances on **every**
///   attempt, successful or not (`getAndIncrement`, `:110`), and it is the
///   value the tab jump at `:131` may move backwards to `slotLimit`.
/// - `required_slots` and `creative_tabs` are the countdowns `calcRequiredSlots`
///   built (`:180-192`, see [`required_slot_total`] / [`slots_per_tab`]): each
///   landed chunk decrements both by one (`:119-120`), saturating at zero
///   instead of going negative the way Java's `int` can. `total_requirement`
///   is the `required_slots` the caller started from (`totalReq`, `:67`), taken
///   as a plain `u32` because nothing here mutates it.
/// - The total slot count of the ratios is `inv.total_slots()`: the caller's
///   `totalSlots` is `inv.getSlots()` (`:66`), so it is read off the handle
///   rather than passed twice.
///
/// The jump (`:123-133`), after every chunk of the entry has landed: when the
/// entry's tab is spent (`creativeTabs[tab] <= 0`) **and** the slots from
/// `slotLimit` to the end could still hold what is required, two `double`
/// ratios decide — `usageFactor = totalSlots / (totalRequirement -
/// requiredSlots)`, how much of the inventory the dumped slots represent, and
/// `theoreticalJumpFactor = (totalSlots - slotLimit) / requiredSlots`, how
/// much empty room jumping would skip per slot still required. If
/// `theoretical <= usage || theoretical > 4`, the cursor jumps to `slotLimit`,
/// the last index of the handler the last chunk started in (`:107`), i.e. the
/// next tab starts after this handler instead of peppering its empty slots.
/// The ratios are `f64` exactly as Java's are `double`, division by zero
/// included (`Infinity`/`NaN` compare false, as in Java).
///
/// On [`PushRefusal::CouldNotInsert`] the chunk's counts are **not**
/// decremented — Java decrements unconditionally after the five attempts
/// (`:119-120`) because it has already written the chunk off — and the cursor
/// is left past the five slots it tried. A part of the chunk an earlier
/// attempt merged into its slot stays there; `remaining` is only what no
/// attempt took, so a caller treating the refusal as fatal rolls the whole
/// sort back, as `sort` does on any exception (`:72-76`).
pub fn push_into(
    current_slot: &mut usize,
    prototype: &Stack,
    entry: &SortEntry,
    inv: &mut CombinedItemHandler,
    required_slots: &mut u32,
    total_requirement: u32,
    creative_tabs: &mut BTreeMap<i32, u32>,
) -> Result<(), PushRefusal> {
    if entry.max_stack == 0 {
        return Err(PushRefusal::ZeroMaxStackSize);
    }
    let total_slots = inv.total_slots() as f64;
    let mut slot_limit = 0usize;
    let mut temp_size = entry.amount;
    while temp_size > 0 {
        let chunk_count = temp_size.min(entry.max_stack);
        temp_size -= chunk_count;
        // chunk_count > 0 here (temp_size > 0 and max_stack > 0), so the
        // "never empty" invariant cannot fire.
        let mut temp = Stack::new(prototype.item().clone(), chunk_count)
            .expect("a chunk built from a positive remainder is never empty");
        slot_limit = inv.get_last_index(*current_slot);
        let first_slot = *current_slot;
        let mut inserted = false;
        for _ in 0..5 {
            let slot = *current_slot;
            *current_slot = current_slot.saturating_add(1);
            match insert_at_slot(inv, slot, &temp, entry.max_stack) {
                None => {
                    inserted = true;
                    break;
                }
                Some(rest) => temp = rest,
            }
        }
        if !inserted {
            return Err(PushRefusal::CouldNotInsert {
                first_slot,
                remaining: temp,
            });
        }
        *required_slots = required_slots.saturating_sub(1);
        let held = creative_tabs.entry(entry.creative_tab).or_insert(0);
        *held = held.saturating_sub(1);
    }

    let tab_spent = creative_tabs
        .get(&entry.creative_tab)
        .copied()
        .unwrap_or(0)
        == 0;
    if tab_spent && (total_slots - slot_limit as f64) >= *required_slots as f64 {
        let dumped_slots = total_requirement as f64 - *required_slots as f64;
        let usage_factor = total_slots / dumped_slots;
        let theoretical_jump_factor =
            (total_slots - slot_limit as f64) / *required_slots as f64;
        if theoretical_jump_factor <= usage_factor || theoretical_jump_factor > 4.0 {
            *current_slot = slot_limit;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(amount: u32, max_stack: u32, tab: i32, item_id: i32, damage: i32) -> SortEntry {
        SortEntry {
            amount,
            max_stack,
            creative_tab: tab,
            item_id,
            damage,
        }
    }

    /// 65 of a 64-stack is two slots: the `ceil` is the whole rule.
    #[test]
    fn a_partial_stack_takes_a_whole_slot() {
        assert_eq!(required_slots(1, 64), Some(1));
        assert_eq!(required_slots(63, 64), Some(1));
        assert_eq!(required_slots(64, 64), Some(1));
        assert_eq!(required_slots(65, 64), Some(2));
        assert_eq!(required_slots(128, 64), Some(2));
        assert_eq!(required_slots(129, 64), Some(3));
    }

    /// A single-item stack (a tool) takes one slot per item.
    #[test]
    fn a_stack_size_of_one_never_groups() {
        assert_eq!(required_slots(1, 1), Some(1));
        assert_eq!(required_slots(7, 1), Some(7));
    }

    /// An amount of `0` takes no slot, and a zero stack size is refused instead
    /// of saturating to `i32::MAX` like Java's narrowing cast.
    #[test]
    fn the_two_edges_are_zero_amount_and_zero_stack_size() {
        assert_eq!(required_slots(0, 64), Some(0));
        assert_eq!(required_slots(5, 0), None);
    }

    /// Duplicates merge their counts; distinct keys stay apart.
    #[test]
    fn grouping_merges_the_same_key_and_keeps_the_others() {
        let merged = group([("oak", 10), ("birch", 5), ("oak", 7)]);
        assert_eq!(merged.get("oak"), Some(&17));
        assert_eq!(merged.get("birch"), Some(&5));
        assert_eq!(merged.len(), 2);
    }

    /// An empty stack adds nothing — Java skips them before the merge (`:51`).
    #[test]
    fn a_zero_count_never_enters_the_map() {
        let merged = group([("oak", 0), ("oak", 3)]);
        assert_eq!(merged.get("oak"), Some(&3));
        let only_empty = group([("oak", 0)]);
        assert!(only_empty.is_empty());
    }

    /// The comparison is tab first: a lower tab wins whatever the item id.
    #[test]
    fn the_creative_tab_is_the_first_key() {
        let a = entry(1, 64, 0, 500, 0);
        let b = entry(1, 64, 1, 1, 0);
        assert_eq!(compare(&a, &b), Ordering::Less);
        assert_eq!(compare(&b, &a), Ordering::Greater);
    }

    /// Inside a tab, the registry id decides.
    #[test]
    fn the_registry_id_is_the_second_key() {
        let a = entry(1, 64, 2, 10, 3);
        let b = entry(1, 64, 2, 11, 0);
        assert_eq!(compare(&a, &b), Ordering::Less);
    }

    /// And only then the damage value — a damaged item sorts after the pristine
    /// one *with the same id*, not before it.
    #[test]
    fn the_damage_value_is_the_last_key() {
        let unused = entry(1, 64, 2, 10, 0);
        let worn = entry(1, 64, 2, 10, 5);
        assert_eq!(compare(&unused, &worn), Ordering::Less);
        assert_eq!(compare(&worn, &unused), Ordering::Greater);
    }

    /// A full sort puts tabs in order, and within a tab ids in order.
    #[test]
    fn the_order_is_tab_then_id_then_damage() {
        let mut entries = [
            entry(1, 64, 3, 1, 0),
            entry(1, 64, 1, 9, 0),
            entry(1, 64, 1, 2, 4),
            entry(1, 64, 1, 2, 1),
            entry(1, 64, 2, 5, 0),
        ];
        sort_order(&mut entries);
        let order: Vec<(i32, i32, i32)> = entries
            .iter()
            .map(|e| (e.creative_tab, e.item_id, e.damage))
            .collect();
        assert_eq!(order, vec![(1, 2, 1), (1, 2, 4), (1, 9, 0), (2, 5, 0), (3, 1, 0)]);
    }

    /// Equal entries keep their input order: the sort is stable, like Java's.
    #[test]
    fn equal_entries_keep_the_order_they_came_in() {
        let mut entries = [entry(1, 64, 1, 1, 0), entry(2, 64, 1, 1, 0), entry(3, 64, 1, 1, 0)];
        sort_order(&mut entries);
        assert_eq!(
            entries.iter().map(|e| e.amount).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    /// The total is the sum of the per-entry slot counts, `ceil` included.
    #[test]
    fn the_total_is_the_sum_of_the_per_entry_slots() {
        let entries = [entry(65, 64, 1, 1, 0), entry(1, 64, 1, 2, 0), entry(3, 16, 2, 3, 0)];
        assert_eq!(required_slot_total(entries), Some(2 + 1 + 1));
    }

    /// An empty warehouse needs no slot at all.
    #[test]
    fn an_empty_map_needs_no_slots() {
        assert_eq!(required_slot_total(std::iter::empty()), Some(0));
        assert_eq!(slots_per_tab(std::iter::empty()), Some(BTreeMap::new()));
    }

    /// The per-tab subtotals are what `pushIntoInv` counts down, so an entry that
    /// lands in two tabs must be counted in both.
    #[test]
    fn the_per_tab_counts_group_only_within_a_tab() {
        let entries = [
            entry(65, 64, 1, 1, 0), // tab 1: two slots
            entry(1, 64, 1, 2, 0),  // tab 1: one more
            entry(64, 64, 2, 3, 0), // tab 2: one
        ];
        let tabs = slots_per_tab(entries);
        let expected: BTreeMap<i32, u32> = [(1, 3), (2, 1)].into_iter().collect();
        assert_eq!(tabs, Some(expected));
    }

    /// One unbounded entry sinks the subtotals rather than under-reporting them.
    #[test]
    fn a_zero_stack_size_sinks_both_totals() {
        let broken = entry(4, 0, 1, 1, 0);
        assert_eq!(required_slot_total([broken]), None);
        assert_eq!(slots_per_tab([broken]), None);
        assert_eq!(required_slot_total([entry(1, 64, 1, 1, 0), broken]), None);
    }

    fn planks() -> crate::inventory::ItemName {
        crate::inventory::ItemName::new("minecraft:oak_planks").expect("a valid name")
    }

    fn stack(count: u32) -> Stack {
        Stack::new(planks(), count).expect("a nonzero stack")
    }

    fn combined<'a>(
        sizes: &[usize],
        limits: &'a crate::inventory::SingleLimit,
    ) -> CombinedItemHandler<'a> {
        CombinedItemHandler::new(
            "test",
            sizes
                .iter()
                .map(|&slots| crate::inventory::Inventory::new(slots, limits))
                .collect(),
        )
    }

    fn counts(inv: &CombinedItemHandler, slots: usize) -> Vec<Option<u32>> {
        (0..slots)
            .map(|slot| inv.get_stack_in_slot(slot).map(Stack::count))
            .collect()
    }

    /// An inventory that holds the entry in one pass: the chunks land in
    /// successive slots (`64 + 64 + 2` for 130 of a 64-stack), both countdowns
    /// reach zero, and the cursor is left just past the last chunk.
    #[test]
    fn an_inventory_that_fits_in_one_pass_is_filled_slot_by_slot() {
        let limits = crate::inventory::SingleLimit(64);
        let mut inv = combined(&[3, 3], &limits);
        let entry = entry(130, 64, 1, 1, 0);
        let mut required = required_slot_total([entry]).expect("a bounded entry");
        let mut tabs = slots_per_tab([entry]).expect("a bounded entry");
        let mut cursor = 0usize;

        let pushed = push_into(
            &mut cursor,
            &stack(1),
            &entry,
            &mut inv,
            &mut required,
            3,
            &mut tabs,
        );

        assert_eq!(pushed, Ok(()));
        assert_eq!(
            counts(&inv, 6),
            vec![Some(64), Some(64), Some(2), None, None, None],
            "one chunk per slot, in cursor order, never spilling a chunk across handlers"
        );
        assert_eq!(cursor, 3, "the cursor advanced once per landed chunk");
        assert_eq!(required, 0, "three chunks counted required_slots down to zero");
        assert_eq!(tabs.get(&1), Some(&0), "and the tab's subtotal with it");
    }

    /// A tab whose last slot is spent is jumped over: once the tab-1 chunk
    /// lands in slot 0 of a 3-slot handler, the ratios (`:123-133`) send the
    /// cursor to that handler's last index (3), leaving its other two slots
    /// empty for the next tab instead of peppering them.
    #[test]
    fn a_spent_tab_is_skipped_by_the_ratio_jump() {
        let limits = crate::inventory::SingleLimit(64);
        let mut inv = combined(&[3, 5], &limits);
        let entry = entry(64, 64, 1, 1, 0);
        // Four slots required in all: this tab's one, and three more behind it.
        let mut required = 4u32;
        let mut tabs: BTreeMap<i32, u32> = [(1, 1), (2, 3)].into_iter().collect();
        let mut cursor = 0usize;

        let pushed = push_into(
            &mut cursor,
            &stack(64),
            &entry,
            &mut inv,
            &mut required,
            4,
            &mut tabs,
        );

        assert_eq!(pushed, Ok(()));
        assert_eq!(
            counts(&inv, 8),
            vec![Some(64), None, None, None, None, None, None, None],
            "only the chunk's own slot was filled; the rest of tab 1's handler is skipped"
        );
        // After the chunk: required 3, tab 1 spent, (8 - 3) >= 3, dumped 1,
        // usage 8/1 = 8, theoretical (8 - 3)/3 = 1.67 <= 8 — so the jump fires.
        assert_eq!(cursor, 3, "the cursor jumped to the last index of the tab's handler");
        assert_eq!(required, 3, "the three slots behind the jump are still required");
        assert_eq!(tabs.get(&1), Some(&0));
        assert_eq!(tabs.get(&2), Some(&3), "the next tab's count is untouched");
    }

    /// An insertion that will not land anywhere is retried five times, once
    /// per successive slot, and then refused naming the first slot tried —
    /// with the chunk's counts un-decremented and nothing placed.
    #[test]
    fn an_insertion_that_fails_five_times_returns_the_faulty_slot() {
        // Handlers that take 8 of an item, handed a 64-chunk (the entry's own
        // max_stack): every slot refuses the write whole, all five times.
        let limits = crate::inventory::SingleLimit(8);
        let mut inv = combined(&[2, 2], &limits);
        let entry = entry(64, 64, 1, 1, 0);
        let mut required = 1u32;
        let mut tabs: BTreeMap<i32, u32> = [(1, 1)].into_iter().collect();
        let mut cursor = 0usize;

        let pushed = push_into(
            &mut cursor,
            &stack(64),
            &entry,
            &mut inv,
            &mut required,
            1,
            &mut tabs,
        );

        assert_eq!(
            pushed,
            Err(PushRefusal::CouldNotInsert {
                first_slot: 0,
                remaining: stack(64),
            }),
            "the refusal names the first slot tried for the chunk and its remainder"
        );
        assert_eq!(cursor, 5, "five attempts advanced the cursor five slots");
        assert_eq!(required, 1, "the failed chunk was not counted down");
        assert_eq!(tabs.get(&1), Some(&1), "nor was its tab");
        assert_eq!(
            counts(&inv, 4),
            vec![None, None, None, None],
            "nothing was placed by parts"
        );
    }
}
