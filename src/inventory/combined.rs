//! Several [`Inventory`] handlers behind one handle: the sum of their slots, the
//! routing from a global slot to its handler and local slot, and the NBT that
//! writes every handler under one compound.
//!
//! Java reference: `api/inventory/api/CombinedItemHandler.java` (376 lines). It wraps
//! `IItemHandlerModifiable[]` (warehouse racks, `TileEntityRack.java:514-554`;
//! a hut plus its racks, `TileEntityColonyBuilding.java:663`) and answers the
//! `IItemHandler` questions against the handler that owns a slot (`:140-321`).
//! The consumer waiting for this class is `SortingUtils.sort`
//! (`core/util/SortingUtils.java:39-84`): it reads every slot, empties them and
//! pushes the merged stacks back through the combined handle.
//!
//! **The handlers are this layer's [`Inventory`], not a new slot model.** Each one
//! carries its own [`SlotLimits`](super::stack::SlotLimits), so a rack that takes
//! 16 and a hut that takes 64 keep their own caps behind the one handle — the same
//! split the Java array of heterogeneous handlers has.
//!
//! **Where the port differs from Java, stated plainly.**
//!
//! - `insert_item`/`extract_item` below are *combined-level* moves: they walk the
//!   handlers in order and give back what did not move. Java's `insertItem`
//!   (`:237-252`) and `extractItem` (`:265-283`) address one slot of one handler
//!   and never spill into the next; the spill is `SortingUtils.pushIntoInv`'s
//!   cursor (`SortingUtils.java:90-134`). The port's insert is that walk written
//!   once, returning the remainder Java returns at `:251`. A per-slot insert with
//!   a `simulate` flag is not ported: [`Inventory`] exposes no per-slot insert and
//!   no accessor for its limits, and `slots.rs` is outside this ticket. The
//!   routing such a call would need is [`CombinedItemHandler::locate`].
//! - `getSlotLimit` (`:286-302`) and `isItemValid` (`:305-321`) are not ported for
//!   the same reason: a limit here is per *item* and lives behind `Inventory`'s
//!   private field, so neither question can be answered per slot from outside.
//! - `equals`/`hashCode` (`:341-375`) compare handler *identity* in Java. An
//!   `Inventory` here is a working copy, not a reference, so there is no identity
//!   to compare.
//!
//! **The per-handler NBT is the port's own codec.** Java asks each handler for its
//! own `serializeNBT` (`:86-90`); `Inventory` has none, so one handler compound
//! here is `{"Slots": […]}`, one positional compound per slot — `{item, count}` for
//! a held stack, `{}` for an empty slot, the shape `network::common` already uses
//! for a stack field. The three combined-level keys are Java's exactly (`:27-29`).

use mod_api::{Compound, Tag};

use crate::inventory::{
    Inventory,
    stack::{ItemName, Stack},
};

/// `NBT_KEY_HANDLERS` (`CombinedItemHandler.java:27`): the handler compounds.
pub const NBT_KEY_HANDLERS: &str = "Handlers";
/// `NBT_KEY_HANDLERS_INDEXLIST` (`CombinedItemHandler.java:28`): which handler each
/// compound in [`NBT_KEY_HANDLERS`] belongs to.
pub const NBT_KEY_HANDLERS_INDEXLIST: &str = "Index";
/// `NBT_KEY_NAME` (`CombinedItemHandler.java:29`): the custom name.
pub const NBT_KEY_NAME: &str = "Name";

/// The one key of a handler compound: its slots, positionally (module doc).
const HANDLER_KEY_SLOTS: &str = "Slots";
/// The item key of one slot compound (module doc).
const SLOT_KEY_ITEM: &str = "item";
/// The count key of one slot compound (module doc).
const SLOT_KEY_COUNT: &str = "count";

/// Why a compound cannot be read back as a combined handler.
///
/// Each variant is a value, not a panic: every one is reachable from a tag an old
/// save or a hand edit can produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum CombinedNbtRefusal {
    /// The tag handed in is not a compound.
    NotACompound,
    /// `Handlers` is present but is not a list.
    HandlersNotAList,
    /// `Index` is present but is not a list.
    IndexNotAList,
    /// One `Index` entry is not an `Int` (`:90` writes `IntTag`s).
    IndexEntryNotAnInt,
    /// An `Index` entry names no handler of this combined (`:119` indexes by it).
    IndexOutOfBounds,
    /// `Name` is present but is not a string.
    NameNotAString,
    /// One handler compound is not this port's codec (module doc): not a compound,
    /// its `Slots` missing or not a list of this handler's length, or a slot that
    /// is neither `{}` nor a parseable `{item, count}` with a positive count.
    HandlerMalformed,
    /// A decoded stack is over the target handler's limit for its item, so it
    /// refused the slot on the way back in.
    StackOverLimit,
}

impl CombinedNbtRefusal {
    /// A stable name, for a log line or a test. Port-only: Java's
    /// `CombinedItemHandler.java` (`:1-376`) defines no refusal type and no such
    /// name function, so there is no Java line to cite for it — the names are
    /// this port's own vocabulary, like `Refusal::name` in the parent module.
    pub fn name(self) -> &'static str {
        match self {
            Self::NotACompound => "combined_nbt.not_a_compound",
            Self::HandlersNotAList => "combined_nbt.handlers_not_a_list",
            Self::IndexNotAList => "combined_nbt.index_not_a_list",
            Self::IndexEntryNotAnInt => "combined_nbt.index_entry_not_an_int",
            Self::IndexOutOfBounds => "combined_nbt.index_out_of_bounds",
            Self::NameNotAString => "combined_nbt.name_not_a_string",
            Self::HandlerMalformed => "combined_nbt.handler_malformed",
            Self::StackOverLimit => "combined_nbt.stack_over_limit",
        }
    }
}

impl std::fmt::Display for CombinedNbtRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for CombinedNbtRefusal {}

/// Several handlers behind one handle (`CombinedItemHandler.java:23`).
pub struct CombinedItemHandler<'a> {
    handlers: Vec<Inventory<'a>>,
    /// `defaultName` (`:34`), shown when no custom name is set (`:338`).
    default_name: String,
    /// `customName` (`:37`); `""` is "none" here as in Java after `setName` (`:331`).
    custom_name: String,
    /// `totalSlots` (`:42`), summed off the handlers at construction (`:54-60`).
    /// The handler list never changes after it, so the sum cannot go stale.
    total_slots: usize,
}

impl<'a> CombinedItemHandler<'a> {
    /// A combined handle over `handlers`, named `default_name`
    /// (`CombinedItemHandler.java:50-61`). Java skips `null` handlers in the sum
    /// (`:56-59`); a `Vec<Inventory>` has no nulls to skip.
    pub fn new(default_name: &str, handlers: Vec<Inventory<'a>>) -> Self {
        let total_slots = handlers.iter().map(Inventory::len).sum();
        Self {
            handlers,
            default_name: default_name.to_string(),
            custom_name: String::new(),
            total_slots,
        }
    }

    /// A combined handle with a preset custom name
    /// (`CombinedItemHandler.java:70-74`).
    pub fn with_custom_name(
        default_name: &str,
        custom_name: &str,
        handlers: Vec<Inventory<'a>>,
    ) -> Self {
        let mut combined = Self::new(default_name, handlers);
        combined.custom_name = custom_name.to_string();
        combined
    }

    /// The handlers behind this handle (`CombinedItemHandler.java:323-326`).
    ///
    /// Java clones the array because a Java array is mutable through any alias;
    /// a Rust slice is read-only, so handing out the slice is the same promise
    /// without the copy.
    pub fn handlers(&self) -> &[Inventory<'a>] {
        &self.handlers
    }

    /// The total number of slots across every handler
    /// (`CombinedItemHandler.java:185-188`, the field summed at `:54-60`).
    pub fn total_slots(&self) -> usize {
        self.total_slots
    }

    /// Which handler owns global `slot`, and the slot inside it: the handler
    /// index and the local slot (`CombinedItemHandler.java:214-219` — the same
    /// `activeSlot < handler.getSlots()` walk at `:146-152`, `:243-248` and
    /// `:310-316`). `None` past the last slot of the last handler, where every
    /// Java loop above simply runs out of handlers.
    pub fn locate(&self, slot: usize) -> Option<(usize, usize)> {
        let mut active_slot = slot;
        for (index, handler) in self.handlers.iter().enumerate() {
            if active_slot < handler.len() {
                return Some((index, active_slot));
            }
            active_slot -= handler.len();
        }
        None
    }

    /// The end of the handler holding `slot`: every slot up to and including that
    /// handler's last (`CombinedItemHandler.java:162-177`). `0` past the end
    /// (`:176`), which is also what a first handler of zero slots would answer —
    /// Java's quirk, kept. `SortingUtils` jumps its cursor to this value
    /// (`SortingUtils.java:133`).
    pub fn get_last_index(&self, slot: usize) -> usize {
        let mut start = 0;
        for handler in &self.handlers {
            let end = start + handler.len();
            if slot < end {
                return end;
            }
            start = end;
        }
        0
    }

    /// The stack in global `slot`, or `None` for an empty slot — and for a slot
    /// past the end, where Java returns `ItemStack.EMPTY`
    /// (`CombinedItemHandler.java:208-223`, `:222`).
    pub fn get_stack_in_slot(&self, slot: usize) -> Option<&Stack> {
        let (handler, local) = self.locate(slot)?;
        self.handlers[handler].slot(local)
    }

    /// Put `stack` in global `slot`, or empty it with `None`
    /// (`CombinedItemHandler.java:140-154`). `false` past the end — where Java's
    /// loop falls off the end and does nothing (`:152-153`) — and when the owning
    /// handler refuses the stack (over its item's limit), the refusal
    /// [`Inventory::set_slot`] already answers.
    pub fn set_stack_in_slot(&mut self, slot: usize, stack: Option<Stack>) -> bool {
        let Some((handler, local)) = self.locate(slot) else {
            return false;
        };
        self.handlers[handler].set_slot(local, stack)
    }

    /// Store as much of `stack` as fits, handler after handler, and give back
    /// what did not fit (the remainder contract of
    /// `CombinedItemHandler.java:237-252`: the stack that was not inserted, the
    /// whole of it when nothing took any, `:251`).
    ///
    /// `None` means every item landed. A refusal from one handler — full, or its
    /// limits do not know the item — moves the remainder on to the next handler
    /// instead of stopping. See the module doc for how this differs from Java's
    /// one-slot `insertItem`.
    pub fn insert_item(&mut self, stack: &Stack) -> Option<Stack> {
        let mut remainder = Some(stack.clone());
        for handler in &mut self.handlers {
            let Some(incoming) = remainder.take() else {
                break;
            };
            remainder = match handler.insert(&incoming) {
                Ok(moved) => incoming.split(moved).1,
                Err(_) => Some(incoming),
            };
        }
        remainder
    }

    /// Take up to `amount` of `item`, handler after handler, and give back what
    /// came out — fewer than `amount` when the handlers hold fewer, `None` when
    /// they hold none, and `None` for an `amount` of zero.
    ///
    /// The combined form of Java's `extractItem`
    /// (`CombinedItemHandler.java:265-283`), which addresses one slot: here the
    /// amount is spent across the handlers in order, front to back inside each,
    /// as [`Inventory::extract`] already spends it inside one handler (module doc).
    pub fn extract_item(&mut self, item: &ItemName, amount: u32) -> Option<Stack> {
        if amount == 0 {
            return None;
        }
        let mut remaining = amount;
        let mut taken = 0u32;
        for handler in &mut self.handlers {
            if remaining == 0 {
                break;
            }
            if let Ok(part) = handler.extract(item, remaining) {
                taken += part.count();
                remaining -= part.count();
            }
            // `ItemAbsent` here only means "not in this handler": the next one
            // may still hold some. `EmptyQuantity` cannot occur, `remaining > 0`.
        }
        if taken == 0 {
            return None;
        }
        Stack::new(item.clone(), taken).ok()
    }

    /// Set the custom name; `None` clears it (`CombinedItemHandler.java:329-332`,
    /// where `null` becomes `""` at `:331`).
    pub fn set_name(&mut self, name: Option<&str>) {
        self.custom_name = name.unwrap_or_default().to_string();
    }

    /// The name shown when no custom name is set (`CombinedItemHandler.java:34`,
    /// used at `:338`).
    pub fn default_name(&self) -> &str {
        &self.default_name
    }

    /// The custom name, `""` for none (`CombinedItemHandler.java:37`).
    pub fn custom_name(&self) -> &str {
        &self.custom_name
    }

    /// The display name: the custom name when there is one, else the default
    /// (`CombinedItemHandler.java:336-339`, `:338`).
    pub fn name(&self) -> &str {
        if self.custom_name.is_empty() {
            &self.default_name
        } else {
            &self.custom_name
        }
    }

    /// Every handler and the index it was written under, plus the custom name,
    /// as the compound `serializeNBT` writes (`CombinedItemHandler.java:77-105`):
    /// `Handlers` and `Index` always (`:96-97`), `Name` whenever the custom name
    /// is not `null` (`:99-102`) — which, `set_name` mapping `None` to `""`
    /// (`:331`) and the field starting empty (`:37`), is always.
    ///
    /// Java writes only handlers that are `INBTSerializable` and records their
    /// real indices (`:86-91`); here every [`Inventory`] has the codec in the
    /// module doc, so every index from `0` is written.
    pub fn serialize_nbt(&self) -> Tag {
        let mut handler_list = Vec::with_capacity(self.handlers.len());
        let mut index_list = Vec::with_capacity(self.handlers.len());
        for (index, handler) in self.handlers.iter().enumerate() {
            handler_list.push(handler_tag(handler));
            index_list.push(Tag::Int(i32::try_from(index).unwrap_or(i32::MAX)));
        }
        let mut compound = Compound::new();
        compound.insert(NBT_KEY_HANDLERS.into(), Tag::List(handler_list));
        compound.insert(NBT_KEY_HANDLERS_INDEXLIST.into(), Tag::List(index_list));
        compound.insert(
            NBT_KEY_NAME.into(),
            Tag::String(self.custom_name.as_str().into()),
        );
        Tag::Compound(compound)
    }

    /// Read back what [`Self::serialize_nbt`] wrote
    /// (`CombinedItemHandler.java:109-129`).
    ///
    /// Java restores the handlers only when the saved list is the *full* set —
    /// `handlerList.size() == handlers.length` (`:114`) — routing each compound
    /// through `Index` to its handler (`:119`); a save with any handler missing
    /// restores none of them, but the name is still read (`:128`, absent name →
    /// `""` via `setName(null)`). Both rules are kept. The port validates the
    /// indices and handler shapes before it writes anything, where Java
    /// interleaves the writes with the reads (`:116-125`); a decoded stack over
    /// its handler's limit is only discovered by [`Inventory::set_slot`] at
    /// write time, so every handler is snapshotted before the first write and
    /// a refusal restores all of them — and never reaches the name read below:
    /// on a refusal nothing here has moved, handlers or name.
    pub fn deserialize_nbt(&mut self, tag: &Tag) -> Result<(), CombinedNbtRefusal> {
        if !matches!(tag, Tag::Compound(_)) {
            return Err(CombinedNbtRefusal::NotACompound);
        }

        let handler_list = match tag.get(NBT_KEY_HANDLERS) {
            Some(Tag::List(list)) => list.clone(),
            Some(_) => return Err(CombinedNbtRefusal::HandlersNotAList),
            None => Vec::new(),
        };
        let index_list = match tag.get(NBT_KEY_HANDLERS_INDEXLIST) {
            Some(Tag::List(list)) => list.clone(),
            Some(_) => return Err(CombinedNbtRefusal::IndexNotAList),
            None => Vec::new(),
        };
        let name = match tag.get(NBT_KEY_NAME) {
            Some(Tag::String(value)) => Some(value.to_string_lossy()),
            Some(_) => return Err(CombinedNbtRefusal::NameNotAString),
            None => None,
        };

        // `:114`: only a full set of handlers is restored.
        if handler_list.len() == self.handlers.len() {
            let mut decoded: Vec<(usize, Vec<Option<Stack>>)> =
                Vec::with_capacity(handler_list.len());
            for (position, handler_tag) in handler_list.iter().enumerate() {
                let target = match index_list.get(position) {
                    Some(Tag::Int(value)) => {
                        usize::try_from(*value).map_err(|_| CombinedNbtRefusal::IndexOutOfBounds)?
                    }
                    Some(_) => return Err(CombinedNbtRefusal::IndexEntryNotAnInt),
                    None => return Err(CombinedNbtRefusal::IndexOutOfBounds),
                };
                if target >= self.handlers.len() {
                    return Err(CombinedNbtRefusal::IndexOutOfBounds);
                }
                let slots = slots_of_handler(handler_tag, self.handlers[target].len())?;
                decoded.push((target, slots));
            }
            // Every compound decoded: snapshot every handler before writing
            // any, so a refusal on a later handler (over its limit — checked
            // only by `set_slot` at write time) restores the earlier ones too.
            let snapshots: Vec<Vec<Option<Stack>>> = self
                .handlers
                .iter()
                .map(|handler| handler.slots().to_vec())
                .collect();
            for (target, slots) in decoded {
                let applied = {
                    let handler = &mut self.handlers[target];
                    let _ = handler.clear();
                    let mut applied = true;
                    for (slot, stack) in slots.into_iter().enumerate() {
                        if !handler.set_slot(slot, stack) {
                            applied = false;
                            break;
                        }
                    }
                    applied
                };
                if !applied {
                    for (handler, snapshot) in self.handlers.iter_mut().zip(snapshots) {
                        let _ = handler.clear();
                        for (slot, stack) in snapshot.into_iter().enumerate() {
                            let _ = handler.set_slot(slot, stack);
                        }
                    }
                    return Err(CombinedNbtRefusal::StackOverLimit);
                }
            }
        }

        // `:128`: the name is read even when no handler was restored.
        self.set_name(name.as_deref());
        Ok(())
    }
}

/// One handler as its compound: `{"Slots": […]}` positionally (module doc).
/// Java asks the handler itself (`CombinedItemHandler.java:88-89`); `Inventory`
/// has no codec of its own, so this is the one written here.
fn handler_tag(handler: &Inventory<'_>) -> Tag {
    let slots = handler
        .slots()
        .iter()
        .map(|slot| match slot {
            Some(stack) => Tag::Compound(Compound::from([
                (
                    SLOT_KEY_ITEM.into(),
                    Tag::String(stack.item().as_str().into()),
                ),
                (
                    SLOT_KEY_COUNT.into(),
                    Tag::Int(i32::try_from(stack.count()).unwrap_or(i32::MAX)),
                ),
            ])),
            // An empty slot is an empty compound, as `ItemStack.save` saves air.
            None => Tag::Compound(Compound::new()),
        })
        .collect();
    Tag::Compound(Compound::from([(
        HANDLER_KEY_SLOTS.into(),
        Tag::List(slots),
    )]))
}

/// The slots of one handler compound, exactly `expected` of them (module doc):
/// `{}` is an empty slot; anything else must be a whole `{item, count}`.
fn slots_of_handler(tag: &Tag, expected: usize) -> Result<Vec<Option<Stack>>, CombinedNbtRefusal> {
    if !matches!(tag, Tag::Compound(_)) {
        return Err(CombinedNbtRefusal::HandlerMalformed);
    }
    let list = match tag.get(HANDLER_KEY_SLOTS) {
        Some(Tag::List(list)) => list,
        _ => return Err(CombinedNbtRefusal::HandlerMalformed),
    };
    if list.len() != expected {
        return Err(CombinedNbtRefusal::HandlerMalformed);
    }
    let mut slots = Vec::with_capacity(list.len());
    for slot in list {
        let record = match slot {
            Tag::Compound(record) => record,
            _ => return Err(CombinedNbtRefusal::HandlerMalformed),
        };
        let _ = record;
        match (slot.get(SLOT_KEY_ITEM), slot.get(SLOT_KEY_COUNT)) {
            (None, None) => slots.push(None),
            (Some(Tag::String(item)), Some(Tag::Int(count))) if *count > 0 => {
                let item = ItemName::new(&item.to_string_lossy())
                    .ok_or(CombinedNbtRefusal::HandlerMalformed)?;
                let count =
                    u32::try_from(*count).map_err(|_| CombinedNbtRefusal::HandlerMalformed)?;
                slots.push(Some(
                    Stack::new(item, count).map_err(|_| CombinedNbtRefusal::HandlerMalformed)?,
                ));
            }
            _ => return Err(CombinedNbtRefusal::HandlerMalformed),
        }
    }
    Ok(slots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::stack::SingleLimit;

    fn planks() -> ItemName {
        ItemName::new("minecraft:oak_planks").expect("a valid name")
    }

    fn stone() -> ItemName {
        ItemName::new("minecraft:stone").expect("a valid name")
    }

    fn stack(item: ItemName, count: u32) -> Stack {
        Stack::new(item, count).expect("a nonzero count is a stack")
    }

    /// Two handlers of different sizes, 2 and 3 slots, under one limit object.
    fn two_handlers<'a>(limits: &'a SingleLimit) -> CombinedItemHandler<'a> {
        CombinedItemHandler::new(
            "warehouse",
            vec![Inventory::new(2, limits), Inventory::new(3, limits)],
        )
    }

    #[test]
    fn the_slots_sum_and_route_across_two_handlers_of_different_sizes() {
        let limits = SingleLimit(4);
        let combined = two_handlers(&limits);

        assert_eq!(combined.total_slots(), 5, "2 + 3");
        assert_eq!(combined.handlers()[0].len(), 2);
        assert_eq!(combined.handlers()[1].len(), 3);

        assert_eq!(combined.locate(0), Some((0, 0)));
        assert_eq!(combined.locate(1), Some((0, 1)));
        assert_eq!(
            combined.locate(2),
            Some((1, 0)),
            "the boundary is the second handler"
        );
        assert_eq!(combined.locate(4), Some((1, 2)));

        // `getLastIndex` (`CombinedItemHandler.java:162-177`): end of owning handler.
        assert_eq!(combined.get_last_index(0), 2);
        assert_eq!(combined.get_last_index(1), 2);
        assert_eq!(combined.get_last_index(2), 5);
        assert_eq!(
            combined.get_last_index(5),
            0,
            "past the end answers 0 (`:176`)"
        );
    }

    #[test]
    fn a_slot_past_the_end_reads_empty_and_refuses_the_write() {
        let limits = SingleLimit(4);
        let mut combined = two_handlers(&limits);

        assert_eq!(combined.locate(5), None);
        assert_eq!(
            combined.get_stack_in_slot(5),
            None,
            "Java's `ItemStack.EMPTY` (`:222`)"
        );
        assert_eq!(combined.get_stack_in_slot(999), None);
        assert!(!combined.set_stack_in_slot(5, Some(stack(planks(), 1))));

        // Inside the bounds the write lands where `locate` said it would.
        assert!(combined.set_stack_in_slot(2, Some(stack(planks(), 3))));
        assert_eq!(combined.get_stack_in_slot(2), Some(&stack(planks(), 3)));
        assert_eq!(
            combined.get_stack_in_slot(0),
            None,
            "the refused write moved nothing"
        );
    }

    #[test]
    fn insert_item_overflows_the_first_handler_into_the_second() {
        let limits = SingleLimit(4);
        let mut combined = two_handlers(&limits);

        // The first handler holds 2 slots of 4: 8 fit, the other 2 continue
        // into the second handler's first slot.
        assert_eq!(combined.insert_item(&stack(planks(), 10)), None);
        assert_eq!(combined.get_stack_in_slot(0), Some(&stack(planks(), 4)));
        assert_eq!(combined.get_stack_in_slot(1), Some(&stack(planks(), 4)));
        assert_eq!(combined.get_stack_in_slot(2), Some(&stack(planks(), 2)));
        assert_eq!(combined.get_stack_in_slot(3), None);
    }

    #[test]
    fn insert_item_returns_the_rest_that_fits_nowhere() {
        let limits = SingleLimit(4);
        let mut combined = two_handlers(&limits);

        // 5 slots of 4 take 20 of 100; the other 80 come back (`:251`).
        assert_eq!(
            combined.insert_item(&stack(planks(), 100)),
            Some(stack(planks(), 80))
        );
        assert_eq!(combined.get_stack_in_slot(0), Some(&stack(planks(), 4)));
        assert_eq!(combined.get_stack_in_slot(4), Some(&stack(planks(), 4)));
    }

    #[test]
    fn extract_item_spends_the_amount_across_both_handlers() {
        let limits = SingleLimit(4);
        let mut combined = two_handlers(&limits);
        assert!(combined.set_stack_in_slot(0, Some(stack(planks(), 4))));
        assert!(combined.set_stack_in_slot(2, Some(stack(planks(), 4))));

        assert_eq!(
            combined.extract_item(&planks(), 0),
            None,
            "zero takes nothing"
        );
        assert_eq!(
            combined.extract_item(&planks(), 6),
            Some(stack(planks(), 6))
        );
        assert_eq!(
            combined.get_stack_in_slot(0),
            None,
            "the first handler paid first"
        );
        assert_eq!(combined.get_stack_in_slot(2), Some(&stack(planks(), 2)));

        assert_eq!(
            combined.extract_item(&planks(), 99),
            Some(stack(planks(), 2)),
            "more asked than held is what is there, no more"
        );
        assert_eq!(
            combined.extract_item(&stone(), 1),
            None,
            "none held anywhere"
        );
    }

    #[test]
    fn the_name_is_the_custom_one_until_it_is_cleared_back_to_the_default() {
        let limits = SingleLimit(4);
        let mut combined = CombinedItemHandler::with_custom_name(
            "warehouse",
            "Rack 1",
            vec![Inventory::new(1, &limits)],
        );
        assert_eq!(
            combined.name(),
            "Rack 1",
            "the preset custom name (`:70-74`)"
        );
        assert_eq!(combined.default_name(), "warehouse");

        combined.set_name(Some("Rack 2"));
        assert_eq!(combined.name(), "Rack 2");
        assert_eq!(combined.custom_name(), "Rack 2");

        combined.set_name(None); // `:331`: null becomes ""
        assert_eq!(combined.custom_name(), "");
        assert_eq!(
            combined.name(),
            "warehouse",
            "the default shows again (`:338`)"
        );
    }

    #[test]
    fn an_nbt_round_trip_restores_both_handlers_the_index_and_the_name() {
        assert_eq!(NBT_KEY_HANDLERS, "Handlers", "CombinedItemHandler.java:27");
        assert_eq!(
            NBT_KEY_HANDLERS_INDEXLIST, "Index",
            "CombinedItemHandler.java:28"
        );
        assert_eq!(NBT_KEY_NAME, "Name", "CombinedItemHandler.java:29");

        let limits = SingleLimit(64);
        let mut combined = CombinedItemHandler::with_custom_name(
            "warehouse",
            "Rack 1",
            vec![Inventory::new(2, &limits), Inventory::new(3, &limits)],
        );
        assert!(combined.set_stack_in_slot(1, Some(stack(planks(), 7))));
        assert!(combined.set_stack_in_slot(3, Some(stack(stone(), 12))));

        let tag = combined.serialize_nbt();
        assert_eq!(
            tag.get(NBT_KEY_HANDLERS_INDEXLIST),
            Some(&Tag::List(vec![Tag::Int(0), Tag::Int(1)]))
        );
        assert_eq!(tag.get(NBT_KEY_NAME), Some(&Tag::String("Rack 1".into())));
        let Tag::List(handlers) = tag.get(NBT_KEY_HANDLERS).expect("a Handlers list") else {
            panic!("Handlers is a list");
        };
        assert_eq!(handlers.len(), 2);

        let mut restored = two_handlers(&limits);
        assert_eq!(restored.deserialize_nbt(&tag), Ok(()));
        assert_eq!(restored.name(), "Rack 1");
        assert_eq!(restored.get_stack_in_slot(0), None);
        assert_eq!(restored.get_stack_in_slot(1), Some(&stack(planks(), 7)));
        assert_eq!(restored.get_stack_in_slot(3), Some(&stack(stone(), 12)));
        assert_eq!(
            restored.serialize_nbt(),
            tag,
            "a restored combined writes the same tag"
        );
    }

    #[test]
    fn deserialize_restores_no_handler_when_the_saved_list_is_not_the_full_set() {
        let limits = SingleLimit(64);
        let mut combined = two_handlers(&limits);
        assert!(combined.set_stack_in_slot(0, Some(stack(planks(), 5))));

        // One handler saved for two: Java's `:114` restores none of them…
        let mut compound = Compound::new();
        compound.insert(
            NBT_KEY_HANDLERS.into(),
            Tag::List(vec![Tag::Compound(Compound::new())]),
        );
        compound.insert(
            NBT_KEY_HANDLERS_INDEXLIST.into(),
            Tag::List(vec![Tag::Int(0)]),
        );
        compound.insert(NBT_KEY_NAME.into(), Tag::String("Solo".into()));

        assert_eq!(combined.deserialize_nbt(&Tag::Compound(compound)), Ok(()));
        assert_eq!(
            combined.get_stack_in_slot(0),
            Some(&stack(planks(), 5)),
            "the partial save left every handler untouched"
        );
        // …but the name is still read (`:128`).
        assert_eq!(combined.name(), "Solo");
    }

    #[test]
    fn deserialize_without_a_name_clears_the_custom_name() {
        let limits = SingleLimit(64);
        let mut combined = two_handlers(&limits);
        combined.set_name(Some("Old"));

        let mut compound = Compound::new();
        compound.insert(NBT_KEY_HANDLERS.into(), Tag::List(Vec::new()));
        compound.insert(NBT_KEY_HANDLERS_INDEXLIST.into(), Tag::List(Vec::new()));

        assert_eq!(combined.deserialize_nbt(&Tag::Compound(compound)), Ok(()));
        assert_eq!(
            combined.custom_name(),
            "",
            "`setName(null)` (`:128`, `:331`)"
        );
        assert_eq!(combined.name(), "warehouse");
    }

    #[test]
    fn deserialize_over_the_second_handlers_limit_moves_nothing_at_all() {
        // A save written under a generous limit: the first handler's stack (3)
        // fits the target's limit of 4, the second handler's (10) does not.
        let generous = SingleLimit(64);
        let mut saved = CombinedItemHandler::with_custom_name(
            "warehouse",
            "Saved",
            vec![Inventory::new(2, &generous), Inventory::new(3, &generous)],
        );
        assert!(saved.set_stack_in_slot(0, Some(stack(planks(), 3))));
        assert!(saved.set_stack_in_slot(2, Some(stack(planks(), 10))));
        let tag = saved.serialize_nbt();

        let strict = SingleLimit(4);
        let mut combined = CombinedItemHandler::with_custom_name(
            "warehouse",
            "Keep me",
            vec![Inventory::new(2, &strict), Inventory::new(3, &strict)],
        );
        assert!(combined.set_stack_in_slot(0, Some(stack(planks(), 2))));
        assert!(combined.set_stack_in_slot(2, Some(stack(stone(), 1))));
        let before = combined.serialize_nbt();

        assert_eq!(
            combined.deserialize_nbt(&tag),
            Err(CombinedNbtRefusal::StackOverLimit)
        );
        // Only a rollback of every handler keeps the sentinels: a
        // handler-by-handler write would already have replaced the first
        // handler's 2 planks with the saved 3 before refusing the second.
        assert_eq!(combined.get_stack_in_slot(0), Some(&stack(planks(), 2)));
        assert_eq!(combined.get_stack_in_slot(2), Some(&stack(stone(), 1)));
        assert_eq!(
            combined.name(),
            "Keep me",
            "the name is not read on a refusal"
        );
        assert_eq!(combined.serialize_nbt(), before);
    }
}
