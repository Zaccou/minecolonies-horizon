//! What a hut **counts**, day by day: the statistics module Java attaches to
//! every building (`stats_module`, declared in [`super::modules`]).
//!
//! Java reference: `core/colony/buildings/modules/BuildingStatisticsModule.java`
//! (71 lines) over `core/colony/managers/StatisticsManager.java`, and the
//! three gates of `api/util/StatsUtil.java` that write through it.
//!
//! | Java | Here |
//! | --- | --- |
//! | `statisticsManager` field (`BuildingStatisticsModule.java:19`) | [`BuildingStatistics::stats`] |
//! | `getBuildingStatisticsManager` (`:43-46`) | [`BuildingStatistics::stats`] (accessor) |
//! | `increment` (`:52-58`) | [`BuildingStatistics::increment`] |
//! | `incrementBy` (`:66-72`) | [`BuildingStatistics::increment_by`] |
//! | `serializeNBT` / `deserializeNBT` (`:22-31`) | [`BuildingStatistics::to_compound`] / [`BuildingStatistics::from_compound`] |
//! | `serializeToView` (`:34-37`) | MANQUANT §1 below |
//! | `StatsUtil.trackStat` (`StatsUtil.java:132-146`) | [`track_stat`] |
//! | `StatsUtil.trackStatByName` (`:85-104`) | [`track_stat_by_name`] |
//! | `StatsUtil.trackStatByStack` (`:67-79`) | [`track_stat_by_stack`] |
//!
//! **The day and the draw are parameters, never reads.** Java reads
//! `building.getColony().getDay()` and `MathUtils.RANDOM.nextInt(10)` inside
//! the module (`:54`, `:55`, `:68`, `:69`); a value held here has no colony and
//! no clock behind it, so [`increment`](BuildingStatistics::increment) takes
//! both — `day` is the colony day the caller read, `roll` is the draw in
//! `0..10` the caller made. Nothing here calls a random source.
//!
//! **The dirty flag is a return value.** Java marks the building dirty on a
//! draw of 0 (`increment`, `:55`) or on a draw at most the quantity
//! (`incrementBy`, `:69`); here the same arithmetic answers `true` — « sale »
//! — and the caller, who owns the building, does the marking. A refused count
//! (empty id, zero quantity) answers a [`Refusal`] and marks nothing.
//!
//! **The storage is not repeated.** The counters themselves are
//! [`crate::advancements::stats::Stats`], the module the colony already keeps
//! its totals in; this file adds only what the building module adds to it:
//! the day-and-draw entry points above and the `StatsUtil` gates. Its
//! compound is that module's compound — `stat_manager` records of
//! `{id, stat: [{time, quantity}]}` (`StatisticsManager.java:181-205`) —
//! delegated whole, so the two layers can never spell a key differently.
//!
//! **An absent building is a refusal, not a panic.** Java's gates log and
//! return on a null building (`StatsUtil.java:87-91`, `:134-138`) and on a
//! building with no statistics module (`:97-104`); the port takes the module
//! as an `Option` and answers [`Refusal::NoBuilding`] for `None`, the same
//! choice the rest of `behaviour` makes over a silent no-op.
//!
//! # MANQUANT
//!
//! 1. **`serializeToView` is not ported** (`BuildingStatisticsModule.java:34-37`,
//!    `StatisticsManager.java:104-178`). The packet has no destination in this
//!    crate — `src/manager_06/mod.rs:15-40` already records why — and the
//!    ticket forbids writing that half. [`to_compound`](BuildingStatistics::to_compound)
//!    carries the same counters in the same compound shape.
//! 2. **No `markDirty`.** As above, the dirty answer is returned; there is no
//!    building behind the value to mark.
//! 3. **The display name of a stack is its registry name.** Java files
//!    `stack.getHoverName()` (`StatsUtil.java:77`), a rendered component; the
//!    wire [`ItemStack`](crate::network::common::ItemStack) carries only the
//!    item's name, so [`track_stat_by_stack`] files under that name.
//! 4. **`trackStatFromFurnace`, `trackStatByStackMap` and the `Component`
//!    overload are not ported** (`StatsUtil.java:30-40`, `:47-57`, `:106-119`):
//!    out of this ticket's three gates.

use mod_api::Compound;

use crate::advancements::stats::Stats;
use crate::network::common::ItemStack;

/// The separator `StatsUtil.trackStatByName` joins an id and a display name
/// with (`StatsUtil.java:93`): `statIdentifier + ";" + displayName`.
pub const KEY_SEPARATOR: char = crate::util_api::stats::KEY_SEPARATOR;

/// One hut's counters: the colony-shaped [`Stats`] the module owns, and
/// nothing else — the counted ids are that map's keys, read back through
/// [`ids`](Self::ids).
///
/// Java's one field (`BuildingStatisticsModule.java:19`), a
/// `StatisticsManager` built empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildingStatistics {
    stats: Stats,
}

impl BuildingStatistics {
    /// An empty module: no counter on any day.
    pub fn new() -> BuildingStatistics {
        BuildingStatistics::default()
    }

    /// The counters this module owns (`getBuildingStatisticsManager`,
    /// `BuildingStatisticsModule.java:43-46`).
    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// Each id counted so far (`StatisticsManager.java:79-82`, through
    /// [`Stats::ids`]).
    pub fn ids(&self) -> impl Iterator<Item = &str> + '_ {
        self.stats.ids()
    }

    /// The sum over every day of `id` (`StatisticsManager.java:55-65`); an id
    /// never counted is `0`.
    pub fn total(&self, id: &str) -> i32 {
        self.stats.total(id)
    }

    /// The sum over `from..=to`, both bounds inclusive
    /// (`StatisticsManager.java:67-77`).
    pub fn in_period(&self, id: &str, from: i32, to: i32) -> i32 {
        self.stats.in_period(id, from, to)
    }

    /// `quantity` more of `id` on the colony day `day`, answering whether the
    /// building is now **dirty** — Java's `markDirty()` (`:55`, `:69`).
    ///
    /// The two Java entry points differ only in that answer, and both are
    /// kept: a quantity of **one** follows `increment` (`:52-58`) — dirty
    /// when the draw is `0` — and any other quantity follows `incrementBy`
    /// (`:66-72`) — dirty when the draw is at most the quantity. Callers who
    /// mean Java's `incrementBy(s, 1)` spell it
    /// [`increment_by`](Self::increment_by), where a draw of `1` is dirty.
    ///
    /// `roll` is the caller's `nextInt(10)`, a parameter here and never read
    /// from a random source in this file.
    pub fn increment(
        &mut self,
        id: &str,
        quantity: i32,
        day: i32,
        roll: i32,
    ) -> Result<bool, Refusal> {
        let dirty = if quantity == 1 {
            roll == 0
        } else {
            roll <= quantity
        };
        self.add(id, quantity, day, dirty)
    }

    /// Java's `incrementBy` (`BuildingStatisticsModule.java:66-72`):
    /// `quantity` more of `id` on `day`, dirty when the draw is at most
    /// `quantity` — with no quantity-one exception.
    pub fn increment_by(
        &mut self,
        id: &str,
        quantity: i32,
        day: i32,
        roll: i32,
    ) -> Result<bool, Refusal> {
        self.add(id, quantity, day, roll <= quantity)
    }

    /// The shared write: the count lands in [`Stats`] (whose refusals — an
    /// empty id, a zero quantity — propagate), and the dirty answer computed
    /// by the caller is returned untouched.
    fn add(&mut self, id: &str, quantity: i32, day: i32, dirty: bool) -> Result<bool, Refusal> {
        self.stats.increment_by(id, quantity, day)?;
        Ok(dirty)
    }

    /// `serializeNBT` (`BuildingStatisticsModule.java:28-31`): the counters
    /// under the keys `StatisticsManager` writes —
    /// `stat_manager` → `{id, stat: [{time, quantity}]}` — by delegation to
    /// [`Stats::to_compound`], so the spelling has one source.
    pub fn to_compound(&self) -> Compound {
        self.stats.to_compound()
    }

    /// `deserializeNBT` (`:22-25`): the inverse of
    /// [`to_compound`](Self::to_compound), by delegation to
    /// [`Stats::from_compound`]. A record with no id or no day is dropped
    /// there, as Java drops it.
    pub fn from_compound(data: &Compound) -> BuildingStatistics {
        BuildingStatistics {
            stats: Stats::from_compound(data),
        }
    }
}

/// `StatsUtil.trackStat` (`StatsUtil.java:132-146`): `quantity` more of the
/// bare `id` — no separator, no display name — on the building's counters,
/// dirty as [`increment_by`](BuildingStatistics::increment_by) answers.
///
/// `None` is Java's null building (`:134-138`): [`Refusal::NoBuilding`],
/// never a panic, and nothing counted.
pub fn track_stat(
    building: Option<&mut BuildingStatistics>,
    id: &str,
    quantity: i32,
    day: i32,
    roll: i32,
) -> Result<bool, Refusal> {
    let Some(building) = building else {
        return Err(Refusal::NoBuilding);
    };
    building.increment_by(id, quantity, day, roll)
}

/// `StatsUtil.trackStatByName` (`StatsUtil.java:85-104`): counts `quantity`
/// under the key `id + ";" + display_name` — the one concatenation at `:93`,
/// through [`crate::util_api::stats::stat_key`], the helper that spells it
/// once for the whole crate.
///
/// `None` is Java's null building (`:87-91`): [`Refusal::NoBuilding`].
pub fn track_stat_by_name(
    building: Option<&mut BuildingStatistics>,
    id: &str,
    display_name: &str,
    quantity: i32,
    day: i32,
    roll: i32,
) -> Result<bool, Refusal> {
    let Some(building) = building else {
        return Err(Refusal::NoBuilding);
    };
    let key = crate::util_api::stats::stat_key(id, display_name);
    building.increment_by(&key, quantity, day, roll)
}

/// `StatsUtil.trackStatByStack` (`StatsUtil.java:67-79`): counts `quantity`
/// under `id` detailed by the stack's name, as
/// [`track_stat_by_name`] — Java's `stack.getHoverName()`, here the registry
/// name the wire stack carries (MANQUANT §3).
///
/// An empty stack is refused before anything else, as Java returns at `:71`
/// (`stack.isEmpty()`, here [`ItemStack::is_empty`]):
/// [`Refusal::EmptyStack`], nothing counted. `None` is the null building of
/// the gate it delegates to.
pub fn track_stat_by_stack(
    building: Option<&mut BuildingStatistics>,
    id: &str,
    stack: &ItemStack,
    quantity: i32,
    day: i32,
    roll: i32,
) -> Result<bool, Refusal> {
    if stack.is_empty() {
        return Err(Refusal::EmptyStack);
    }
    track_stat_by_name(building, id, stack.item.as_str(), quantity, day, roll)
}

/// Why a count was refused, named. The first two are this port's own — Java
/// logs and returns where the port refuses by name; the last two are
/// [`crate::advancements::stats::Refusal`]'s, carried through unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Refusal {
    /// No building (or no statistics module on it): Java's null checks at
    /// `StatsUtil.java:87-91` and `:134-138`, and the missing module at
    /// `:97-104`.
    NoBuilding,
    /// An empty stack: `StatsUtil.java:71` (`stack.isEmpty()`), where Java
    /// simply returns.
    EmptyStack,
    /// No stat id at all ([`Stats::increment_by`]).
    EmptyId,
    /// A zero quantity ([`Stats::increment_by`]): it would create a counter
    /// that counts nothing.
    EmptyQuantity,
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like the rest of
    /// `behaviour`.
    pub fn name(self) -> &'static str {
        match self {
            Self::NoBuilding => "building.behaviour.stats.refusal.no_building",
            Self::EmptyStack => "building.behaviour.stats.refusal.empty_stack",
            Self::EmptyId => "building.behaviour.stats.refusal.empty_id",
            Self::EmptyQuantity => "building.behaviour.stats.refusal.empty_quantity",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

impl From<crate::advancements::stats::Refusal> for Refusal {
    fn from(refusal: crate::advancements::stats::Refusal) -> Refusal {
        match refusal {
            crate::advancements::stats::Refusal::EmptyId => Refusal::EmptyId,
            crate::advancements::stats::Refusal::EmptyQuantity => Refusal::EmptyQuantity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stack of coal, `count` high — the item `track_stat_by_stack` files.
    fn coal(count: i32) -> ItemStack {
        ItemStack::new("minecraft:coal", count).expect("a literal item name parses")
    }

    /// Two increments on the same colony day add up, and the total sums
    /// them (`StatisticsManager.java:47-51`, `:55-65`).
    #[test]
    fn two_increments_on_the_same_day_add_up_in_the_total() {
        let mut module = BuildingStatistics::new();
        module.increment("trees_cut", 1, 5, 5).expect("counted");
        module.increment("trees_cut", 1, 5, 5).expect("counted");
        assert_eq!(module.total("trees_cut"), 2);
        assert_eq!(module.in_period("trees_cut", 5, 5), 2);
        assert_eq!(module.ids().collect::<Vec<_>>(), ["trees_cut"]);
    }

    /// An increment on another day leaves the asked period alone and grows
    /// only the total.
    #[test]
    fn an_increment_on_another_day_does_not_touch_the_asked_period() {
        let mut module = BuildingStatistics::new();
        module.increment("trees_cut", 1, 5, 5).expect("counted");
        module.increment("trees_cut", 1, 9, 5).expect("counted");
        assert_eq!(module.in_period("trees_cut", 5, 5), 1);
        assert_eq!(module.total("trees_cut"), 2);
    }

    /// The period is inclusive at both bounds (`StatisticsManager.java:67-77`):
    /// the first and last day asked for both count.
    #[test]
    fn the_period_is_inclusive_at_both_bounds() {
        let mut module = BuildingStatistics::new();
        for day in [2, 3, 4] {
            module.increment("trees_cut", 1, day, 5).expect("counted");
        }
        assert_eq!(module.in_period("trees_cut", 2, 4), 3);
        assert_eq!(module.in_period("trees_cut", 2, 2), 1);
        assert_eq!(module.in_period("trees_cut", 4, 4), 1);
        assert_eq!(module.in_period("trees_cut", 3, 3), 1);
        assert_eq!(module.in_period("trees_cut", 5, 9), 0);
    }

    /// `increment` is dirty only on a draw of 0 (`:55`): 0 marks, 5 does not —
    /// and a draw of 1, dirty for `incrementBy(..., 1)`, is clean here.
    #[test]
    fn increment_is_dirty_only_on_a_draw_of_zero() {
        let mut module = BuildingStatistics::new();
        assert_eq!(module.increment("a", 1, 1, 0), Ok(true));
        assert_eq!(module.increment("a", 1, 1, 5), Ok(false));
        assert_eq!(module.increment("a", 1, 1, 1), Ok(false));
    }

    /// `incrementBy` is dirty when the draw is at most the quantity
    /// (`:69`): a draw of 5 against a quantity of 3 is clean, a draw of 3 is
    /// dirty.
    #[test]
    fn increment_by_is_dirty_when_the_draw_is_at_most_the_quantity() {
        let mut module = BuildingStatistics::new();
        assert_eq!(module.increment_by("a", 3, 1, 5), Ok(false));
        assert_eq!(module.increment_by("a", 3, 1, 3), Ok(true));
        assert_eq!(module.total("a"), 6);
    }

    /// `trackStat` files under the bare id (`StatsUtil.java:144`), never
    /// under a detailed key.
    #[test]
    fn track_stat_files_under_the_bare_id() {
        let mut module = BuildingStatistics::new();
        track_stat(Some(&mut module), "mob_killed", 2, 7, 9).expect("counted");
        assert_eq!(module.total("mob_killed"), 2);
        assert_eq!(module.ids().collect::<Vec<_>>(), ["mob_killed"]);
    }

    /// `trackStatByName`'s key is exactly `id;displayName` (`:93`).
    #[test]
    fn track_stat_by_name_files_under_id_semicolon_name() {
        let mut module = BuildingStatistics::new();
        track_stat_by_name(
            Some(&mut module),
            "items_crafted_detail",
            "Oak Planks",
            4,
            7,
            9,
        )
        .expect("counted");
        assert_eq!(module.total("items_crafted_detail;Oak Planks"), 4);
        assert_eq!(module.total("items_crafted_detail"), 0);
        assert_eq!(
            module.ids().collect::<Vec<_>>(),
            ["items_crafted_detail;Oak Planks"]
        );
    }

    /// A non-empty stack is filed by name, like `trackStatByName` (`:77`).
    #[test]
    fn track_stat_by_stack_files_a_stack_by_its_name() {
        let mut module = BuildingStatistics::new();
        track_stat_by_stack(Some(&mut module), "items_smelted_detail", &coal(5), 5, 3, 9)
            .expect("counted");
        assert_eq!(module.total("items_smelted_detail;minecraft:coal"), 5);
    }

    /// An empty stack is refused and counts nothing (`:71`).
    #[test]
    fn an_empty_stack_is_refused_and_counts_nothing() {
        let mut module = BuildingStatistics::new();
        assert_eq!(
            track_stat_by_stack(Some(&mut module), "items_smelted_detail", &coal(0), 5, 3, 0),
            Err(Refusal::EmptyStack)
        );
        assert_eq!(module.total("items_smelted_detail;minecraft:coal"), 0);
        assert_eq!(module.ids().count(), 0);
    }

    /// No building is a named refusal for every gate, never a panic
    /// (`StatsUtil.java:87-91`, `:134-138`).
    #[test]
    fn an_absent_building_is_a_named_refusal_never_a_panic() {
        assert_eq!(track_stat(None, "a", 1, 1, 0), Err(Refusal::NoBuilding));
        assert_eq!(
            track_stat_by_name(None, "a", "x", 1, 1, 0),
            Err(Refusal::NoBuilding)
        );
        assert_eq!(
            track_stat_by_stack(None, "a", &coal(1), 1, 1, 0),
            Err(Refusal::NoBuilding)
        );
    }

    /// The compound read back carries the same counters: same totals, same
    /// period, same ids — under the keys `StatisticsManager` writes.
    #[test]
    fn the_compound_read_back_gives_the_same_totals() {
        let mut module = BuildingStatistics::new();
        module.increment("trees_cut", 1, 2, 5).expect("counted");
        module
            .increment_by("items_crafted_detail;Oak Planks", 4, 3, 9)
            .expect("counted");

        let compound = module.to_compound();
        assert!(compound.get(&"stat_manager".into()).is_some());

        let restored = BuildingStatistics::from_compound(&compound);
        assert_eq!(restored.total("trees_cut"), 1);
        assert_eq!(restored.total("items_crafted_detail;Oak Planks"), 4);
        assert_eq!(
            restored.in_period("items_crafted_detail;Oak Planks", 3, 3),
            4
        );
        assert_eq!(restored, module);
    }
}
