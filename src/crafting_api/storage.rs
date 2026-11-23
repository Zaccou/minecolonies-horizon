//! `ItemStorage`: one item, how many, and which comparisons it skips.
//!
//! Java reference: `api/crafting/ItemStorage.java` (338 lines), plus the two
//! subclasses that change one rule each — `ImmutableItemStorage.java` (the amount
//! cannot be set) and `ExactMatchItemStorage.java` (equality that is asymmetric on
//! purpose).
//!
//! # Why a stack is not enough
//!
//! A recipe input is not an `ItemStack`: it carries a count **and two comparison
//! flags** (`ItemStorage.java:26-39`), and every caller that matches a live stack
//! against it has to honour the flags or it silently accepts a different item.
//! Java reads them from that one object everywhere — a building's stock, a
//! request's need, a loot line, a recipe's cleaned input.
//!
//! | Field | Java | Reads |
//! | --- | --- | --- |
//! | `ignore_damage` | `shouldIgnoreDamageValue` (`:29`) | the item's damage value |
//! | `ignore_nbt` | `shouldIgnoreNBTValue` (`:34`) | the item's NBT |
//!
//! **One of the two has no counterpart in this engine.** 26.3 has no damage value
//! on an item: durability is the `minecraft:damage` data component, and this
//! port's item identity is a name plus an SNBT suffix
//! (`crate::crafting::ItemId`, `ItemStorage.java`'s own `idToItemStack` split at
//! `{`, `ItemStackUtils.java:791-802`). The flag is kept because Java's JSON
//! reader *sets* it (`:159`) and `matchDefinitionEquals` compares it (`:274-278`),
//! but nothing here reads it; `MANQUANT.md` §1 says what a caller that really
//! wants durability has to do instead.
//!
//! # There is no `PartialEq`, and that is the point
//!
//! Java's `ItemStorage.equals` (`:255-267`) compares the two stacks **unless a
//! flag on either side says not to** (`:266`). That relation is not transitive
//! once the flags differ: with `a` ignoring NBT, `b` not ignoring it and holding
//! `{x:1}`, and `c` holding `{x:2}`, `a == b`, `a == c`, and `b != c`. Java puts
//! these objects in `HashMap` keys anyway (`RecipeStorage.canFullFillRecipe`
//! takes a `Map<ItemStorage, Integer>`), which is a latent bug its own code lives
//! with. Exposing `==` here would let a `HashSet` inherit the same
//! unreasonableness, so the comparison is a named method instead:
//! [`ItemStorage::same_item`]. It is what `equals` means, spelled out.

use crate::crafting::ItemId;
use mod_api::serde_json::Value;

use super::Refusal;

/// `minecraft:air`, the one item `ItemStackUtils.isEmpty` calls empty
/// (`ItemStorage.java:316-319` delegates to it).
pub const AIR: &str = "minecraft:air";

/// An item, how many, and the two comparison flags — Java's `ItemStorage`.
///
/// The amount is a `u32` and **may be zero**: Java's JSON constructor builds
/// exactly that for an object without an `item` key (`:160-167`), and `isEmpty`
/// (`:316-319`) is what every caller tests. A storage of zero is not an error, it
/// is an empty line, which is why [`Self::parse`] keeps it and the recipe
/// builder drops it.
#[derive(Clone, Debug)]
pub struct ItemStorage {
    item: ItemId,
    amount: u32,
    ignore_damage: bool,
    ignore_nbt: bool,
}

impl ItemStorage {
    /// `new ItemStorage(stack, amount)` — both flags false (`:117-123`).
    pub fn new(item: ItemId, amount: u32) -> Self {
        Self {
            item,
            amount,
            ignore_damage: false,
            ignore_nbt: false,
        }
    }

    /// `new ItemStorage(stack, amount, ignoreDamage, ignoreNBT)` (`:64-70`).
    pub fn with_flags(item: ItemId, amount: u32, ignore_damage: bool, ignore_nbt: bool) -> Self {
        Self {
            item,
            amount,
            ignore_damage,
            ignore_nbt,
        }
    }

    /// `new ItemStorage(stack, amount, ignoreDamage)` — which sets **both** flags
    /// from its one boolean (`:48-54`), so a caller saying "ignore the damage"
    /// also stops comparing NBT. That is the source's rule, not a shorthand.
    pub fn ignoring(item: ItemId, amount: u32, ignore_damage: bool) -> Self {
        Self {
            item,
            amount,
            ignore_damage,
            ignore_nbt: ignore_damage,
        }
    }

    /// The storage of an empty line — Java's `ItemStorage(JsonObject)` branch for
    /// an object with no `item` key (`:160-167`): air, amount 0, both flags true.
    ///
    /// The `expect` is on [`AIR`], a literal this module owns and a test below
    /// pins; it is not a value read from anywhere.
    pub fn empty() -> Self {
        let air = crate::inventory::ItemName::new(AIR).expect("AIR is this module's own literal");
        Self {
            item: ItemId::of(air),
            amount: 0,
            ignore_damage: true,
            ignore_nbt: true,
        }
    }

    /// `new ItemStorage(JsonObject)` (`:152-168`).
    ///
    /// The field names are `NbtTagConstants`' — `item` (`:726`), `count`
    /// (`:725`), `matchType` (`:727`) and its one value `ignore` (`:728`). Three
    /// details are worth stating because each one is a rule:
    ///
    /// - `count` defaults to **one** (`:157`), and Gson's `getAsInt` truncates a
    ///   float, which `crate::crafting::int_or` reproduces;
    /// - `matchType: "ignore"` sets `ignore_nbt`, and `"exact"` — the default —
    ///   clears it (`:158`);
    /// - `ignore_damage` is set to **true unconditionally** (`:159`), so a
    ///   storage read from a file never compares damage. The port keeps the flag
    ///   set for the same reason and reads nothing from it (module doc).
    pub fn parse(value: &Value) -> Result<Self, Refusal> {
        value.as_object().ok_or(Refusal::NotAnObject)?;
        // Java's `jObject.has(ITEM_PROP)` (`:154`), which Gson answers `false` for
        // a member that is `null` as well as for an absent one — hence the shared
        // `has` and not `contains_key`.
        if !crate::crafting::has(value, "item") {
            return Ok(Self::empty());
        }
        let item = ItemId::parse("item", crate::crafting::text(value, "item")?)?;
        let amount = crate::crafting::int_or(value, "count", 1)?;
        let amount = u32::try_from(amount).map_err(|_| Refusal::AmountOutOfRange {
            field: "count",
            found: amount,
        })?;
        let ignore_nbt = crate::crafting::text_or(value, "matchType")? == Some("ignore");
        Ok(Self {
            item,
            amount,
            ignore_damage: true,
            ignore_nbt,
        })
    }

    pub fn item(&self) -> &ItemId {
        &self.item
    }

    pub fn amount(&self) -> u32 {
        self.amount
    }

    /// `setAmount` (`:214-217`). Absent on [`Immutable`], which is the whole
    /// difference between the two types.
    pub fn set_amount(&mut self, amount: u32) {
        self.amount = amount;
    }

    pub fn ignore_damage(&self) -> bool {
        self.ignore_damage
    }

    pub fn ignore_nbt(&self) -> bool {
        self.ignore_nbt
    }

    /// `isEmpty()` (`:316-319`): no item, or nothing of it. Java's inner test is
    /// `ItemStackUtils.isEmpty(stack)`, which is `ItemStack.isEmpty` — the **air
    /// item**, not a class of empty-looking blocks, so `minecraft:cave_air` is an
    /// item like any other.
    pub fn is_empty(&self) -> bool {
        self.amount == 0 || self.item.name().as_str() == AIR
    }

    /// Java's `equals` (`:255-267`): same item, honouring the flags of **both**
    /// sides, and never comparing the amount.
    ///
    /// The emptiness pre-check is `ItemStackUtils.compareItemStacksIgnoreStackSize`'s
    /// own (`ItemStackUtils.java:551-559`): two empty stacks are equal, one empty
    /// and one not are not, and only then are items compared. Doing it first
    /// matters — an empty storage carries air, and air would otherwise have to be
    /// "the same item" as whatever else is in the comparison.
    pub fn same_item(&self, other: &ItemStorage) -> bool {
        if self.is_empty() || other.is_empty() {
            return self.is_empty() && other.is_empty();
        }
        // `:266` — `!(this.shouldIgnoreNBTValue || that.shouldIgnoreNBTValue)`
        // is "compare NBT unless either side ignores it".
        self.item
            .same_item(&other.item, self.ignore_nbt || other.ignore_nbt)
    }

    /// `matchDefinitionEquals` (`:274-278`): the two comparisons are the same,
    /// whatever the items are.
    ///
    /// Java needs it because `equals` merges two storages that were compared
    /// under *different* rules, and the merge has to widen the result to the
    /// union of the flags (`RecipeStorage.java:396-404`). The port needs it for
    /// the same reason and keeps the same two flags to express it.
    pub fn match_definition_equals(&self, other: &ItemStorage) -> bool {
        self.ignore_damage == other.ignore_damage && self.ignore_nbt == other.ignore_nbt
    }

    /// `toImmutable()` (`:330-337`).
    pub fn to_immutable(&self) -> Immutable {
        Immutable(self.clone())
    }
}

/// Java's `ImmutableItemStorage` (`ImmutableItemStorage.java:8-26`).
///
/// The subclass overrides `setAmount` to throw
/// `UnsupportedOperationException` (`:21-25`). A Rust newtype is stronger: there
/// is no setter to call, so the mistake is a compile error rather than an
/// exception on a code path nobody tested. The amount is still readable, because
/// every reader in Java reads it — only the writer is gone.
#[derive(Clone, Debug)]
pub struct Immutable(ItemStorage);

impl Immutable {
    /// The wrapper Java's constructor is (`:15-19`), amount included.
    pub fn new(storage: ItemStorage) -> Self {
        Self(storage)
    }

    pub fn storage(&self) -> &ItemStorage {
        &self.0
    }

    pub fn item(&self) -> &ItemId {
        self.0.item()
    }

    pub fn amount(&self) -> u32 {
        self.0.amount()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Back to a mutable copy. Java's `RecipeStorage.Builder(IRecipeStorage)`
    /// does the same thing by reading the fields out and building a new object
    /// (`RecipeStorage.java:157-170`), so this is that copy, named.
    pub fn thaw(self) -> ItemStorage {
        self.0
    }
}

impl From<ItemStorage> for Immutable {
    fn from(storage: ItemStorage) -> Self {
        Self::new(storage)
    }
}

/// Java's `ExactMatchItemStorage` (`ExactMatchItemStorage.java:10-35`): a storage
/// whose `equals` is **one-directional**.
///
/// The override compares the stacks with `matchNBTExactly = true`
/// (`:31`, the six-argument call at `ItemStackUtils.java:545-600`), and it returns
/// `false` for anything that is not itself an `ExactMatchItemStorage` (`:29-34`).
/// So `plainItemStorage.equals(exactStorage)` is true for the same item and
/// `exactStorage.equals(plainItemStorage)` is false: a `HashMap` lookup answers
/// differently depending on which of the two objects you ask.
///
/// **What survives here.** Rust makes the asymmetry a type error instead of a
/// surprise: [`Self::equals`] takes another `ExactMatch`, so the wrong-direction
/// comparison cannot be written. What does *not* survive is the other half of
/// `matchNBTExactly`: in Java, a non-exact comparison of an item with a
/// "checked" NBT key set compares only those keys
/// (`ItemStackUtils.java:582-600`, `CHECKED_NBT_KEYS`). This port has no NBT
/// semantics at all — the suffix is text — so both comparisons are the same text
/// equality today, and `MANQUANT.md` §2 records the difference.
#[derive(Clone, Debug)]
pub struct ExactMatch(ItemStorage);

impl ExactMatch {
    pub fn new(storage: ItemStorage) -> Self {
        Self(storage)
    }

    /// An exact-match storage of `item` and `amount` with both flags false, which
    /// is the only shape Java's one-argument constructor builds
    /// (`ExactMatchItemStorage.java:17-20` → `ItemStorage.java:117-123`).
    pub fn of(item: ItemId, amount: u32) -> Self {
        Self(ItemStorage::new(item, amount))
    }

    pub fn storage(&self) -> &ItemStorage {
        &self.0
    }

    /// The `ExactMatchItemStorage` side of Java's `equals` (`:22-34`).
    pub fn equals(&self, other: &ExactMatch) -> bool {
        self.0.same_item(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;
    use mod_api::serde_json;

    fn json(text: &str) -> Value {
        serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    fn item(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a valid name"))
    }

    fn with_nbt(name: &str, nbt: &str) -> ItemId {
        ItemId::parse("item", &format!("{name}{nbt}")).expect("a valid id")
    }

    #[test]
    fn the_three_constructors_set_the_flags_the_source_sets() {
        let plain = ItemStorage::new(item("minecraft:stone"), 3);
        assert!(!plain.ignore_damage() && !plain.ignore_nbt());

        let two = ItemStorage::with_flags(item("minecraft:stone"), 3, true, false);
        assert!(two.ignore_damage() && !two.ignore_nbt());

        // `ItemStorage.java:48-54`: one boolean, two flags.
        let one = ItemStorage::ignoring(item("minecraft:stone"), 3, true);
        assert!(one.ignore_damage() && one.ignore_nbt());
        assert_eq!(one.amount(), 3);
    }

    #[test]
    fn a_json_line_reads_count_and_matchtype_with_javas_defaults() {
        // No count: one (`ItemStorage.java:157`).
        let one = ItemStorage::parse(&json(r#"{"item": "minecraft:stone"}"#)).expect("a line");
        assert_eq!(one.amount(), 1);
        assert_eq!(one.item().name().as_str(), "minecraft:stone");
        // `matchType` absent is "exact" (`:158`) — compare NBT.
        assert!(!one.ignore_nbt());
        // `ignore_damage` is set unconditionally (`:159`).
        assert!(one.ignore_damage());

        let ignoring = ItemStorage::parse(&json(
            r#"{"item": "minecraft:potion{Potion:\"minecraft:water\"}", "count": 2, "matchType": "ignore"}"#,
        ))
        .expect("a line");
        assert_eq!(ignoring.amount(), 2);
        assert!(ignoring.ignore_nbt());
        assert_eq!(ignoring.item().nbt(), Some("{Potion:\"minecraft:water\"}"));
    }

    #[test]
    fn a_line_without_an_item_is_the_empty_storage_not_a_refusal() {
        // `ItemStorage.java:160-167`.
        let empty = ItemStorage::parse(&json(r#"{"count": 4}"#)).expect("a line");
        assert!(empty.is_empty(), "amount 0 makes it empty whatever the count said");
        assert!(empty.ignore_damage() && empty.ignore_nbt());
        assert_eq!(empty.amount(), 0);

        // `has` is false for an explicit `null` too (`:154`), as Gson does.
        let null = ItemStorage::parse(&json(r#"{"item": null}"#)).expect("a line");
        assert!(null.is_empty());
    }

    #[test]
    fn a_negative_or_huge_count_is_refused_by_name() {
        assert_eq!(
            ItemStorage::parse(&json(r#"{"item": "minecraft:stone", "count": -1}"#)).err(),
            Some(Refusal::AmountOutOfRange {
                field: "count",
                found: -1
            })
        );
        let huge = "{\"item\": \"minecraft:stone\", \"count\": 4294967296}";
        assert!(matches!(
            ItemStorage::parse(&json(huge)).err(),
            Some(Refusal::AmountOutOfRange { field: "count", .. })
        ));
    }

    #[test]
    fn a_non_object_is_refused_rather_than_read_as_empty() {
        assert_eq!(
            ItemStorage::parse(&json(r#"["minecraft:stone"]"#)).err(),
            Some(Refusal::NotAnObject)
        );
    }

    #[test]
    fn the_amount_is_never_part_of_equality() {
        // `ItemStorage.java:255-267` compares the stacks, never the counts.
        let one = ItemStorage::new(item("minecraft:stone"), 1);
        let sixty = ItemStorage::new(item("minecraft:stone"), 64);
        assert!(one.same_item(&sixty));
    }

    #[test]
    fn one_side_ignoring_nbt_is_enough_to_ignore_it() {
        // `:266` — the flags are ORed.
        let exact = ItemStorage::new(with_nbt("minecraft:potion", "{Potion:\"water\"}"), 1);
        let other = ItemStorage::new(with_nbt("minecraft:potion", "{Potion:\"lava\"}"), 1);
        assert!(!exact.same_item(&other), "both compare NBT, and they differ");

        let blind = ItemStorage::with_flags(with_nbt("minecraft:potion", "{Potion:\"water\"}"), 1, false, true);
        assert!(blind.same_item(&other), "the blind side turns NBT off for both");
        assert!(other.same_item(&blind), "and equality still holds the other way");
    }

    #[test]
    fn two_empty_storages_are_equal_and_one_empty_never_is() {
        // `ItemStackUtils.java:551-559`.
        let empty = ItemStorage::empty();
        let other = ItemStorage::empty();
        assert!(empty.same_item(&other));
        assert!(!empty.same_item(&ItemStorage::new(item("minecraft:stone"), 1)));
        // Amount 0 is empty even when it names an item (`:316-319`).
        let zero = ItemStorage::new(item("minecraft:stone"), 0);
        assert!(zero.is_empty());
        assert!(zero.same_item(&empty));
    }

    #[test]
    fn match_definition_equals_looks_at_the_flags_only() {
        let a = ItemStorage::with_flags(item("minecraft:stone"), 1, false, true);
        let b = ItemStorage::with_flags(item("minecraft:dirt"), 9, false, true);
        let c = ItemStorage::with_flags(item("minecraft:dirt"), 9, false, false);
        assert!(a.match_definition_equals(&b));
        assert!(!a.match_definition_equals(&c));
    }

    #[test]
    fn an_immutable_keeps_its_amount_and_gives_it_back_on_thaw() {
        let storage = ItemStorage::new(item("minecraft:stone"), 7);
        let frozen = storage.to_immutable();
        assert_eq!(frozen.amount(), 7);
        assert_eq!(frozen.item().name().as_str(), "minecraft:stone");
        // There is no `set_amount` on `Immutable`; this is the whole difference
        // (`ImmutableItemStorage.java:21-25`), and it is checked by the compiler.
        let mut thawed = frozen.thaw();
        thawed.set_amount(2);
        assert_eq!(thawed.amount(), 2);
    }

    #[test]
    fn exact_match_is_a_type_rule_and_the_comparison_is_symmetric_once_typed() {
        let plain = ExactMatch::of(with_nbt("minecraft:potion", "{Potion:\"water\"}"), 1);
        let same = ExactMatch::of(with_nbt("minecraft:potion", "{Potion:\"water\"}"), 64);
        let different = ExactMatch::of(with_nbt("minecraft:potion", "{Potion:\"lava\"}"), 1);
        assert!(plain.equals(&same), "the amount is not compared");
        assert!(!plain.equals(&different));
        // A plain `ItemStorage` cannot be handed to `equals`: Java would say
        // `false` from the exact side and `true` from the plain one
        // (`ExactMatchItemStorage.java:29-34`), and this type makes that
        // comparison unwritable rather than answerable two ways.
        assert!(plain.storage().same_item(same.storage()));
    }
}
