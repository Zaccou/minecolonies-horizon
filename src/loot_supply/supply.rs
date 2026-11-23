//! Le butin de ravitaillement : ce qu'une caisse de colonie ajoute à un coffre
//! vanilla, et avec quelles chances exactes.
//!
//! Java reference: `core/loot/SupplyLoot.java` (84 lines) — the two codecs
//! (`:35-36`), the two table ids (`:42-43`), the single gate (`:63`) and the two
//! branches that append (`:65-74`); `core/generation/defaults/DefaultSupplyLootProvider.java:40-68`
//! — what each table holds; `api/configuration/CommonConfiguration.java:18` — the
//! switch `generatesupplyloot`, **default true**; `api/util/constant/Constants.java:98`,
//! `:103` — the `Placement:instant` tag. The two datapack files
//! `data/minecolonies/loot_modifiers/{supplycamp,supplyship}_loot.json` carry the
//! 14 + 9 vanilla tables the modifiers listen to, since `SupplyLoot` itself does
//! not name one: the `any_of` condition lives in the JSON.
//!
//! **Where the injection lands in this engine.** Java is a global loot modifier:
//! `doApply` receives the rolled list and appends to it (`:68`, `:73` —
//! `generatedLoot::add`). Horizon fires `container_loot_filled` on that same list,
//! "once per container fill, … on the rolled list in roll order before shuffle,
//! splitting and slot placement" (`crates/horizon-mod-vocab/src/hooks/container_loot_filled.rs`),
//! and the context it hands over carries the table id
//! (`horizon-mod-vocab/src/world/snapshots.rs:105-107`). So the rule ports
//! exactly, and [`Verdict::Appended`] is a `push` on that list.
//!
//! **The arithmetic nobody wrote down, and the engine lines that settle it.** The
//! crate's table is **one pool of one roll** holding **two entries**, and it is
//! read as: `rolls = int(1.0) + floor(0.0 × luck) = 1` (`crates/horizon-world/src/loot.rs:2119`),
//! each entry enters the draw only if its own `random_chance` passes
//! (`:2163-2165`, and `next_float() < chance` at `:1468-1471`), the survivors are
//! weighted — both weigh 1, since `DefaultSupplyLootProvider` never calls
//! `setWeight` (`:2136-2140`: `unwrap_or(1)`) — and **exactly one** is created
//! (`:2148-2157`). Two consequences, both measured in [`odds`]:
//!
//! 1. a crate never holds a deployer **and** four scrolls — one cell, one item;
//! 2. the advertised 1 % and 10 % are not what a player gets. Two entries compete
//!    for one pick, so the deployer arrives at **0,95 %** and the scrolls at
//!    **9,95 %**, and 89,1 % of crates are empty.
//!
//! That is a consequence of Java's own data, not a bug this port introduces:
//! `ModItems.supplyCamp` is `0.01f` on an entry of weight 1, in a pool of one
//! roll.

use crate::crafting::ItemId;
use crate::inventory::{ItemName, Stack};

/// The server-side switch `doApply` reads first (`CommonConfiguration.java:18`),
/// spelled as the config file spells it.
pub const CONFIG_FLAG: &str = "generatesupplyloot";

/// The compound `SetNbtFunction.setTag` writes on a deployer
/// (`Constants.java:98` for the key, `:103` for the value,
/// `DefaultSupplyLootProvider.java:42-43`).
pub const INSTANT_TAG: &str = "{Placement:\"instant\"}";

/// The name a deployer found in a chest carries: "free", so a player who finds one
/// is not charged for it (`DefaultSupplyLootProvider.java:51`, `:63`).
pub const FREE_NAME: &str = "item.minecolonies.supply.free";

/// The unit of [`Entry::chance`]: ten-thousandths, so 1 % is `100` and 10 % is
/// `1000` — the two `randomChance` floats of the Java, kept as integers so the
/// arithmetic in [`odds`] is exact rather than approximately right.
pub const SCALE: u32 = 10_000;

/// Why a crate could not be described.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// An entry names an item `crate::items` has no row for. Java never meets it:
    /// `ModItems.supplyCamp` is a field, and a compile error catches a rename.
    UnknownItem { item: &'static str },
    /// The id does not parse as an engine identifier, or the count is zero —
    /// `ItemStack` of nothing is not a reward a table can mean.
    UnparsableItem { field: &'static str },
    /// A count of zero: `SetItemCountFunction` with `exactly(0)` is an empty
    /// stack, which vanilla drops before it reaches a slot.
    EmptyCount { item: &'static str },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::UnknownItem { .. } => "loot_supply.supply.unknown_item",
            Self::UnparsableItem { .. } => "loot_supply.supply.unparsable_item",
            Self::EmptyCount { .. } => "loot_supply.supply.empty_count",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Which of the two crates a modifier is — Java's `private final boolean camp`
/// (`SupplyLoot.java:46`), which picks the table at `:65-74` and the codec at
/// `:82`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java has exactly these two, one codec each
pub enum Crate {
    /// `supplycamp_loot` → `minecolonies:chests/supplycamp`, a deployer for a
    /// supply camp.
    Camp,
    /// `supplyship_loot` → `minecolonies:chests/supplyship`, a deployer for a
    /// supply ship's chest.
    Ship,
}

impl Crate {
    /// Both, in Java's registration order (`SupplyLoot.java:35-36`: ship first).
    pub const BOTH: [Crate; 2] = [Crate::Ship, Crate::Camp];

    /// The codec's registry name, without the namespace, and the field that
    /// chooses between them (`:35`, `:36`, `:82`).
    pub fn codec(self) -> &'static str {
        match self {
            Self::Camp => "supplycamp_loot",
            Self::Ship => "supplyship_loot",
        }
    }

    /// The table this crate rolls: `SUPPLY_CAMP_LT` or `SUPPLY_SHIP_LT`
    /// (`SupplyLoot.java:42-43`).
    pub fn table(self) -> &'static str {
        match self {
            Self::Camp => "minecolonies:chests/supplycamp",
            Self::Ship => "minecolonies:chests/supplyship",
        }
    }

    /// `fichier:ligne` of the constant, so a report can be checked against it.
    pub fn source(self) -> &'static str {
        match self {
            Self::Camp => "SupplyLoot.java:42",
            Self::Ship => "SupplyLoot.java:43",
        }
    }

    /// The vanilla chest tables this modifier's datapack file names, in file order
    /// (`data/minecolonies/loot_modifiers/supplycamp_loot.json`,
    /// `…/supplyship_loot.json`).
    ///
    /// Fourteen and nine, and **disjoint**: a table in both lists would receive two
    /// crates from two modifiers that do not know about each other.
    pub fn listens_to(self) -> &'static [&'static str] {
        match self {
            Self::Camp => &CAMP_TABLES,
            Self::Ship => &SHIP_TABLES,
        }
    }

    /// Whether this crate's modifier fires on `table`.
    ///
    /// **Not the gate** — that is [`inject`]. This is the `any_of` list of the
    /// datapack file, which the engine evaluates before the modifier runs at all.
    pub fn hears(self, table: &str) -> bool {
        self.listens_to().iter().any(|known| *known == table)
    }

    /// The two rows of the crate's pool, in the order Java writes them
    /// (`DefaultSupplyLootProvider.java:48-54` for the camp, `:60-66` for the
    /// ship).
    pub fn entries(self) -> [Entry; 2] {
        // The deployer is a `BlockItem`, so `getDescription()` (`:51`, `:63`)
        // resolves to `item.minecolonies.<item id>`.
        let (item, description, deployer_at, scrolls_at) = match self {
            Self::Camp => (
                "supplycampdeployer",
                "item.minecolonies.supplycampdeployer",
                "DefaultSupplyLootProvider.java:48-51",
                "DefaultSupplyLootProvider.java:52-54",
            ),
            Self::Ship => (
                "supplychestdeployer",
                "item.minecolonies.supplychestdeployer",
                "DefaultSupplyLootProvider.java:60-63",
                "DefaultSupplyLootProvider.java:64-66",
            ),
        };
        [
            Entry {
                item,
                chance: 100,
                count: 1,
                nbt: Some(INSTANT_TAG),
                description: Some(description),
                source: deployer_at,
            },
            Entry {
                item: "scroll_buff",
                chance: 1_000,
                count: 4,
                nbt: None,
                description: None,
                source: scrolls_at,
            },
        ]
    }
}

/// The fourteen `forge:loot_table_id` terms of `supplycamp_loot.json`, verbatim.
const CAMP_TABLES: [&str; 14] = [
    "minecraft:chests/spawn_bonus_chest",
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/village/village_cartographer",
    "minecraft:chests/village/village_mason",
    "minecraft:chests/village/village_desert_house",
    "minecraft:chests/abandoned_mineshaft",
    "minecraft:chests/stronghold_library",
    "minecraft:chests/stronghold_crossing",
    "minecraft:chests/stronghold_corridor",
    "minecraft:chests/desert_pyramid",
    "minecraft:chests/jungle_temple",
    "minecraft:chests/igloo_chest",
    "minecraft:chests/woodland_mansion",
    "minecraft:chests/pillager_outpost",
];

/// The nine `forge:loot_table_id` terms of `supplyship_loot.json`, verbatim.
const SHIP_TABLES: [&str; 9] = [
    "minecraft:chests/underwater_ruin_small",
    "minecraft:chests/underwater_ruin_big",
    "minecraft:chests/buried_treasure",
    "minecraft:chests/shipwreck_map",
    "minecraft:chests/shipwreck_supply",
    "minecraft:chests/shipwreck_treasure",
    "minecraft:chests/village/village_fisher",
    "minecraft:chests/village/village_armorer",
    "minecraft:chests/village/village_temple",
];

/// One row of a crate's pool: the item, its chance, how many, and the two
/// functions Java puts beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The registry path without its namespace: `supplycampdeployer`.
    pub item: &'static str,
    /// `randomChance(p)` in ten-thousandths — [`SCALE`]. 1 % is `100`.
    pub chance: u32,
    /// `SetItemCountFunction.setCount(exactly(n))`, absent when Java applies none
    /// (the deployer, one of them).
    pub count: u32,
    /// `SetNbtFunction.setTag(…)`, when the row carries one.
    pub nbt: Option<&'static str>,
    /// The `with` of `SetNameFunction`: the deployer's own description key, so a
    /// found deployer is renamed "free".
    pub description: Option<&'static str>,
    /// `fichier:ligne` of the row.
    pub source: &'static str,
}

impl Entry {
    /// The item and the count, as the crate's slot would hold it.
    ///
    /// The two refusals are the two the crate cannot survive: an item the registry
    /// does not have, and a count of zero. Both are read off [`crate::items`] and
    /// [`crate::inventory`], so a rename in the item table breaks here and not in
    /// a chest nobody opened.
    pub fn stack(&self) -> Result<Stack, Refusal> {
        let entry = crate::items::get(self.item).ok_or(Refusal::UnknownItem { item: self.item })?;
        let name = ItemName::new(&crate::items::full_id(entry))
            .ok_or(Refusal::UnparsableItem { field: "name" })?;
        Stack::new(name, self.count).map_err(|_| Refusal::EmptyCount { item: self.item })
    }

    /// The item and its tag, as one id — `minecolonies:supplycampdeployer{Placement:"instant"}`.
    ///
    /// A loot row splits what a stack holds in two (a `name` and a `set_nbt`
    /// function); [`crate::crafting::ItemId`] takes the joined form, splitting on
    /// the first `{` exactly as the engine does.
    pub fn item_id(&self) -> Result<ItemId, Refusal> {
        let entry = crate::items::get(self.item).ok_or(Refusal::UnknownItem { item: self.item })?;
        let mut text = crate::items::full_id(entry);
        if let Some(nbt) = self.nbt {
            text.push_str(nbt);
        }
        ItemId::parse("name", &text).map_err(|_| Refusal::UnparsableItem { field: "name" })
    }
}

/// What the modifier does with one container fill — the answer of the single gate
/// at `SupplyLoot.java:63`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the gate has one way through and two ways to stop
pub enum Verdict {
    /// The crate's own rolls are **appended after** the vanilla ones, which is
    /// `generatedLoot::add` (`:68`, `:73`): the chest keeps what the table rolled
    /// and gains the crate's item.
    Appended { from: Crate },
    /// `generateSupplyLoot` is off (`:63`). Named with the flag, so an admin is
    /// told which line of `-common.toml` to change.
    ConfigOff { flag: &'static str },
    /// The table being rolled belongs to this mod: `!…getNamespace().equals(MOD_ID)`
    /// (`:63`). A minecolonies chest never receives a crate, whatever the datapack
    /// list says.
    OwnTable,
}

impl Verdict {
    /// Whether the crate added anything, i.e. whether the caller pushes.
    pub fn appends(self) -> bool {
        matches!(self, Verdict::Appended { .. })
    }

    /// A stable name for logs and tests.
    pub fn name(self) -> &'static str {
        match self {
            Self::Appended { .. } => "loot_supply.supply.appended",
            Self::ConfigOff { .. } => "loot_supply.supply.config_off",
            Self::OwnTable => "loot_supply.supply.own_table",
        }
    }
}

/// The gate of `SupplyLoot.doApply`, in Java's order.
///
/// `:63` is one `&&` and reads the config **first**, so a server with the switch
/// off never even looks at the table; the port keeps that order because it decides
/// what [`Verdict`] a test sees.
///
/// The namespace test is on the **queried** table, not on the table the modifier
/// was registered for: a nested roll (`minecraft:loot_table` entry) inside a
/// minecolonies table is still ours.
pub fn inject(from: Crate, table: &str, config: bool) -> Verdict {
    if !config {
        return Verdict::ConfigOff { flag: CONFIG_FLAG };
    }
    if namespace(table) == "minecolonies" {
        return Verdict::OwnTable;
    }
    Verdict::Appended { from }
}

/// The namespace of a table id, with vanilla's default for a bare name — the same
/// reading `ResourceLocation` makes of an id without a colon.
fn namespace(table: &str) -> &str {
    match table.split_once(':') {
        Some((namespace, _)) => namespace,
        None => "minecraft",
    }
}

/// Which row one crate gives, from the three draws the caller made.
///
/// `draws` is one number in `[0, 1)` per entry, in [`Crate::entries`] order, and
/// `pick` chooses among the survivors by weight. The generator is **not here**: the
/// hook's own contract says a listener uses its own randomness
/// (`hooks/container_loot_filled.rs`), and this module holds no source of
/// randomness (see `colony_requests::token` for the same rule on tokens).
///
/// `None` is a crate that gave nothing: neither entry passed, and the pool of one
/// roll picked from an empty list (`crates/horizon-world/src/loot.rs:2145-2147`
/// returns without creating anything).
pub fn granted(from: Crate, draws: [f32; 2], pick: f32) -> Option<Entry> {
    let mut live = [None; 2];
    let mut count = 0_usize;
    for (index, entry) in from.entries().into_iter().enumerate() {
        if draws[index] < entry.chance as f32 / SCALE as f32 {
            live[count] = Some(entry);
            count += 1;
        }
    }
    match count {
        0 => None,
        1 => live[0],
        survivors => {
            // `weight_draw` over `survivors` weights of 1: one of them, uniformly
            // (`loot.rs:2151`).
            let index = ((pick.max(0.0) * survivors as f32) as usize).min(survivors - 1);
            live[index]
        }
    }
}

/// What one opened crate gives, exactly, in units of [`Odds::WHOLE`].
///
/// Read off the two entries and the engine's roll, never guessed: see the module
/// doc for the four lines that decide it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Odds {
    /// A deployer, in `1 / WHOLE` — 950 000, i.e. 0,95 %.
    pub deployer: u64,
    /// Four buff scrolls, in `1 / WHOLE` — 9 950 000, i.e. 9,95 %.
    pub scrolls: u64,
    /// An empty crate — 89 100 000, i.e. 89,1 %.
    pub nothing: u64,
}

impl Odds {
    /// The denominator: a hundred millionth, fine enough that every product below
    /// is a whole number for the two chances this crate uses. **Not** [`SCALE`],
    /// which counts ten-thousandths of a *chance*: this one counts a hundred
    /// millionths of an *outcome*.
    pub const WHOLE: u64 = 100_000_000;

    /// The three cases added back up, which is 100 % — the invariant that proves
    /// no case was dropped between the two entries and the one pick.
    pub fn total(self) -> u64 {
        self.deployer + self.scrolls + self.nothing
    }
}

/// The exact odds of one crate of `from`, in [`Odds::WHOLE`]ths.
///
/// Let `a` and `b` be the two chances and `T` the whole. The pool rolls once and
/// picks one survivor, so:
///
/// - both pass (`a·b`): each is picked half the time;
/// - only the first passes (`a·(T − b)`): it is picked for certain;
/// - only the second passes (`b·(T − a)`): likewise;
/// - neither passes: nothing.
///
/// Every term is an integer division that comes out exact for `a = 1 %` and
/// `b = 10 %`, and the remainder of the split is given to the second row so the
/// sum stays `T` whatever the chances become.
pub fn odds(from: Crate) -> Odds {
    let [first, second] = from.entries();
    let total = Odds::WHOLE;
    let a = u64::from(first.chance) * (total / u64::from(SCALE));
    let b = u64::from(second.chance) * (total / u64::from(SCALE));
    let both = a * b / total;
    let deployer = both / 2 + a * (total - b) / total;
    let scrolls = (both - both / 2) + b * (total - a) / total;
    Odds { deployer, scrolls, nothing: total - deployer - scrolls }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_crates_name_their_own_table_and_their_own_codec() {
        assert_eq!(Crate::Camp.table(), "minecolonies:chests/supplycamp", "SupplyLoot.java:42");
        assert_eq!(Crate::Ship.table(), "minecolonies:chests/supplyship", "SupplyLoot.java:43");
        assert_eq!(Crate::Camp.codec(), "supplycamp_loot", "SupplyLoot.java:36");
        assert_eq!(Crate::Ship.codec(), "supplyship_loot", "SupplyLoot.java:35");
        assert_eq!(Crate::Camp.source(), "SupplyLoot.java:42");
        assert_eq!(Crate::Ship.source(), "SupplyLoot.java:43");
        assert_eq!(Crate::BOTH.len(), 2);
        // Java registers the ship first (`:35`), then the camp (`:36`).
        assert_eq!(Crate::BOTH, [Crate::Ship, Crate::Camp]);
    }

    #[test]
    fn the_camp_list_has_fourteen_tables_and_the_ship_nine_and_they_do_not_meet() {
        assert_eq!(Crate::Camp.listens_to().len(), 14, "supplycamp_loot.json");
        assert_eq!(Crate::Ship.listens_to().len(), 9, "supplyship_loot.json");
        for camp in Crate::Camp.listens_to() {
            assert!(
                !Crate::Ship.listens_to().contains(camp),
                "{camp} is in both lists: two crates for one chest"
            );
            assert!(camp.starts_with("minecraft:chests/"), "{camp} is not a vanilla chest");
        }
        assert!(Crate::Camp.hears("minecraft:chests/simple_dungeon"));
        assert!(!Crate::Ship.hears("minecraft:chests/simple_dungeon"));
        assert!(!Crate::Camp.hears("minecraft:chests/buried_treasure"));
        assert!(Crate::Ship.hears("minecraft:chests/buried_treasure"));
    }

    #[test]
    fn a_vanilla_chest_gains_the_crate_and_one_of_ours_never_does() {
        let dungeon = inject(Crate::Camp, "minecraft:chests/simple_dungeon", true);
        assert_eq!(dungeon, Verdict::Appended { from: Crate::Camp }, "SupplyLoot.java:68");
        assert!(dungeon.appends());
        // `!…getNamespace().equals(MOD_ID)` (`:63`): our own tables are skipped
        // even though the modifier was asked to run.
        assert_eq!(
            inject(Crate::Camp, "minecolonies:chests/supplycamp", true),
            Verdict::OwnTable
        );
        assert_eq!(
            inject(Crate::Ship, "minecolonies:blocks/blockhutbaker", true),
            Verdict::OwnTable
        );
        // Another mod's namespace is not ours, so it passes — the test is on our
        // namespace, not on vanilla's.
        assert!(inject(Crate::Ship, "othermod:chests/vault", true).appends());
        // A bare id is vanilla's, as `ResourceLocation` reads it.
        assert!(inject(Crate::Camp, "chests/simple_dungeon", true).appends());
    }

    #[test]
    fn the_config_switch_is_read_first_and_is_named() {
        let verdict = inject(Crate::Camp, "minecraft:chests/simple_dungeon", false);
        assert_eq!(verdict, Verdict::ConfigOff { flag: "generatesupplyloot" });
        assert!(!verdict.appends());
        // Read first: even our own table answers the config, not `OwnTable`.
        assert_eq!(
            inject(Crate::Ship, "minecolonies:chests/supplyship", false),
            Verdict::ConfigOff { flag: CONFIG_FLAG },
            "SupplyLoot.java:63 reads the config before the namespace"
        );
    }

    #[test]
    fn each_crate_holds_a_one_percent_deployer_and_four_scrolls_at_ten_percent() {
        let both = [(Crate::Camp, "supplycampdeployer"), (Crate::Ship, "supplychestdeployer")];
        for (held, deployer) in both {
            let [first, second] = held.entries();
            assert_eq!(first.item, deployer);
            assert_eq!(first.chance, 100, "0.01f, DefaultSupplyLootProvider.java:49");
            assert_eq!(first.count, 1, "no set_count on the deployer");
            assert_eq!(first.nbt, Some(INSTANT_TAG), "Constants.java:98-103");
            assert!(first.description.is_some(), ":51 renames it \"free\"");
            assert_eq!(second.item, "scroll_buff");
            assert_eq!(second.chance, 1_000, "0.1f, :53");
            assert_eq!(second.count, 4, "ConstantValue.exactly(4), :54");
            assert_eq!(second.nbt, None, "the scroll keeps its name");
            assert_eq!(SCALE, 10_000, "1 % is a hundred ten-thousandths");
        }
    }

    #[test]
    fn every_row_names_an_item_the_registry_has_and_a_stack_of_it() {
        for held in Crate::BOTH {
            for entry in held.entries() {
                let row = crate::items::get(entry.item);
                assert!(row.is_some(), "{} has no row", entry.item);
                let stack = entry.stack().expect("a registered item and a non-zero count");
                assert_eq!(stack.count(), entry.count);
                let full = crate::items::full_id(row.expect("just checked"));
                assert_eq!(stack.item().as_str(), full.as_str());
            }
        }
    }

    #[test]
    fn a_deployer_row_joins_its_id_and_its_instant_tag_into_one_item_id() {
        let [deployer, scrolls] = Crate::Camp.entries();
        let id = deployer.item_id().expect("a registered item");
        assert_eq!(id.name().as_str(), "minecolonies:supplycampdeployer");
        assert_eq!(id.nbt(), Some(INSTANT_TAG), "the `set_nbt` function, Constants.java:103");
        // The scroll has no tag, so its id is the bare name.
        assert_eq!(scrolls.item_id().expect("a registered item").nbt(), None);
        // And the refusals are real: an item the table does not have, and a row
        // of nothing — `SetItemCountFunction.exactly(0)` is an empty stack.
        let ghost = Entry { item: "not_an_item", ..deployer };
        assert_eq!(ghost.stack(), Err(Refusal::UnknownItem { item: "not_an_item" }));
        assert_eq!(ghost.item_id(), Err(Refusal::UnknownItem { item: "not_an_item" }));
        let nothing = Entry { count: 0, ..deployer };
        assert_eq!(nothing.stack(), Err(Refusal::EmptyCount { item: "supplycampdeployer" }));
    }

    #[test]
    fn one_crate_gives_one_row_and_never_both() {
        let [deployer, scrolls] = Crate::Camp.entries();
        let camp = Crate::Camp;
        // Both chances pass: the pick decides, and only ever one of them.
        assert_eq!(granted(camp, [0.0, 0.0], 0.0), Some(deployer));
        assert_eq!(granted(camp, [0.0, 0.0], 0.9), Some(scrolls));
        // Only the deployer passes — 1 % is drawn at 0.005, 10 % at 0.5.
        assert_eq!(granted(camp, [0.005, 0.5], 0.0), Some(deployer));
        // Only the scrolls pass.
        assert_eq!(granted(camp, [0.5, 0.05], 0.0), Some(scrolls));
        // Neither: an empty crate, which is the common case.
        assert_eq!(granted(camp, [0.5, 0.5], 0.0), None);
        // The thresholds are strict: `next_float() < chance` (`loot.rs:1470`).
        assert_eq!(granted(camp, [0.01, 0.1], 0.0), None);
        assert_eq!(granted(camp, [0.0099, 0.0999], 0.0), Some(deployer));
    }

    #[test]
    fn the_advertised_one_and_ten_percent_are_not_what_one_crate_gives() {
        let camp = odds(Crate::Camp);
        assert_eq!(camp.deployer, 950_000, "0,95 % — one entry competes for the pick");
        assert_eq!(camp.scrolls, 9_950_000, "9,95 %");
        assert_eq!(camp.nothing, 89_100_000, "89,1 % of crates are empty");
        assert_eq!(camp.total(), Odds::WHOLE, "the three cases are the whole");
        // The ship's table holds the same two rows at the same chances, so the
        // odds are the same — and that is a fact the test states, not a guess.
        assert_eq!(odds(Crate::Ship), camp);
    }

    #[test]
    fn the_odds_agree_with_the_draws_and_with_the_nominal_chances() {
        // Enumerate the three draws on a coarse grid: the counted share must land
        // on `odds`, and the nominal 1 % / 10 % must **not** be reachable as a
        // probability of *getting* the row.
        let steps = 100;
        let mut deployers = 0_u64;
        let mut scrolls = 0_u64;
        for i in 0..steps {
            for j in 0..steps {
                for k in 0..steps {
                    let draws = [i as f32 / steps as f32, j as f32 / steps as f32];
                    let pick = k as f32 / steps as f32;
                    match granted(Crate::Camp, draws, pick) {
                        Some(entry) if entry.item == "supplycampdeployer" => deployers += 1,
                        Some(_) => scrolls += 1,
                        None => {}
                    }
                }
            }
        }
        let total = (steps * steps * steps) as u64;
        // 100 steps over `[0, 1)` put the 1 % threshold between 0 and 1, so the
        // count is exact to one step of the 100: 0,95 % and 9,95 %.
        assert!((deployers as f64 / total as f64 * 100.0 - 0.95).abs() < 0.02, "{deployers}");
        assert!((scrolls as f64 / total as f64 * 100.0 - 9.95).abs() < 0.05, "{scrolls}");
        assert!(deployers + scrolls < total, "most crates are empty");
    }

    #[test]
    fn the_two_tables_the_port_generates_say_the_same_thing() {
        // The content is written once, by `generation::loot::chest_tables`; this
        // module only reads the numbers back to be sure the two agree.
        let generated = crate::generation::loot::chest_tables();
        assert_eq!(generated.len(), 2);
        for held in Crate::BOTH {
            // The delivered name, from the same function the generator uses:
            // `<namespace>/loot_table/<path>.json` (`generation/constants.rs:87-94`,
            // `LOOT_TABLE_DIR = "loot_table"`), never `<namespace>/chests/<path>`.
            let wanted = crate::generation::constants::loot_path(held.table());
            let file = generated
                .iter()
                .find(|file| file.path == wanted)
                .unwrap_or_else(|| panic!("no generated table at {wanted}"));
            let pools = file.json["pools"].as_array().expect("a pool");
            assert_eq!(pools.len(), 1, "one pool, one roll");
            assert_eq!(pools[0]["rolls"].as_f64(), Some(1.0), "rolls 1.0 → one pick");
            assert_eq!(pools[0]["bonus_rolls"].as_f64(), Some(0.0), "no luck bonus");
            let entries = pools[0]["entries"].as_array().expect("two entries");
            assert_eq!(entries.len(), 2);
            let [first, second] = held.entries();
            let named = |entry: &Entry| {
                crate::items::get(entry.item).map(crate::items::full_id).expect("a row")
            };
            let (first_id, second_id) = (named(&first), named(&second));
            assert_eq!(entries[0]["name"].as_str(), Some(first_id.as_str()), "{}", first.source);
            assert_eq!(entries[1]["name"].as_str(), Some(second_id.as_str()), "{}", second.source);
            assert_eq!(
                entries[0]["condition"]["chance"].as_f64(),
                Some(first.chance as f64 / SCALE as f64),
                "{}",
                first.source
            );
            assert_eq!(
                entries[1]["condition"]["chance"].as_f64(),
                Some(second.chance as f64 / SCALE as f64),
                "{}",
                second.source
            );
            assert_eq!(entries[1]["name"].as_str(), Some("minecolonies:scroll_buff"));
            assert_eq!(entries[1]["modifier"][0]["count"].as_f64(), Some(second.count as f64));
            // The `set_name` function: "free", with the deployer's own description.
            let rename = &entries[0]["modifier"][1]["name"];
            assert_eq!(
                rename["translate"].as_str(),
                Some(FREE_NAME),
                "DefaultSupplyLootProvider.java:51"
            );
            assert_eq!(rename["with"][0]["translate"].as_str(), first.description);
        }
    }

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::UnknownItem { item: "a" },
            Refusal::UnparsableItem { field: "name" },
            Refusal::EmptyCount { item: "b" },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("loot_supply.supply."));
        }
        assert_eq!(Refusal::EmptyCount { item: "x" }.to_string(), "loot_supply.supply.empty_count");
    }
}
