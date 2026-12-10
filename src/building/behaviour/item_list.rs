//! What a hut's item lists **contain**: which stacks are allowed in, or kept
//! out of, the lists its modules carry.
//!
//! Java reference: `core/colony/buildings/modules/ItemListModule.java` (162
//! lines) behind `api/colony/buildings/modules/IItemListModule.java`, and the
//! five producers that build one
//! (`core/colony/buildings/modules/BuildingModules.java:73-103`). The module
//! catalogue already carries the five keys (`modules.rs:171-177`); this file
//! is the content those keys pointed at and the layer above did not have —
//! `isItemInList` was a caller-supplied fact because nothing held the list
//! (`src/ai_work_04/facts.rs:185`).
//!
//! | Java | Here |
//! | --- | --- |
//! | `addItem` (`:98-105`) | [`ItemList::add`] |
//! | `isItemInList` (`:108-111`) | [`ItemList::is_item_in_list`] |
//! | `removeItem` (`:114-120`) | [`ItemList::remove`] |
//! | `getList` (`:123-126`) | [`ItemList::items`] |
//! | `clearItems` (`:135-139`) | [`ItemList::clear_items`] |
//! | `resetToDefaults` (`:142-145`) | [`ItemList::reset_to_defaults`] |
//! | `serializeNBT` (`:85-96`) / `deserializeNBT` (`:67-82`) | [`ItemList::to_compound`] / [`ItemList::restore`] |
//! | `serializeToView` (`:148-155`) | MANQUANT §3 below |
//!
//! **The list is ordered, and Java proves it twice.** `addItem` appends to
//! the existing list (`:100-104`, builder over `addAll(itemsAllowed)` then
//! `add(item)`), and `deserializeNBT` keeps the file's order (`:75-81`). A
//! `Vec` read in order is the same rule.
//!
//! **The one rule here that is this port's own** is the duplicate: Java's
//! `addItem` skips an item the list already holds and says nothing (`:100`).
//! The port refuses it by name instead ([`Refusal::Duplicate`]), the same
//! choice the rest of `behaviour` makes — a refusal a caller can log, never
//! a silent no-op. Removing an item the list does not hold is refused the
//! same way; Java's `ArrayList.remove` answers `false` there (`:117`).
//!
//! **The five lists, as Java builds them** (`BuildingModules.java:73-103`):
//! only the fuel list carries defaults — coal and charcoal, one each (`:74`).
//! The compostable, sapling, ore and flower lists are built with no default
//! at all (`:81`, `:92`, `:97`, `:102`): they start empty and a player fills
//! them. Their contents across a game are the player's, not a table to copy.
//!
//! # MANQUANT
//!
//! 1. **There is no stack here, and only one count.** Java's `ItemStorage`
//!    holds a stack (`:24`) and a separate amount (`:39`, read by
//!    `getAmount()` at `:204`); `serializeNBT` writes `getItemStack()`
//!    (`:88-93`, `ItemListModule.java:194` for the getter) and the reader
//!    rebuilds the amount from that stack's own size (the one-argument
//!    constructor, `ItemStorage.java:117`). The port's `ItemStorage`
//!    (`src/crafting_api/storage.rs:59`) is an `ItemId` plus one amount, so
//!    [`ItemList::to_compound`] writes that amount as the entry's `Count`
//!    and reads it back as the amount. For the lists Java actually builds —
//!    entries arrive as `new ItemStorage(stack)`
//!    (`AssignFilterableItemMessage.java:62`) — the two numbers are one
//!    there too, so nothing a real save holds is lost; a storage whose
//!    amount was set apart from its stack (`setAmount`, `:214-217` in the
//!    same file) is the case this port cannot spell.
//! 2. **Components are text, not structure.** `ItemStack.save` writes the
//!    stack's components beside its id; the port's `ItemId` carries an SNBT
//!    suffix as text (`src/crafting/ingredient.rs:57`), which lands inside
//!    the entry's `id` string. A compound written by Java whose entries
//!    carry components reads here with those components dropped — the port
//!    has structured components only on `network::common::ItemStack`, which
//!    is not the type a list holds. The comparison flags are lost on a save
//!    exactly as Java loses them: the write carries the stack alone
//!    (`:88-93`) and the reader builds with both flags false (`:117`).
//! 3. **`serializeToView` is not ported.** Java writes the size and each
//!    stack to a `FriendlyByteBuf` (`:148-155`); this crate's convention is
//!    a `Compound` (the same choice `colony_buildings` states for buffers),
//!    and [`ItemList::to_compound`] carries the same entries in the same
//!    order. A client view is another layer's ticket.
//! 4. **No `markDirty`.** Java marks the building dirty on `addItem`,
//!    `removeItem` and `clearItems` (and, notably, not on
//!    `resetToDefaults`). An `ItemList` here is a pure value with no
//!    building behind it, so there is nothing to dirty: a caller saves
//!    through [`ItemList::to_compound`] when it wants the write.

use mod_api::{Compound, Tag};

use crate::crafting::ItemId;
use crate::crafting_api::ItemStorage;

/// `TAG_ITEMLIST` (`ItemListModule.java:27`): the key `serializeNBT` puts
/// the list under (`:94`) and `deserializeNBT` reads it back from (`:75`).
/// The exact string, not a port spelling of it.
pub const TAG_ITEMLIST: &str = "itemList";

/// The fuel list's id, `FUEL_LIST`
/// (`api/util/constant/BuildingConstants.java:78`), handed to the
/// constructor at `BuildingModules.java:74`.
pub const FUEL_LIST: &str = "fuel";
/// The compostable list's id, `COMPOSTABLE_LIST`
/// (`EntityAIWorkComposter.java:79`), at `BuildingModules.java:81`.
pub const COMPOSTABLE_LIST: &str = "compostables";
/// The sapling list's id, `SAPLINGS_LIST`
/// (`EntityAIWorkLumberjack.java:86`), at `BuildingModules.java:92`.
pub const SAPLINGS_LIST: &str = "saplings";
/// The ore list's id, `ORE_LIST` (`EntityAIWorkSmelter.java:59`), at
/// `BuildingModules.java:97`.
pub const ORE_LIST: &str = "ores";
/// The flower list's id, `BUILDING_FLOWER_LIST`
/// (`api/util/constant/BuildingConstants.java:73`), at
/// `BuildingModules.java:102`.
pub const BUILDING_FLOWER_LIST: &str = "flowers";

/// `ItemStack.save`'s registry-name key, inside one saved entry — the same
/// spelling `colony_buildings::expedition_log::stack_tag` writes
/// (`expedition_log.rs:828`).
const KEY_ID: &str = "id";
/// `ItemStack.save`'s count key, inside one saved entry. Written as an
/// `Int` here, not Java's byte: the amount is a `u32`
/// (`storage.rs:59-64`) and may pass what a byte holds, while every reader
/// in this port accepts the integer widths (`building::nbt`), so nothing
/// is truncated to stay readable.
const KEY_COUNT: &str = "Count";

/// One hut list: its id, what it holds now, and what it resets to.
///
/// Java's three fields (`ItemListModule.java:32-44`): `itemsAllowed`,
/// `defaultValues` and the `id` both constructors take (`:48-53`,
/// `:59-65`). The port keeps the same three and no fourth: there is no
/// dirty flag, because there is no building behind the value (MANQUANT §4).
#[derive(Clone, Debug)]
pub struct ItemList {
    id: String,
    items: Vec<ItemStorage>,
    defaults: Vec<ItemStorage>,
}

impl ItemList {
    /// `new ItemListModule(id)` (`:48-53`): an id, and neither defaults nor
    /// contents — the shape four of the five lists are built with.
    pub fn new(id: &str) -> ItemList {
        ItemList {
            id: id.to_owned(),
            items: Vec::new(),
            defaults: Vec::new(),
        }
    }

    /// `new ItemListModule(id, defaultStacks...)` (`:59-65`): the defaults
    /// become the contents, copied as given. Java's `ImmutableList.copyOf`
    /// does not deduplicate, and neither does this: a caller handing two
    /// matching defaults gets both, as Java keeps both.
    pub fn with_defaults(id: &str, defaults: impl IntoIterator<Item = ItemStorage>) -> ItemList {
        let defaults: Vec<ItemStorage> = defaults.into_iter().collect();
        ItemList {
            id: id.to_owned(),
            items: defaults.clone(),
            defaults,
        }
    }

    /// The `itemlist_fuel` list as Java builds it (`BuildingModules.java:74`):
    /// `FUEL_LIST` with coal and charcoal. `new ItemStorage(Items.COAL)`
    /// takes the item's default stack (`ItemStorage.java:142`), whose size
    /// is one — hence one each here.
    pub fn fuel() -> ItemList {
        ItemList::with_defaults(
            FUEL_LIST,
            [one_item("minecraft:coal"), one_item("minecraft:charcoal")],
        )
    }

    /// The `itemlist_compostable` list (`BuildingModules.java:80-81`): built
    /// with no defaults, so it starts empty.
    pub fn compostable() -> ItemList {
        ItemList::new(COMPOSTABLE_LIST)
    }

    /// The `itemlist_sapling` list (`BuildingModules.java:91-92`): built
    /// with no defaults, so it starts empty.
    pub fn sapling() -> ItemList {
        ItemList::new(SAPLINGS_LIST)
    }

    /// The `itemlist_ore` list (`BuildingModules.java:96-97`): built with
    /// no defaults, so it starts empty.
    pub fn ore() -> ItemList {
        ItemList::new(ORE_LIST)
    }

    /// The `itemlist_flower` list (`BuildingModules.java:101-102`): built
    /// with no defaults, so it starts empty.
    pub fn flower() -> ItemList {
        ItemList::new(BUILDING_FLOWER_LIST)
    }

    /// The list's id (`getListIdentifier` `:129-132`, `getId` `:158-161` —
    /// Java answers the same string from both).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What the list holds now, in order (`getList`, `:123-126`).
    pub fn items(&self) -> &[ItemStorage] {
        &self.items
    }

    /// What [`reset_to_defaults`](Self::reset_to_defaults) puts back
    /// (`defaultValues`, `:37-40`).
    pub fn defaults(&self) -> &[ItemStorage] {
        &self.defaults
    }

    /// How many entries the list holds.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the list holds nothing (`getList().isEmpty()` at the
    /// callers, e.g. `AbstractEntityAIUsesFurnace.java` on the fuel list).
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// `isItemInList` (`:108-111`): Java's `contains`, which is
    /// `ItemStorage.equals` — the stacks compared ignoring their size,
    /// honouring both sides' flags. That comparison is
    /// [`ItemStorage::same_item`]'s whole definition
    /// (`src/crafting_api/storage.rs:180-196`), so membership is decided
    /// there, not re-spelled here: an entry of coal ×1 answers a coal ×64.
    pub fn is_item_in_list(&self, item: &ItemStorage) -> bool {
        self.items.iter().any(|held| held.same_item(item))
    }

    /// `addItem` (`:98-105`): appends, preserving order, only when the
    /// list does not already hold the item (`:100`).
    ///
    /// Java then returns silently; here a duplicate is
    /// [`Refusal::Duplicate`], named, and the list is left untouched — the
    /// refusal, not the append, is this port's own (module doc).
    pub fn add(&mut self, item: ItemStorage) -> Result<(), Refusal> {
        if self.is_item_in_list(&item) {
            return Err(Refusal::Duplicate {
                item: item.item().clone(),
            });
        }
        self.items.push(item);
        Ok(())
    }

    /// `removeItem` (`:114-120`): Java copies the list, removes the item
    /// (`ArrayList.remove`, `:117` — the **first** match, amount ignored
    /// as everywhere here) and keeps the order of the rest.
    ///
    /// Removing an item the list does not hold is
    /// [`Refusal::NotInList`] here, where Java's `remove` merely answers
    /// `false` and the copy is kept anyway (`:116-119`).
    pub fn remove(&mut self, item: &ItemStorage) -> Result<(), Refusal> {
        let Some(at) = self.items.iter().position(|held| held.same_item(item)) else {
            return Err(Refusal::NotInList {
                item: item.item().clone(),
            });
        };
        self.items.remove(at);
        Ok(())
    }

    /// `clearItems` (`:135-139`): contents emptied, defaults kept — the
    /// difference from a fresh [`new`](Self::new) is `reset_to_defaults`.
    pub fn clear_items(&mut self) {
        self.items.clear();
    }

    /// `resetToDefaults` (`:142-145`): the contents become a copy of the
    /// defaults, duplicates and all, exactly as the constructor stored
    /// them. Unlike the three writers above Java does not mark dirty
    /// here; there is nothing to mark in a pure value either way.
    pub fn reset_to_defaults(&mut self) {
        self.items.clone_from(&self.defaults);
    }

    /// `serializeNBT` (`:85-96`): every entry as the compound
    /// `item.getItemStack().save` writes (`:88-93`), gathered into one
    /// list under [`TAG_ITEMLIST`] (`:94`). What an entry holds is
    /// MANQUANT §1–2: this port's one count travels as `Count`, the item
    /// as `id`.
    pub fn to_compound(&self) -> Compound {
        Compound::from([(
            TAG_ITEMLIST.into(),
            Tag::List(self.items.iter().map(entry_tag).collect()),
        )])
    }

    /// `deserializeNBT` (`:67-82`), on a list that already has its id and
    /// its defaults: Java replaces the contents, never the defaults
    /// (`:81` assigns `itemsAllowed` alone). A compound that carries this
    /// list under its own id is descended into first (`:69-72`); an absent
    /// [`TAG_ITEMLIST`] reads as an empty list (`getList` on a missing key,
    /// `:75`).
    ///
    /// A present key of the wrong kind, an entry that is not a compound,
    /// an `id` this port cannot parse or a `Count` that is negative or of
    /// the wrong kind is [`Refusal::WrongKind`] under [`TAG_ITEMLIST`]:
    /// **the port's own**, where Java's getters would answer their zero
    /// and the line would be lost without a trace. A missing `Count` is
    /// one, as `ItemStack.of` reads a stack with no count
    /// (`colony_buildings::expedition_log::stack_of_tag`, `expedition_log.rs:857`).
    /// Duplicates in the file are kept, as Java keeps them (`:81` copies
    /// the read list whole).
    pub fn restore(&mut self, data: &Compound) -> Result<(), Refusal> {
        // `getCompound(id)` on a non-compound answers an empty compound
        // in Java, and the read then finds nothing — mirrored, not
        // fallen back to the outer compound (`:69-72`).
        let source = match data.get(&self.id.as_str().into()) {
            Some(Tag::Compound(inner)) => inner.clone(),
            Some(_) => Compound::new(),
            None => data.clone(),
        };
        let items = match source.get(&TAG_ITEMLIST.into()) {
            None => Vec::new(),
            Some(Tag::List(entries)) => entries.iter().map(storage_of).collect::<Result<_, _>>()?,
            Some(_) => return Err(Refusal::WrongKind { key: TAG_ITEMLIST }),
        };
        self.items = items;
        Ok(())
    }

    /// A list built and read back in one step: [`new`](Self::new) under
    /// `id`, then [`restore`](Self::restore). The defaults are empty —
    /// reading a save does not invent them (Java's reader never touches
    /// `defaultValues` either, `:81`); a caller that wants the Java
    /// defaults of one of the five lists builds that list with
    /// [`fuel`](Self::fuel) and [`restore`](Self::restore)s into it.
    pub fn from_compound(id: &str, data: &Compound) -> Result<ItemList, Refusal> {
        let mut list = ItemList::new(id);
        list.restore(data)?;
        Ok(list)
    }
}

/// Why building or reading a list was refused, named — the same form as
/// the other refusals of this crate: a namespaced [`Refusal::name`], a
/// `Display` that is the name, and `std::error::Error`. The duplicate and
/// the missing item are this port's own (Java refuses neither — it skips
/// and answers `false`); the wrong kind is the port's, where Java's
/// getters answer their zero.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this list's own refusal set, closed on purpose
pub enum Refusal {
    /// The list already holds that item: `addItem`'s guard
    /// (`ItemListModule.java:100`), refused by name here instead of
    /// skipped in silence.
    Duplicate { item: ItemId },
    /// The list does not hold that item: `ArrayList.remove` answering
    /// `false` (`ItemListModule.java:117`), named here.
    NotInList { item: ItemId },
    /// A present [`TAG_ITEMLIST`] holding the wrong kind, or an entry
    /// inside it that is not a readable `{id, Count}` record. **The
    /// port's own**: Java's getters would answer their zero here.
    WrongKind { key: &'static str },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry
    /// so it can never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Duplicate { .. } => "building.behaviour.item_list.refusal.duplicate",
            Self::NotInList { .. } => "building.behaviour.item_list.refusal.not_in_list",
            Self::WrongKind { .. } => "building.behaviour.item_list.refusal.wrong_kind",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// One entry as `ItemStack.save` writes it and [`ItemList::to_compound`]
/// stores it (`:88-93`): the item id — name plus any SNBT suffix the
/// port's `ItemId` carries, which is how `idToItemStack` splits text
/// (`src/crafting/ingredient.rs:42-53`) — and the one count this port
/// keeps (MANQUANT §1).
fn entry_tag(storage: &ItemStorage) -> Tag {
    let count = match i32::try_from(storage.amount()) {
        Ok(count) => Tag::Int(count),
        Err(_) => Tag::Long(i64::from(storage.amount())),
    };
    Tag::Compound(Compound::from([
        (
            KEY_ID.into(),
            Tag::String(storage.item().to_string().as_str().into()),
        ),
        (KEY_COUNT.into(), count),
    ]))
}

/// The inverse of [`entry_tag`], with plain flags: Java's reader builds
/// `new ItemStorage(stack)` (`ItemListModule.java:78`), whose two flags
/// are both false (`ItemStorage.java:117`) — [`ItemStorage::new`] is that
/// constructor here, so a storage saved with a flag set reads back
/// without it, exactly as often as Java loses it (MANQUANT §2).
fn storage_of(entry: &Tag) -> Result<ItemStorage, Refusal> {
    let wrong = || Refusal::WrongKind { key: TAG_ITEMLIST };
    let Tag::Compound(record) = entry else {
        return Err(wrong());
    };
    let Some(Tag::String(id)) = record.get(&KEY_ID.into()) else {
        return Err(wrong());
    };
    let item = ItemId::parse("item", &id.to_string_lossy()).map_err(|_| wrong())?;
    let amount = match record.get(&KEY_COUNT.into()) {
        None => 1,
        Some(Tag::Byte(value)) => u32::try_from(i32::from(*value)).map_err(|_| wrong())?,
        Some(Tag::Short(value)) => u32::try_from(i32::from(*value)).map_err(|_| wrong())?,
        Some(Tag::Int(value)) => u32::try_from(*value).map_err(|_| wrong())?,
        Some(Tag::Long(value)) => u32::try_from(*value).map_err(|_| wrong())?,
        Some(_) => return Err(wrong()),
    };
    Ok(ItemStorage::new(item, amount))
}

/// A storage of one, for the fuel list's literals: `new ItemStorage(Items.COAL)`
/// (`BuildingModules.java:74`) through the item constructor
/// (`ItemStorage.java:142`), whose default stack has size one. The
/// `expect` is on a literal this module owns, the same one
/// `ItemStorage::empty` takes on `AIR` (`src/crafting_api/storage.rs:104-105`).
fn one_item(name: &'static str) -> ItemStorage {
    let item = ItemId::parse("item", name).expect("a literal item name in this module parses");
    ItemStorage::new(item, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;

    fn held(name: &str, amount: u32) -> ItemStorage {
        let item = ItemId::of(ItemName::new(name).expect("a valid name in a test"));
        ItemStorage::new(item, amount)
    }

    fn names(list: &ItemList) -> Vec<&str> {
        list.items()
            .iter()
            .map(|held| held.item().name().as_str())
            .collect()
    }

    fn amounts(list: &ItemList) -> Vec<u32> {
        list.items().iter().map(ItemStorage::amount).collect()
    }

    #[test]
    fn the_fuel_list_starts_with_coal_then_charcoal() {
        // `BuildingModules.java:74`: FUEL_LIST, COAL then CHARCOAL, one each.
        let fuel = ItemList::fuel();
        assert_eq!(fuel.id(), FUEL_LIST);
        assert_eq!(fuel.id(), "fuel", "BuildingConstants.java:78");
        assert_eq!(names(&fuel), ["minecraft:coal", "minecraft:charcoal"]);
        assert_eq!(amounts(&fuel), [1, 1]);
        assert_eq!(fuel.defaults().len(), 2, "the defaults are the contents");
        assert_eq!(fuel.len(), 2);
        assert!(!fuel.is_empty());
    }

    #[test]
    fn the_other_four_lists_start_empty_under_their_java_ids() {
        // Built with no defaults at BuildingModules.java:81, :92, :97, :102.
        let cases = [
            (ItemList::compostable(), COMPOSTABLE_LIST, "compostables"),
            (ItemList::sapling(), SAPLINGS_LIST, "saplings"),
            (ItemList::ore(), ORE_LIST, "ores"),
            (ItemList::flower(), BUILDING_FLOWER_LIST, "flowers"),
        ];
        for (list, constant, spelled) in cases {
            assert_eq!(list.id(), constant);
            assert_eq!(list.id(), spelled);
            assert!(list.is_empty(), "{} starts empty", list.id());
            assert!(list.defaults().is_empty(), "{} has no defaults", list.id());
        }
    }

    #[test]
    fn membership_ignores_the_amount() {
        // `isItemInList` -> `contains` -> `ItemStorage.equals`, which never
        // compares the amount (`src/crafting_api/storage.rs:180-196`).
        let fuel = ItemList::fuel();
        assert!(fuel.is_item_in_list(&held("minecraft:coal", 64)));
        assert!(fuel.is_item_in_list(&held("minecraft:charcoal", 1)));
        assert!(!fuel.is_item_in_list(&held("minecraft:stone", 1)));
    }

    #[test]
    fn adding_a_duplicate_is_refused_by_name_and_changes_nothing() {
        let mut fuel = ItemList::fuel();
        let refusal = fuel.add(held("minecraft:coal", 64)).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::Duplicate {
                item: held("minecraft:coal", 1).item().clone()
            }
        );
        assert_eq!(
            refusal.name(),
            "building.behaviour.item_list.refusal.duplicate"
        );
        assert_eq!(refusal.to_string(), refusal.name());
        assert_eq!(
            names(&fuel),
            ["minecraft:coal", "minecraft:charcoal"],
            "untouched"
        );
    }

    #[test]
    fn adds_are_appended_in_order() {
        // `addItem` builds `itemsAllowed` + the new item (`:100-104`).
        let mut list = ItemList::new("flag");
        list.add(held("minecraft:stone", 1)).unwrap();
        list.add(held("minecraft:coal", 1)).unwrap();
        list.add(held("minecraft:dirt", 3)).unwrap();
        assert_eq!(
            names(&list),
            ["minecraft:stone", "minecraft:coal", "minecraft:dirt"]
        );
        assert_eq!(amounts(&list), [1, 1, 3]);
    }

    #[test]
    fn removing_an_absent_item_is_refused_by_name_and_changes_nothing() {
        let mut fuel = ItemList::fuel();
        let refusal = fuel.remove(&held("minecraft:stone", 1)).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::NotInList {
                item: held("minecraft:stone", 1).item().clone()
            }
        );
        assert_eq!(
            refusal.name(),
            "building.behaviour.item_list.refusal.not_in_list"
        );
        assert_eq!(fuel.len(), 2, "untouched");
    }

    #[test]
    fn remove_takes_the_first_match_ignoring_the_amount() {
        // The varargs constructor copies as given (`:59-65`), duplicates
        // included; `ArrayList.remove` then takes the first (`:117`).
        let mut list = ItemList::with_defaults(
            "flag",
            [
                held("minecraft:coal", 1),
                held("minecraft:coal", 64),
                held("minecraft:stone", 2),
            ],
        );
        list.remove(&held("minecraft:coal", 9)).unwrap();
        assert_eq!(names(&list), ["minecraft:coal", "minecraft:stone"]);
        assert_eq!(amounts(&list), [64, 2], "the second coal survived");
    }

    #[test]
    fn clear_then_reset_restores_the_defaults() {
        let mut fuel = ItemList::fuel();
        fuel.clear_items();
        assert!(fuel.is_empty());
        assert_eq!(fuel.defaults().len(), 2, "clearing keeps the defaults");
        fuel.reset_to_defaults();
        assert_eq!(names(&fuel), ["minecraft:coal", "minecraft:charcoal"]);

        // No defaults: reset after clear stays empty, as Java's copy of
        // an empty `defaultValues` does (`:142-145`).
        let mut bare = ItemList::new("ores");
        bare.add(held("minecraft:iron_ore", 1)).unwrap();
        bare.clear_items();
        bare.reset_to_defaults();
        assert!(bare.is_empty());
    }

    #[test]
    fn the_save_carries_the_exact_java_tag_and_round_trips() {
        let mut fuel = ItemList::fuel();
        fuel.add(held("minecraft:stone", 3)).unwrap();
        let data = fuel.to_compound();

        let Some(Tag::List(entries)) = data.get(&TAG_ITEMLIST.into()) else {
            panic!("the list is saved under the exact tag `itemList`");
        };
        assert_eq!(entries.len(), 3);
        let Tag::Compound(first) = &entries[0] else {
            panic!("an entry is a compound, like Java's");
        };
        assert_eq!(
            first.get(&"id".into()),
            Some(&Tag::String("minecraft:coal".into()))
        );
        assert_eq!(first.get(&"Count".into()), Some(&Tag::Int(1)));

        let read = ItemList::from_compound("fuel", &data).unwrap();
        assert_eq!(read.id(), "fuel");
        assert_eq!(
            names(&read),
            ["minecraft:coal", "minecraft:charcoal", "minecraft:stone"]
        );
        assert_eq!(amounts(&read), [1, 1, 3]);
        for entry in read.items() {
            assert!(
                !entry.ignore_damage() && !entry.ignore_nbt(),
                "plain on read-back"
            );
        }
        assert!(read.defaults().is_empty(), "reading invents no defaults");
    }

    #[test]
    fn reading_descends_under_the_list_id_when_present() {
        // `deserializeNBT` (:69-72): a compound already carrying the list
        // under its id is entered before `itemList` is read.
        let inner = Compound::from([(
            TAG_ITEMLIST.into(),
            Tag::List(vec![entry_tag(&held("minecraft:stone", 2))]),
        )]);
        let data = Compound::from([("fuel".into(), Tag::Compound(inner))]);
        let read = ItemList::from_compound("fuel", &data).unwrap();
        assert_eq!(names(&read), ["minecraft:stone"]);
        assert_eq!(amounts(&read), [2]);
    }

    #[test]
    fn restoring_into_a_list_keeps_its_defaults() {
        // Java's reader assigns `itemsAllowed` alone (`:81`): the fuel
        // defaults survive a restore of an empty save, and reset brings
        // them back.
        let mut list = ItemList::fuel();
        list.restore(&Compound::new()).unwrap();
        assert!(
            list.is_empty(),
            "an absent `itemList` reads as empty (`:75`)"
        );
        list.reset_to_defaults();
        assert_eq!(names(&list), ["minecraft:coal", "minecraft:charcoal"]);
    }

    #[test]
    fn a_wrong_kind_save_is_refused_under_the_java_tag() {
        let data = Compound::from([(TAG_ITEMLIST.into(), Tag::Int(3))]);
        let refusal = ItemList::from_compound("fuel", &data).unwrap_err();
        assert_eq!(refusal, Refusal::WrongKind { key: TAG_ITEMLIST });
        assert_eq!(
            refusal.name(),
            "building.behaviour.item_list.refusal.wrong_kind"
        );
        assert_eq!(refusal.to_string(), refusal.name());
    }

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::Duplicate {
                item: held("minecraft:coal", 1).item().clone(),
            },
            Refusal::NotInList {
                item: held("minecraft:coal", 1).item().clone(),
            },
            Refusal::WrongKind { key: TAG_ITEMLIST },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().contains(".refusal."), "{refusal:?}");
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
        }
    }
}
