//! One arrival, step by step: the price, the level, the body, and where it stands.
//!
//! Java reference: `core/colony/buildings/modules/TavernBuildingModule.java:179-241`
//! (`spawnVisitorInternal` and `spawnVisitor`), the draw it hands to
//! `RecruitmentItemsListener.getRandomRecruitCost` (`:93-108`), and the datapack
//! roll of `CustomVisitorListener.chanceCustomVisitors` (`:280-291`).
//!
//! **Java's order, and every step earns its place.**
//!
//! | # | What | Java | Refuses when |
//! | --- | --- | --- | --- |
//! | 1 | draw a rarity, take its row | `:196-201` | the tier is not in the table |
//! | 2 | create the record; its bed and its home are the tavern | `:202-204` | — |
//! | 3 | seed the skills at `15 + rarity²/2` | `:205` | — |
//! | 4 | build the price stack: add the roll, then clamp to the stack size | `:207-209` | — |
//! | 5 | pick a place: a gate house's `gate` tag, else the gate, then the tavern | `:211-230` | no town hall, `MOVE_IN` off |
//! | 6 | put the price's boots on its feet | `:232-235` | — |
//! | 7 | count it, and add it to the tavern's guest list | `:237-239` | — |
//!
//! Steps 1 and 4 are here, step 5 is here, steps 2, 3, 6 and 7 are the caller's
//! (a record, a skill handler, an equipment slot, a list) — this module decides
//! **what**, and `crate::manager_07::visitors` and `crate::visitors::tavern` own the where.
//! Step 5's refusal is already `manager_07::visitors::spawn`'s
//! (`NoTownHall`, `MoveInDisabled`, `NoArrivalSpace`), so it is not re-asked.
//!
//! **The draw is a gaussian, truncated before it is clamped** (`:96-105`):
//!
//! ```text
//! limit  = 3 * level + 1
//! rarity = (int) gaussian(limit / 2.0, 2.0)     // (int) truncates toward zero
//! if      (rarity <= 0)    rarity = 1
//! else if (rarity >= limit) rarity = limit - 1
//! ```
//!
//! `(int)` truncates toward zero, so `-0.9` becomes `0` and the **first** branch
//! catches it; a draw of exactly `limit` is pushed to `limit - 1`, the highest tier
//! a tavern of that level may reach (which is `band(level).1` as long as
//! `level <= 3`).
//!
//! **Above level 3 the clamp hands out a tier no table has, and Java throws.** At
//! level 4 the clamp is 12 and the table stops at 9
//! (`RecruitmentItemsListener.java:40`): `RECRUIT_COSTS.get(12)` is `null` and the
//! next call is a `NullPointerException` in the middle of a colony tick. The port
//! names it — [`Refusal::TierAbsent`] — which is also the case
//! `TavernBuildingModule.java:197-199` (`if (cost == null) return null;`) was
//! written to catch and can never see.
//!
//! **The roll is added *before* the clamp** (`:208`):
//! `Math.min(maxStackSize, count + nextInt(3))`. For a stackable item the row's own
//! count (45 at tier 1, 5 at tier 9) is under 64, so the clamp never bites. It
//! bites only when the row's item does **not** stack — and then it bites to one
//! item: `min(1, 45 + 2)`. The 45 iron of the cheapest tier and the 5 diamonds of
//! the dearest become the same single non-stackable item the moment the table names
//! one, which is why [`Price::count`] is a number and not the row's.
//!
//! **A custom visitor does not replace the arrival, only the dialogue.**
//! `spawnVisitor` runs to the end either way; `spawnVisitorInternal` then asks
//! `chanceCustomVisitors` and triggers the generic story line **only when it said
//! no** (`:182-187`). [`flavour`] answers which of the two happened, and the twenty
//! story keys are `Constants.MAX_STORY` (`api/util/constant/Constants.java:184`).

use crate::data_listeners::recruitment::{Cost, pick};
use crate::data_listeners::visitors::{Visitor, first_chance};

/// `limit = 3 * buildingLevel + 1` (`:96`).
pub const RARITY_LIMIT_PER_LEVEL: i32 = 3;
/// The `+ 1` of the same line.
pub const RARITY_LIMIT_OFFSET: i32 = 1;
/// `nextInt(3)` on the price stack (`:208`).
pub const COUNT_ROLL_BOUND: i32 = 3;
/// `Constants.MAX_STORY` (`api/util/constant/Constants.java:184`): twenty back
/// stories, `recruitstory1` .. `recruitstory20`.
pub const STORY_COUNT: i32 = 20;
/// The prefix the story keys share (`TavernBuildingModule.java:185`).
pub const STORY_KEY_PREFIX: &str = "com.minecolonies.coremod.gui.chat.recruitstory";

/// Why an arrival could not be priced or placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// An unbuilt tavern has no band to draw from and no `6000 / level` to compute.
    /// Java guards the whole spawn with `getBuildingLevel() > 0` (`:162`).
    NoTavern { level: i32 },
    /// The clamp asked for a tier the table does not contain — Java's
    /// `NullPointerException` at `:106-107` above level 3.
    TierAbsent { rarity: i32 },
    /// A roll outside `nextInt(3)`. A caller can hand in one; Java cannot draw one.
    CountRollOutOfRange { roll: i32 },
    /// A maximum stack size of zero or less, which would clamp every price to
    /// nothing.
    NoStackSize,
}

impl Refusal {
    /// The namespaced name, value included.
    pub fn name(self) -> String {
        match self {
            Self::NoTavern { level } => format!("visitors.arrival.refusal.no_tavern({level})"),
            Self::TierAbsent { rarity } => {
                format!("visitors.arrival.refusal.tier_absent({rarity})")
            }
            Self::CountRollOutOfRange { roll } => {
                format!("visitors.arrival.refusal.count_roll_out_of_range({roll})")
            }
            Self::NoStackSize => "visitors.arrival.refusal.no_stack_size".to_string(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl std::error::Error for Refusal {}

/// What one guest costs once the roll and the clamp are applied (`:207-209`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one row of the table, plus the count the roll produced
pub struct Price {
    /// The row the draw landed on (`RecruitmentItemsListener.java:167-171`).
    pub row: Cost,
    /// What the player must hand over, after `+ nextInt(3)` and the stack clamp.
    pub count: i32,
}

impl Price {
    /// The item asked for (`:207`, `cost.recruitItem()`).
    pub fn item(&self) -> &'static str {
        self.row.item
    }

    /// The boots the guest will wear (`:234`, `cost.boots()`).
    pub fn boots(&self) -> &'static str {
        self.row.boots
    }

    /// The job level its skills are seeded at (`:205`): `15 + rarity²/2`.
    pub fn recruit_level(&self) -> i32 {
        self.row.recruit_level
    }

    /// The tier the draw reached, `1..=9`.
    pub fn rarity(&self) -> i32 {
        self.row.rarity
    }
}

/// The rarity a tavern level reaches for a gaussian draw (`:96-105`).
///
/// `gaussian` is the sample — one `nextGaussian()` of `(limit / 2.0, 2.0)` — handed
/// in so the rule is replayable. The truncation is Java's `(int)`, which rounds
/// **toward zero**: a small negative sample becomes `0` and then tier `1`.
pub fn rarity(level: i32, gaussian: f64) -> Result<i32, Refusal> {
    if level <= 0 {
        return Err(Refusal::NoTavern { level });
    }
    let limit = RARITY_LIMIT_PER_LEVEL
        .saturating_mul(level)
        .saturating_add(RARITY_LIMIT_OFFSET);
    let drawn = gaussian as i32;
    if drawn <= 0 {
        Ok(1)
    } else if drawn >= limit {
        Ok(limit - 1)
    } else {
        Ok(drawn)
    }
}

/// One row of the table, with the price the player will actually be asked for.
///
/// `table` is the pack `crate::data_listeners::recruitment` read; `max_stack` is
/// the item's own maximum stack size, which the caller reads from the registry
/// (`Item.getMaxStackSize()`, `:208`). `count_roll` is the `nextInt(3)`.
pub fn price(
    level: i32,
    gaussian: f64,
    count_roll: i32,
    table: &[Cost],
    max_stack: i32,
) -> Result<Price, Refusal> {
    let rarity = rarity(level, gaussian)?;
    let row = pick(table, rarity).map_err(|_| Refusal::TierAbsent { rarity })?;
    if !(0..COUNT_ROLL_BOUND).contains(&count_roll) {
        return Err(Refusal::CountRollOutOfRange { roll: count_roll });
    }
    if max_stack <= 0 {
        return Err(Refusal::NoStackSize);
    }
    // `:208` — `Math.min(maxStackSize, count + nextInt(3))`.
    let count = max_stack.min(row.count.saturating_add(count_roll));
    Ok(Price { row, count })
}

/// A gate house, as the two things Java asks it (`:212-228`): its block, and the
/// positions tagged `gate` inside its blueprint.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two reads of `getLocationsFromTag(TAG_GATE)`
pub struct Gate {
    /// `getPosition()` of the building (`:221`).
    pub at: [i32; 3],
    /// `getLocationsFromTag(TAG_GATE)` (`:218`), possibly empty.
    pub tags: Vec<[i32; 3]>,
}

impl Gate {
    /// The positions Java draws from: the tagged ones, or the gate house itself
    /// when it has none (`:219-226`).
    pub fn hosts(&self) -> Vec<[i32; 3]> {
        if self.tags.is_empty() {
            vec![self.at]
        } else {
            self.tags.clone()
        }
    }
}

/// Where a guest may appear, in the order the spawn will try (`:211-230`).
///
/// The gate house comes **first** and the tavern last, so a colony with a gate
/// house receives its visitors at the gate; `draw` is the
/// `nextInt(positions.size())` of `:225`. The town hall is appended after this list
/// by `crate::manager_07::visitors::spawn` (`:245-249`), which is why it is not
/// here.
pub fn spawn_positions(tavern: [i32; 3], gate: Option<&Gate>, draw: usize) -> Vec<[i32; 3]> {
    let mut positions = Vec::with_capacity(2);
    if let Some(gate) = gate {
        let hosts = gate.hosts();
        positions.push(hosts[draw % hosts.len()]);
    }
    positions.push(tavern);
    positions
}

/// Which of the two flavours took the roll, and the story line that follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a custom visitor wins the roll, or the generic story is drawn
pub enum Flavour {
    /// No custom visitor took its roll, so the tavern triggers
    /// `recruitstory<n>` with `n = story_roll + 1` (`:184-187`).
    Generic { story_roll: i32 },
    /// The `index`-th visitor of the pack applied itself (`:182`).
    Custom { index: usize },
}

/// `chanceCustomVisitors` and the story line it guards (`:182-187`).
///
/// The two are **exclusive**: Java writes `if (visitorData != null &&
/// !chanceCustomVisitors(visitorData))`, so a custom visitor means no generic
/// story, and the story roll is drawn but thrown away. `rolls` are the draws, one
/// per pack row (`crate::data_listeners::visitors::first_chance`).
pub fn flavour(pack: &[Visitor], rolls: &[f64], story_roll: i32) -> Flavour {
    match first_chance(pack, rolls) {
        Some(index) => Flavour::Custom { index },
        None => Flavour::Generic { story_roll },
    }
}

/// `"com.minecolonies.coremod.gui.chat.recruitstory" + (nextInt(MAX_STORY) + 1)`
/// (`:185`), or `None` for a roll outside `0..20`.
pub fn story_key(roll: i32) -> Option<String> {
    if !(0..STORY_COUNT).contains(&roll) {
        return None;
    }
    Some(format!("{STORY_KEY_PREFIX}{}", roll + 1))
}

impl Flavour {
    /// The story line this flavour carries, if any
    /// (`TavernBuildingModule.java:182-187`): the generic guest's roll becomes
    /// its `recruitstory<n>` key, and a custom guest carries **none** — Java
    /// triggers the interaction only under `!chanceCustomVisitors(...)`
    /// (`:182`), with the key built from the draw at `:185`.
    ///
    /// This is the handover [`flavour`] leaves open: it decides which of the
    /// two happened, this answers what the caller may announce. Attaching the
    /// key to the visitor record (`triggerInteraction`, `:184-186`) is the
    /// caller's host effect, not this pure rule's.
    pub fn story_key(self) -> Option<String> {
        match self {
            // `TavernBuildingModule.java:185`
            Flavour::Generic { story_roll } => story_key(story_roll),
            // `:182` — the custom roll won, so no generic story is drawn.
            Flavour::Custom { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<Cost> {
        (1..=9)
            .map(|rarity| Cost {
                rarity,
                item: if rarity == 1 { "minecraft:iron_ingot" } else { "minecraft:diamond" },
                count: 5 * (10 - rarity),
                recruit_level: 15 + rarity * rarity / 2,
                boots: "minecraft:leather_boots",
            })
            .collect()
    }

    fn visitor(chance: f64) -> Visitor {
        Visitor {
            texture: None,
            name: None,
            story: None,
            chance,
            suffix: None,
            recruit_cost: None,
            gender: None,
            voice_profile: -1,
            primary_skill: None,
            secondary_skill: None,
        }
    }

    #[test]
    fn the_rarity_is_truncated_before_it_is_clamped() {
        // `:96-105`, level 1: limit 4, the band is 1..=3.
        assert_eq!(rarity(1, 0.4), Ok(1), "(int) 0.4 = 0, so the first branch");
        assert_eq!(rarity(1, -0.9), Ok(1), "toward zero: -0.9 becomes 0");
        assert_eq!(rarity(1, 2.9), Ok(2));
        assert_eq!(rarity(1, 3.0), Ok(3));
        assert_eq!(rarity(1, 9.0), Ok(3), "limit - 1");
        assert_eq!(rarity(1, -5.0), Ok(1));
    }

    #[test]
    fn a_higher_tavern_reaches_higher_tiers() {
        assert_eq!(rarity(2, 99.0), Ok(6), "limit 7");
        assert_eq!(rarity(3, 99.0), Ok(9), "limit 10, the whole table");
    }

    #[test]
    fn above_level_three_the_clamp_asks_for_a_tier_no_table_has() {
        // limit = 13 at level 4, so the clamp hands out 12, out of `1..=9`.
        assert_eq!(rarity(4, 99.0), Ok(12), "the draw itself is happy");
        assert_eq!(
            price(4, 99.0, 0, &table(), 64),
            Err(Refusal::TierAbsent { rarity: 12 }),
            "RecruitmentItemsListener.java:106-107 throws here in Java"
        );
        // And a legal row still prices at level 4 when the draw lands low.
        assert!(price(4, 1.0, 0, &table(), 64).is_ok());
    }

    #[test]
    fn an_unbuilt_tavern_has_no_band_at_all() {
        assert_eq!(rarity(0, 1.0), Err(Refusal::NoTavern { level: 0 }));
        assert_eq!(
            price(-1, 1.0, 0, &table(), 64),
            Err(Refusal::NoTavern { level: -1 })
        );
    }

    #[test]
    fn the_roll_is_added_to_the_row_and_then_clamped_to_the_stack_size() {
        // Tier 1 is 45 items (`:144`), and `+ nextInt(3)`.
        assert_eq!(price(1, 0.4, 0, &table(), 64).expect("tier 1").count, 45);
        assert_eq!(price(1, 0.4, 2, &table(), 64).expect("tier 1").count, 47);
        assert_eq!(
            price(1, 0.4, 2, &table(), 16).expect("tier 1").count,
            16,
            "the clamp wins over the roll"
        );
    }

    #[test]
    fn a_non_stackable_row_costs_one_whatever_its_tier() {
        // `min(1, 45 + 2)` and `min(1, 5 + 2)` are both one item.
        let cheap = price(1, 0.4, 2, &table(), 1).expect("tier 1");
        assert_eq!(cheap.count, 1);
        let dear = price(3, 99.0, 2, &table(), 1).expect("tier 9");
        assert_eq!(dear.rarity(), 9);
        assert_eq!(dear.count, 1, "the cheapest and the dearest cost the same sword");
    }

    #[test]
    fn the_price_carries_the_tier_its_level_and_its_boots() {
        let price = price(3, 99.0, 0, &table(), 64).expect("tier 9");
        assert_eq!(price.rarity(), 9);
        assert_eq!(price.recruit_level(), 55, "15 + 81 / 2");
        assert_eq!(price.item(), "minecraft:diamond");
        assert_eq!(price.boots(), "minecraft:leather_boots");
        assert_eq!(price.count, 5, "5 * (10 - 9)");
    }

    #[test]
    fn a_bad_roll_or_a_dead_stack_is_refused_by_name() {
        assert_eq!(
            price(1, 0.4, 3, &table(), 64),
            Err(Refusal::CountRollOutOfRange { roll: 3 })
        );
        assert_eq!(
            price(1, 0.4, -1, &table(), 64),
            Err(Refusal::CountRollOutOfRange { roll: -1 })
        );
        assert_eq!(price(1, 0.4, 0, &table(), 0), Err(Refusal::NoStackSize));
    }

    #[test]
    fn a_guest_arrives_from_the_gate_house_first_and_the_tavern_after() {
        // `:211-230`.
        let gate = Gate {
            at: [10, 64, 10],
            tags: vec![[11, 64, 11], [12, 64, 12]],
        };
        let tavern = [0, 64, 30];
        assert_eq!(
            spawn_positions(tavern, Some(&gate), 1),
            vec![[12, 64, 12], tavern],
            "the gate comes first, the tavern last"
        );
        assert_eq!(
            spawn_positions(tavern, None, 0),
            vec![tavern],
            "no gate house, no detour"
        );
        // The draw is Java's `nextInt(size)`: never out of range, even if a caller
        // hands in a larger number.
        assert_eq!(spawn_positions(tavern, Some(&gate), 5)[0], [12, 64, 12]);
    }

    #[test]
    fn a_gate_house_without_a_gate_tag_is_its_own_door() {
        // `:219-226`.
        let gate = Gate {
            at: [4, 70, 4],
            tags: vec![],
        };
        assert_eq!(gate.hosts(), vec![[4, 70, 4]]);
        assert_eq!(spawn_positions([0, 64, 0], Some(&gate), 0), vec![[4, 70, 4], [0, 64, 0]]);
    }

    #[test]
    fn a_custom_visitor_takes_the_roll_and_the_generic_story_is_never_used() {
        // `:182` — the story is guarded by `!chanceCustomVisitors(...)`.
        let pack = vec![visitor(0.5), visitor(0.9)];
        assert_eq!(
            flavour(&pack, &[0.1, 0.1], 7),
            Flavour::Custom { index: 0 },
            "the first row that wins is the one that applies"
        );
        assert_eq!(
            flavour(&pack, &[0.6, 0.95], 7),
            Flavour::Generic { story_roll: 7 },
            "nobody won, so the generic story line is due"
        );
        assert_eq!(
            flavour(&[], &[], 3),
            Flavour::Generic { story_roll: 3 },
            "an empty pack is a generic visitor every time"
        );
    }

    #[test]
    fn the_story_keys_are_twenty_and_numbered_from_one() {
        // `Constants.java:184`, `TavernBuildingModule.java:185`.
        assert_eq!(story_key(0), Some(format!("{STORY_KEY_PREFIX}1")));
        assert_eq!(story_key(19), Some(format!("{STORY_KEY_PREFIX}20")));
        assert_eq!(story_key(20), None, "nextInt(20) never answers 20");
        assert_eq!(story_key(-1), None);
        assert_eq!(STORY_COUNT, 20);
    }

    #[test]
    fn only_the_generic_flavour_carries_a_story_key() {
        // `TavernBuildingModule.java:182-187`: the key exists only on the
        // `!chanceCustomVisitors` branch, numbered from the generic roll.
        assert_eq!(
            Flavour::Generic { story_roll: 0 }.story_key(),
            Some(format!("{STORY_KEY_PREFIX}1"))
        );
        assert_eq!(
            Flavour::Generic { story_roll: 19 }.story_key(),
            Some(format!("{STORY_KEY_PREFIX}20"))
        );
        assert_eq!(
            Flavour::Custom { index: 0 }.story_key(),
            None,
            "a custom guest took the roll, so no generic story is announced"
        );
        assert_eq!(
            Flavour::Generic { story_roll: 20 }.story_key(),
            None,
            "an out-of-range roll stays refused, as `story_key` already said"
        );
    }
}
