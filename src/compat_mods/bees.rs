//! Resourceful Bees: the beekeeper's combs.
//!
//! Java reference: `api/compatibility/resourcefulbees/` — two files, 61 lines:
//! `IBeehiveCompat` (30, one default method) and `ResourcefulBeesCompat` (34,
//! one override).
//!
//! # The only layer whose absent answer is a value, not a "no"
//!
//! `IBeehiveCompat.getCombsFromHive` answers **one `minecraft:honeycomb` stack
//! of `amount`** (`IBeehiveCompat.java:21-26`), and that is the answer whether
//! the mod is there or not: `ResourcefulBeesCompat.getCombsFromHive` has its
//! whole Resourceful Bees branch in a block comment (`:16-29`) and falls through
//! to `IBeehiveCompat.super.getCombsFromHive` (`:31`). So the installed side and
//! the absent side are the same code, and this layer is the one place where
//! "the mod is missing" costs the player **nothing**.
//!
//! What the mod was meant to add is the hive's *own* combs: while
//! `TieredBeehiveTileEntity.hasCombs()` holds, take
//! `getResourceHoneycomb()` out (`:21-25`). That needs the hive's class and its
//! comb NBT layout, neither of which the ported source describes — so the drain
//! is a refusal, and the fallback is the honeycomb Java actually returns.
//!
//! # The call site empties the hive whatever the list says
//!
//! `EntityAIWorkBeekeeper.java:375-382` walks the returned stacks, tracks each as
//! `ITEMS_COLLECTED`, transfers it into the citizen's inventory, and then sets
//! the hive's `LEVEL_HONEY` to `0` (`:380`) — **outside** any test on the list.
//! An empty list therefore still empties the hive. The port returns the Java
//! answer and lets the caller keep that behaviour; it does not add a guard Java
//! does not have.

use super::{Installation, Presence, Refusal, ThirdParty};

/// This layer's mod.
pub const MOD: ThirdParty = ThirdParty::ResourcefulBees;

/// `Items.HONEYCOMB` (`IBeehiveCompat.java:24`): what a hive yields when the
/// layer has nothing better.
pub const HONEYCOMB: &str = "minecraft:honeycomb";

/// One stack the beekeeper collects, as an item id and a count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comb {
    /// The item id (`Items.HONEYCOMB` → `minecraft:honeycomb`).
    pub item: &'static str,
    /// `new ItemStack(item, amount)`'s amount.
    pub count: u32,
}

/// `IBeehiveCompat.getCombsFromHive` (`IBeehiveCompat.java:21-26`): one
/// honeycomb stack of `amount`.
///
/// **`amount == 0` gives an empty list, and Java gives a zero-count stack.** The
/// two are not the same `List`, but they are the same outcome: a zero-count
/// `ItemStack` is empty (`ItemStack.isEmpty`), `StatsUtil.trackStatByStack`
/// records nothing for it, and `InventoryUtils.transferItemStackIntoNextBestSlotInItemHandler`
/// skips it — while Horizon's own `ItemStack::new` refuses a count of zero
/// (`crates/horizon-mod-vocab/src/item/item_stack.rs`, and
/// `src/inventory/engine.rs`, `view_of`). The port keeps the list honest instead
/// of building a stack the engine refuses.
pub fn vanilla_combs(amount: u32) -> Vec<Comb> {
    if amount == 0 {
        return Vec::new();
    }
    vec![Comb {
        item: HONEYCOMB,
        count: amount,
    }]
}

/// `Compatibility.getCombsFromHive(pos, world, amount)`
/// (`Compatibility.java:418-421`) → `beeHiveCompat.getCombsFromHive(...)`.
///
/// Absent, the neutral is [`vanilla_combs`] — the very list Java returns with the
/// mod installed, which is why a caller can use the neutral on `Err` without
/// changing what the beekeeper does.
///
/// **No `amount` here, and that is Java's shape.** `amount` (`:21`) is the
/// *default* implementation's count: the drain the override was written for
/// takes `hive.getResourceHoneycomb()` once per comb the hive holds (`:21-25`)
/// and never reads the caller's amount. A caller that wants the fallback asks
/// [`vanilla_combs(amount)`](vanilla_combs) itself.
///
/// Installed, the drain is a refusal: the hive's combs live in
/// `TieredBeehiveTileEntity`'s own storage (`:19-25`), and the ported source
/// names neither the block entity type nor the NBT layout. `block_entity_data`
/// would hand over the compound (`host/block_entities.rs:56-60`) and
/// `block_entity_type_key_id` its type (`host/keys.rs:126-128`), so the reads
/// exist — the *layout* does not (`MANQUANT.md` §7).
pub fn hive_combs(installation: Installation) -> Result<Vec<Comb>, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NeedsModCode {
            layer: MOD,
            java: "TieredBeehiveTileEntity.hasCombs() / getResourceHoneycomb()",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Installation {
        Installation::scan([MOD.id()])
    }

    #[test]
    fn the_fallback_is_one_honeycomb_stack_of_the_amount() {
        assert_eq!(HONEYCOMB, "minecraft:honeycomb");
        assert_eq!(
            vanilla_combs(3),
            [Comb {
                item: "minecraft:honeycomb",
                count: 3
            }]
        );
        assert_eq!(vanilla_combs(3).len(), 1);
        assert_eq!(vanilla_combs(64)[0].count, 64);
    }

    #[test]
    fn a_zero_amount_gives_an_empty_list_not_an_empty_stack() {
        // Java builds `new ItemStack(Items.HONEYCOMB, 0)`, which is an empty
        // stack; the engine here refuses a zero count, so the list is empty.
        assert!(vanilla_combs(0).is_empty());
        assert_ne!(
            vanilla_combs(0),
            [Comb {
                item: HONEYCOMB,
                count: 0
            }]
        );
    }

    #[test]
    fn the_absent_answer_is_a_list_not_a_no() {
        assert_eq!(hive_combs(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        // `unwrap_or_else` on the neutral is Java's behaviour, unchanged.
        assert_eq!(
            hive_combs(Installation::NONE).unwrap_or_else(|_| vanilla_combs(4)),
            vanilla_combs(4)
        );
    }

    #[test]
    fn with_the_mod_installed_the_hive_drain_is_refused_by_name() {
        match hive_combs(installed()) {
            Err(Refusal::NeedsModCode { layer, java }) => {
                assert_eq!(layer, MOD);
                assert!(java.contains("TieredBeehiveTileEntity"));
            }
            other => panic!("the drain should be refused, got {other:?}"),
        }
    }

    #[test]
    fn installing_the_mod_changes_nothing_the_beekeeper_receives() {
        // The premise of the layer: both sides answer honeycomb, because the
        // override's own branch is commented out (`:16-29`).
        let absent = hive_combs(Installation::NONE).unwrap_or_else(|_| vanilla_combs(5));
        let present = hive_combs(installed()).unwrap_or_else(|_| vanilla_combs(5));
        assert_eq!(absent, present);
        assert_eq!(
            present,
            [Comb {
                item: HONEYCOMB,
                count: 5
            }]
        );
    }

    #[test]
    fn a_hive_answers_with_one_list_whatever_the_install() {
        for installation in [Installation::NONE, installed()] {
            let combs = hive_combs(installation).unwrap_or_else(|_| vanilla_combs(1));
            assert_eq!(combs.len(), 1);
            assert_eq!(combs[0].item, HONEYCOMB);
        }
        assert_eq!(MOD.id(), "resourcefulbees");
    }
}
