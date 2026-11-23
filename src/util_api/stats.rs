//! `StatisticsConstants` and `StatsUtil`: the 62 things a colony counts, and the
//! key a building files them under.
//!
//! Java reference: `api/util/constant/StatisticsConstants.java` (138 lines, 62
//! `public static final String`s) and `api/util/StatsUtil.java` (148 lines, six
//! methods whose only arithmetic is a string concatenation at `:93`).
//!
//! # What a statistic *is* in this mod
//!
//! An id, a display name and a day:
//!
//! ```text
//! stats["items_crafted_detail;Oak Planks"] -> { 12: 4, 13: 9 }    // per colony day
//! ```
//!
//! The counter itself is [`crate::advancements::stats`] and is **not** repeated here
//! — `Stats::increment_by(id, qty, day)` is the same call `StatsUtil` ends on
//! (`StatsUtil.java:98`). What this file adds is the two things `StatsUtil` owns and
//! that module does not: the **closed list of ids**, and the **`id;display` key**.
//!
//! # The composite key, and the one thing that reads it back
//!
//! `verifyTrackStat`/`trackStatByName` build `statIdentifier + ";" + displayName`
//! (`StatsUtil.java:93`) so that a crafter's "items crafted" can be broken down per
//! item. Java never parses that string — the panel walks the map's keys and splits
//! them in the GUI layer — so [`parse_key`] is the port's own addition, and it names
//! what it cannot do: a key with no separator has an id and **no** display name
//! rather than an empty one, because `"items_crafted"` and `"items_crafted;"` are
//! two different keys in the map.
//!
//! # A Java guard that is missing, and what it costs
//!
//! `trackStatFromFurnace` checks `item != null` (`StatsUtil.java:35`) and then files
//! `item.getHoverName()` and `item.getCount()`. In 1.20.5+ an `ItemStack` is never
//! null — an empty slot holds `ItemStack.EMPTY`, whose name is *Air* and whose count
//! is `0`. So a furnace tick with nothing in the slot writes the key
//! `"items_smelted_detail;Air"` with a quantity of **zero**: harmless to a total,
//! but the id then exists in the map, which means it appears in `getStatTypes()`
//! (`StatisticsManager.java:79-82`) and therefore in the statistics panel of every
//! building that ever ticked with an empty slot.
//!
//! `trackStatByStack` **does** check `stack.isEmpty()` (`:69`), so the two entry
//! points of the same file disagree. The port writes the guard once, as
//! [`should_track`], and takes the stricter of the two.

use crate::advancements::stats as counted;

macro_rules! statistics {
    ($($variant:ident => $id:expr,)*) => {
        /// One `public static final String` of `StatisticsConstants.java`.
        ///
        /// The variant name is the Java constant's name in upper camel case
        /// (`MOBS_KILLED` → `Stat::MobsKilled`), and [`Stat::id`] is its value.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        // exhaustive: the table is a closed list in Java
        pub enum Stat {
            $($variant,)*
        }

        impl Stat {
            /// Every id, in `StatisticsConstants.java` declaration order — which is
            /// also the order the file groups them: colony-wide, then per building.
            pub const ALL: &'static [Stat] = &[$(Stat::$variant,)*];

            /// The id a statistic is filed under.
            pub const fn id(self) -> &'static str {
                match self {
                    $(Stat::$variant => $id,)*
                }
            }
        }
    };
}

statistics! {
    // The nineteen colony-wide counters, `StatisticsConstants.java:8-26`.
    TreeCut => "trees_cut",                       // :8
    Death => counted::DEATH,                      // :9
    Birth => counted::BIRTH,                      // :10
    OresMined => "ores_mined",                    // :11
    BlocksMined => "blocks_mined",                // :12
    BlocksPlaced => "blocks_placed",              // :13
    MobsKilled => "mobs_killed",                  // :14
    ItemsDelivered => counted::ITEMS_DELIVERED,   // :15
    ItemsCrafted => "items_crafted",              // :16
    FoodServed => counted::FOOD_SERVED,           // :17
    CitizensHealed => "citizens_healed",          // :18
    CropsHarvested => "crops_harvested",          // :19
    LandTilled => "land_tilled",                  // :20
    FishCaught => "fish_caught",                  // :21
    BuildBuilt => counted::BUILD_BUILT,           // :22
    BuildUpgraded => counted::BUILD_UPGRADED,     // :23
    BuildRepaired => "build_repaired",            // :24
    BuildRemoved => "build_removed",              // :25
    ItemsCooked => "items_cooked",                // :26

    // The four generic building counters, `:31-34`.
    ItemUsed => "item_used",                      // :31
    ItemObtained => "item_obtained",              // :32
    MobKilled => "mob_killed",                    // :33
    LevelsGained => "levels_gained",              // :34

    // One special building counter, `:39`.
    IntLeveled => "int_leveled",                  // :39

    // The three "detail" counters, `:44`, `:49`, `:63`, `:85`, `:117`.
    ItemsCraftedDetail => "items_crafted_detail", // :44
    ItemsSmeltedDetail => "items_smelted_detail", // :49
    FoodServedDetail => "food_served_detail",     // :63
    ItemsBakedDetail => "items_baked_detail",     // :85
    FoodCookedDetail => "food_cooked_detail",     // :117

    // Husbandry, `:54-55`; guard, `:60`; composting, `:73-74`.
    BreedingAttempts => "breeding_attempts",      // :54
    AnimalsButchered => "animals_butchered",      // :55
    PatrolsStarted => "patrols_started",          // :60
    ItemsComposted => "items_composted",          // :73
    ProductCollected => "product_collected",      // :74

    // Hospital, `:66-67`; florist, `:70`.
    DiseasesTreated => "diseases_treated",        // :66
    NumDiseasesTreated => "num_diseases_treated", // :67
    FlowersPicked => "flowers_picked",            // :70

    // Archery training, `:77-78`; alchemist, `:81-82`.
    ArrowsFired => "arrows_fired",                // :77
    ArrowsHit => "arrows_hit",                    // :78
    ItemsBrewed => "items_brewed",                // :81
    IngredientsHarvested => "ingredients_harvested", // :82

    // Apiary, `:88`; builder, `:91`; cowboy, `:94`.
    ItemsCollected => "items_collected",          // :88
    BlocksPlacedDetail => "blocks_placed_detail", // :91
    MilkingAttempts => "milking_attempts",        // :94

    // Delivery man, `:97-98`; enchanter, `:101-102`.
    DeliveriesMade => "deliveries_made",          // :97
    PickupsMade => "pickups_made",                // :98
    ItemsEnchanted => "items_enchanted",          // :101
    CitizensVisited => "citizens_visited",        // :102

    // Undertaker, `:105-106`; smelter, `:109`; nether miner, `:112-114`.
    GravesDug => "graves_dug",                    // :105
    CitizensResurrected => "citizens_resurrected", // :106
    OresBroken => "ores_broken",                  // :109
    ItemsDiscovered => "items_discovered",        // :112
    TripsCompleted => "trips_completed",          // :113
    MinerDeaths => "miner_deaths",                // :114

    // Teacher, `:120`; tavern, `:123-125`; university, `:128`; stable, `:131-133`.
    LessonsGiven => "lessons_given",              // :120
    NewVisitors => "new_visitors",                // :123
    VisitorsRecruited => counted::VISITORS_RECRUITED, // :124
    VisitorsAbsconded => counted::VISITORS_ABSCONDED,  // :125
    ResearchCompleted => "research_completed",    // :128
    HorsesTrained => "horses_trained",            // :131
    MountsReadied => "mounts_readied",            // :132
    RoundupsCompleted => "roundups_completed",    // :133
}

/// The id of a stat — the same answer as [`Stat::id`], for a caller that has already
/// resolved one out of a saved key.
pub fn from_id(id: &str) -> Option<Stat> {
    Stat::ALL.iter().copied().find(|stat| stat.id() == id)
}

/// The character that joins an id and a display name, `StatsUtil.java:93`
/// (`statIdentifier + ";" + displayName`).
pub const KEY_SEPARATOR: char = ';';

/// The key a detailed statistic is filed under — `StatsUtil.java:93`.
///
/// One concatenation and nothing else: a display name that itself contains a `;` is
/// kept whole, so `stat_key("items_crafted_detail", "a;b")` is
/// `"items_crafted_detail;a;b"` and [`parse_key`] gives back the id and `"a;b"`.
pub fn stat_key(id: &str, display: &str) -> String {
    std::format!("{id}{KEY_SEPARATOR}{display}")
}

/// A key taken apart again: the id, and the display name when there is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two parts, one of which may be absent
pub struct StatKey<'a> {
    /// What is before the first separator.
    pub id: &'a str,
    /// What is after it, or `None` when the key has no separator at all — which is
    /// how the 44 undetailed stats are keyed.
    pub display: Option<&'a str>,
}

/// Split a key at its **first** separator — the reverse of [`stat_key`].
///
/// Java has no such function (the GUI splits the string itself), so this is the
/// port's only addition, and it is deliberately total: no `Result`, because every
/// string is a key. `"items_crafted"` is an id with no display name and
/// `"items_crafted;"` is an id with an **empty** one, and those two are different
/// map entries.
pub fn parse_key(key: &str) -> StatKey<'_> {
    match key.split_once(KEY_SEPARATOR) {
        Some((id, display)) => StatKey {
            id,
            display: Some(display),
        },
        None => StatKey { id: key, display: None },
    }
}

/// Whether a furnace slot is worth counting — the guard `StatsUtil` is missing at
/// `:35` and has at `:69`.
///
/// An empty slot is not a statistic: `ItemStack.EMPTY` has the name *Air* and a
/// count of `0`, so counting it writes a zero under a key nobody asked for, and that
/// key then shows up in the panel. A count of zero is not a statistic either.
pub fn should_track(cell_is_empty: bool, count: i32) -> bool {
    !cell_is_empty && count > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sixty-two ids, and no two of them the same (`StatisticsConstants.java` has
    /// 62 `public static final String`).
    #[test]
    fn the_table_holds_the_sixty_two_ids_and_they_are_distinct() {
        assert_eq!(Stat::ALL.len(), 62);
        let mut ids: Vec<&str> = Stat::ALL.iter().map(|stat| stat.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 62);
        // Every id is a snake_case ASCII word, which is what a save file holds.
        for stat in Stat::ALL {
            let id = stat.id();
            assert!(!id.is_empty(), "{stat:?} has no id");
            assert!(
                id.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{id:?} is not snake_case"
            );
        }
    }

    /// The eight ids that already have a home in
    /// [`crate::advancements::stats`] answer the same string here — one id, one
    /// spelling, two readers.
    #[test]
    fn the_eight_shared_ids_are_the_same_string() {
        assert_eq!(Stat::Death.id(), counted::DEATH);
        assert_eq!(Stat::Birth.id(), counted::BIRTH);
        assert_eq!(Stat::ItemsDelivered.id(), counted::ITEMS_DELIVERED);
        assert_eq!(Stat::FoodServed.id(), counted::FOOD_SERVED);
        assert_eq!(Stat::BuildBuilt.id(), counted::BUILD_BUILT);
        assert_eq!(Stat::BuildUpgraded.id(), counted::BUILD_UPGRADED);
        assert_eq!(Stat::VisitorsRecruited.id(), counted::VISITORS_RECRUITED);
        assert_eq!(Stat::VisitorsAbsconded.id(), counted::VISITORS_ABSCONDED);
    }

    /// A handful of ids checked against the Java lines they are declared on, so a
    /// shifted copy of the table cannot pass.
    #[test]
    fn the_ids_are_the_ones_the_java_lines_declare() {
        assert_eq!(Stat::TreeCut.id(), "trees_cut");
        assert_eq!(Stat::ItemsCraftedDetail.id(), "items_crafted_detail");
        assert_eq!(Stat::ItemsSmeltedDetail.id(), "items_smelted_detail");
        assert_eq!(Stat::NumDiseasesTreated.id(), "num_diseases_treated");
        assert_eq!(Stat::MobKilled.id(), "mob_killed");
        assert_eq!(Stat::MobsKilled.id(), "mobs_killed");
        assert_eq!(Stat::RoundupsCompleted.id(), "roundups_completed");
    }

    /// Reading an id back finds the row, and an unknown id finds nothing.
    #[test]
    fn an_id_reads_back_to_its_row() {
        assert_eq!(from_id("mobs_killed"), Some(Stat::MobsKilled));
        assert_eq!(from_id("mob_killed"), Some(Stat::MobKilled));
        assert_eq!(from_id("MOBS_KILLED"), None);
        assert_eq!(from_id("mobs_killed "), None);
        assert_eq!(from_id(""), None);
        for stat in Stat::ALL {
            assert_eq!(from_id(stat.id()), Some(*stat));
        }
    }

    /// The key is one separator and no escaping (`StatsUtil.java:93`).
    #[test]
    fn the_key_is_the_id_a_separator_and_the_name() {
        assert_eq!(
            stat_key(Stat::ItemsCraftedDetail.id(), "Oak Planks"),
            "items_crafted_detail;Oak Planks"
        );
        assert_eq!(stat_key("items_crafted", ""), "items_crafted;");
        assert_eq!(stat_key("", "x"), ";x");
    }

    /// Reading a key back splits at the **first** separator, so a name with one is
    /// kept whole.
    #[test]
    fn a_key_splits_at_its_first_separator_only() {
        assert_eq!(
            parse_key("items_crafted_detail;Oak Planks"),
            StatKey {
                id: "items_crafted_detail",
                display: Some("Oak Planks"),
            }
        );
        assert_eq!(
            parse_key("items_crafted_detail;a;b"),
            StatKey {
                id: "items_crafted_detail",
                display: Some("a;b"),
            }
        );
        // The two "no name" shapes are different keys and read differently.
        assert_eq!(
            parse_key("items_crafted"),
            StatKey {
                id: "items_crafted",
                display: None,
            }
        );
        assert_eq!(
            parse_key("items_crafted;"),
            StatKey {
                id: "items_crafted",
                display: Some(""),
            }
        );
        assert_eq!(
            parse_key(";"),
            StatKey {
                id: "",
                display: Some(""),
            }
        );
    }

    /// A key made by `stat_key` always reads back to what went in.
    #[test]
    fn the_round_trip_holds_for_every_id() {
        for stat in Stat::ALL {
            let key = stat_key(stat.id(), "Granite");
            let parsed = parse_key(&key);
            assert_eq!(parsed.id, stat.id());
            assert_eq!(parsed.display, Some("Granite"));
        }
    }

    /// The guard: an empty cell is never a statistic, and neither is a zero.
    #[test]
    fn an_empty_cell_and_a_zero_count_are_not_statistics() {
        assert!(should_track(false, 1));
        assert!(should_track(false, 64));
        assert!(!should_track(true, 0));
        // Java's furnace path would count this one, filing "…;Air" with a zero.
        assert!(!should_track(true, 1));
        assert!(!should_track(false, 0));
        assert!(!should_track(false, -1));
    }
}
