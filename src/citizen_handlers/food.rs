//! What a citizen ate lately, and what that is worth to its happiness.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenFoodHandler.java`
//! (77 lines, 10 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenFoodHandler.java` (177 lines: the queue at `:46`, the stats at
//! `:112-129`, the disease half at `:163-170`, the codec at `:138-160`).
//!
//! **A ten-item ring, and the count is the only state.** `EvictingQueue.create(10)`
//! (`:36`, `:46`) drops the oldest meal when the eleventh arrives; there is no
//! timestamp, no decay, no day boundary. Two rules hang off "is it full yet":
//! the four chat complaints (`:74-80`, which need a player to talk to) and
//! [`History::full`], which gates the disease modifier.
//!
//! **Two indices, and they disagree on purpose.** [`History::index_of`] walks the
//! queue from the oldest and keeps the **last** match (`:99-108`), so a citizen
//! that ate bread at positions 2 and 8 answers `8`; [`History::last`] answers the
//! most recent meal whatever it was (`:84-92`). `checkLastEaten` returning `-1`
//! is `None` here: a missing item and an empty queue are the same "no".
//!
//! **Diversity has a floor of one, and poor diversity makes disease *likelier*.**
//! `Math.max(1, uniqueFoods.size())` (`:126`) is what stops a division by zero in
//! [`History::disease_modifier`], whose `min(2.5, 5 / diversity)` (`:169`) turns
//! `1.25 × base` for one food into `0.25 × base` for ten. A full queue that never
//! varied is a citizen that falls ill more, not less — and an **empty** queue
//! changes nothing at all, because Java returns the base first (`:165-168`).
//!
//! **"MineColonies food" is a tier, and the crops do not have one.** Java asks
//! `item instanceof IMinecoloniesFoodItem` (`:120`); the port asks the content
//! table, where the sixty dishes and four breads carry a tier and the fifteen
//! crops do not ([`crate::items::food`]). So a tomato counts towards diversity and
//! never towards quality, which is the same asymmetry Java has.
//!
//! **Saved as names, read back as names.** `lastfoods` is a list of registry
//! strings (`:140-159`). Java resolves each one and drops the ones the registry
//! no longer knows (`:143-147`, `Items.AIR`); the port keeps the text and lets the
//! host resolve it, because dropping it would make the same save decay further on
//! every load. A name the engine cannot parse, though, is refused
//! ([`Refusal::BadItem`]) instead of being written back into a slot nothing can
//! ever read.

use std::collections::VecDeque;

use mod_api::{Compound, Tag};

use crate::citizens::happiness::disease::{DIET_HALF, DIVERSITY_CAP, DIVERSITY_FACTOR};
use crate::inventory::ItemName;

/// `FOOD_QUEUE_SIZE` (`:36`): ten meals, and the eleventh evicts the first.
pub const QUEUE_SIZE: usize = 10;

/// `TAG_LAST_FOODS` (`NbtTagConstants.java:761`). Java's spelling, one word.
pub const KEY_LAST_FOODS: &str = "lastfoods";

/// The `Math.max(1, ...)` of `:126`: an empty history has a diversity of one.
pub const DIVERSITY_FLOOR: usize = 1;

/// Why a saved food history cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `lastfoods` is not a list, or holds something that is not a string.
    Field { key: &'static str },
    /// A name no engine can parse. Java would have resolved it to `Items.AIR`
    /// and dropped it; the port refuses the file instead of writing a slot that
    /// can never resolve.
    BadItem { name: String },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::Field { .. } => "citizen_handlers.refusal.field",
            Refusal::BadItem { .. } => "citizen_handlers.refusal.bad_item",
        }
    }
}

/// `CitizenFoodHandler.CitizenFoodStats`: how varied the diet is and how much of
/// it was the mod's own food.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Stats {
    /// Distinct meals, floored at [`DIVERSITY_FLOOR`].
    pub diversity: usize,
    /// Meals with a tier, repetitions counted (`:118-123`).
    pub quality: usize,
}

/// The last ten meals, oldest first — `EvictingQueue<Item>` (`:46`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct History {
    foods: VecDeque<ItemName>,
}

impl History {
    pub fn new() -> History {
        History::default()
    }

    pub fn len(&self) -> usize {
        self.foods.len()
    }

    pub fn is_empty(&self) -> bool {
        self.foods.is_empty()
    }

    /// `hasFullFoodHistory` (`:132-135`): ten meals, no more and no fewer.
    pub fn full(&self) -> bool {
        self.foods.len() >= QUEUE_SIZE
    }

    /// `addLastEaten` (`:68-81`), without the four chat lines.
    pub fn add(&mut self, item: ItemName) {
        if self.foods.len() == QUEUE_SIZE {
            self.foods.pop_front();
        }
        self.foods.push_back(item);
    }

    /// `getLastEaten` (`:83-92`): the most recent meal.
    pub fn last(&self) -> Option<&ItemName> {
        self.foods.back()
    }

    /// `checkLastEaten` (`:94-109`): the index of the **most recent** occurrence,
    /// `None` for Java's `-1`.
    pub fn index_of(&self, item: &ItemName) -> Option<usize> {
        self.foods.iter().rposition(|eaten| eaten == item)
    }

    /// `getFoodHappinessStats` (`:111-129`), recomputed rather than cached: the
    /// port's `Modifier` already drops its cache for the same reason.
    pub fn stats(&self) -> Stats {
        let mut unique: Vec<&ItemName> = Vec::new();
        let mut quality = 0;
        for food in &self.foods {
            if !unique.contains(&food) {
                unique.push(food);
            }
            if is_quality(food) {
                quality += 1;
            }
        }
        Stats {
            diversity: unique.len().max(DIVERSITY_FLOOR),
            quality,
        }
    }

    /// `getDiseaseModifier` (`:162-170`): a short history or a `0` base answers
    /// the base unchanged; a full one scales it by `0.5 · min(2.5, 5/diversity)`.
    pub fn disease_modifier(&self, base: f64) -> f64 {
        if !self.full() || base == 0.0 {
            return base;
        }
        base * DIET_HALF * DIVERSITY_CAP.min(DIVERSITY_FACTOR / self.stats().diversity as f64)
    }

    /// `getLastEatenFoods` (`:172-176`): a copy, oldest first.
    pub fn foods(&self) -> impl Iterator<Item = &ItemName> {
        self.foods.iter()
    }

    /// `write` (`:151-160`): one string per meal, under `lastfoods`.
    pub fn to_compound(&self) -> Compound {
        let names: Vec<String> = self
            .foods
            .iter()
            .map(|food| food.as_str().to_owned())
            .collect();
        Compound::from([(
            KEY_LAST_FOODS.into(),
            crate::network::common::texts(&names),
        )])
    }

    /// `read` (`:137-149`). An absent key is an empty history — `getList` answers
    /// an empty list, and a citizen that never ate has no key worth writing.
    pub fn from_compound(data: &Compound) -> Result<History, Refusal> {
        let Some(tag) = data.get(&KEY_LAST_FOODS.into()) else {
            return Ok(History::new());
        };
        let Tag::List(entries) = tag else {
            return Err(Refusal::Field {
                key: KEY_LAST_FOODS,
            });
        };
        let mut history = History::new();
        for entry in entries {
            let Tag::String(text) = entry else {
                return Err(Refusal::Field {
                    key: KEY_LAST_FOODS,
                });
            };
            let name = text.to_string_lossy();
            let item = ItemName::new(&name).ok_or(Refusal::BadItem { name })?;
            history.add(item);
        }
        Ok(history)
    }
}

/// `item instanceof IMinecoloniesFoodItem` (`:120`), asked of the content table:
/// a mod food with a tier is one, a crop is not.
pub fn is_quality(item: &ItemName) -> bool {
    let Some(path) = item.as_str().strip_prefix("minecolonies:") else {
        return false;
    };
    crate::items::food::of(path).is_some_and(|food| food.tier.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("a valid registry name")
    }

    fn eaten(names: &[&str]) -> History {
        let mut history = History::new();
        for name in names {
            history.add(item(name));
        }
        history
    }

    #[test]
    fn the_eleventh_meal_evicts_the_first_and_the_queue_never_grows() {
        let mut history = History::new();
        for index in 0..12 {
            history.add(item(&format!("minecraft:food{index}")));
        }
        assert_eq!(history.len(), QUEUE_SIZE);
        assert!(history.full());
        assert_eq!(history.index_of(&item("minecraft:food0")), None);
        assert_eq!(
            history.index_of(&item("minecraft:food11")),
            Some(QUEUE_SIZE - 1)
        );
    }

    #[test]
    fn the_last_meal_is_the_most_recent_and_an_empty_history_has_none() {
        assert_eq!(History::new().last(), None);
        let history = eaten(&["minecraft:bread", "minecolonies:tomato"]);
        assert_eq!(history.last(), Some(&item("minecolonies:tomato")));
    }

    #[test]
    fn a_repeated_meal_answers_its_most_recent_position() {
        let history = eaten(&[
            "minecraft:bread",
            "minecraft:apple",
            "minecraft:bread",
            "minecolonies:tomato",
        ]);
        assert_eq!(history.index_of(&item("minecraft:bread")), Some(2), ":105");
        assert_eq!(history.index_of(&item("minecraft:apple")), Some(1));
        assert_eq!(history.index_of(&item("minecraft:carrot")), None, "Java -1");
    }

    #[test]
    fn diversity_counts_distinct_meals_and_quality_counts_the_tiered_ones() {
        let history = eaten(&[
            "mineplanter:wrong", // not a real item, and not quality
            "minecolonies:tomato",
            "minecolonies:tomato",
            "minecolonies:manchet_bread",
        ]);
        let stats = history.stats();
        assert_eq!(stats.diversity, 3, "three distinct names");
        assert_eq!(stats.quality, 1, "the bread only: a tomato is a crop");
        assert_eq!(
            History::new().stats().diversity,
            DIVERSITY_FLOOR,
            "Math.max(1, 0)"
        );
    }

    #[test]
    fn only_a_full_history_and_a_non_zero_base_move_the_disease_chance() {
        let base = 0.8;
        assert_eq!(eaten(&["minecolonies:tomato"]).disease_modifier(base), base);
        assert_eq!(
            eaten(&["minecolonies:tomato"; 10]).disease_modifier(0.0),
            0.0,
            ":165 returns a zero base untouched"
        );

        // Ten identical meals: diversity 1, so 5/1 is capped at 2.5 and a poor
        // diet makes the citizen *likelier* to fall ill.
        let poor = eaten(&["minecolonies:tomato"; 10]).disease_modifier(base);
        assert!((poor - base * 0.5 * DIVERSITY_CAP).abs() < 1e-12, "{poor}");

        // Ten different meals: 5/10 = 0.5, and the chance is a quarter of base.
        let varied = eaten(&[
            "minecolonies:tomato",
            "minecolonies:manchet_bread",
            "minecolonies:fried_rice",
            "minecolonies:apple_pie",
            "minecolonies:pottage",
            "minecolonies:mint_tea",
            "minecolonies:cheddar_cheese",
            "minecolonies:muffin",
            "minecolonies:corn",
            "minecolonies:rice",
        ])
        .disease_modifier(base);
        assert!((varied - base * 0.25).abs() < 1e-12, "{varied}");
    }

    #[test]
    fn the_codec_keeps_the_order_and_an_absent_key_is_an_empty_history() {
        let history = eaten(&["minecraft:bread", "minecolonies:tomato"]);
        let saved = history.to_compound();
        assert_eq!(History::from_compound(&saved), Ok(history));
        assert_eq!(
            History::from_compound(&Compound::new()),
            Ok(History::new()),
            "getList answers empty"
        );
    }

    #[test]
    fn a_broken_list_or_an_unparseable_name_is_refused_not_dropped() {
        let not_a_list = Compound::from([(KEY_LAST_FOODS.into(), Tag::Int(3))]);
        assert_eq!(
            History::from_compound(&not_a_list),
            Err(Refusal::Field {
                key: KEY_LAST_FOODS
            })
        );

        let not_a_string = Compound::from([(
            KEY_LAST_FOODS.into(),
            Tag::List(vec![Tag::Int(1)]),
        )]);
        assert_eq!(
            History::from_compound(&not_a_string),
            Err(Refusal::Field {
                key: KEY_LAST_FOODS
            })
        );

        let bad = Compound::from([(
            KEY_LAST_FOODS.into(),
            Tag::List(vec![crate::network::common::text("not an id")]),
        )]);
        match History::from_compound(&bad) {
            Err(Refusal::BadItem { name }) => assert_eq!(name, "not an id"),
            other => panic!("expected BadItem, got {other:?}"),
        }
    }
}
