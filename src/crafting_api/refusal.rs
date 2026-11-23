//! Why this layer said no, named.
//!
//! `crate::crafting::Refusal` answers *"is this file a recipe?"*. This one
//! answers *"does this grid make that recipe, and if not, which cell is wrong?"* —
//! a different question about a different value, so it is a second enum and not a
//! variant bolted onto the first. The two never mix: a file that cannot be read
//! is [`Refusal::Ingredient`] here, wrapping the file-level answer so the reason
//! survives the trip.
//!
//! **No variant is a `lang` key.** Player-facing text lives in
//! `assets/minecolonies/lang/`, which this module does not own; a name here is
//! namespaced like a registry entry (`crafting.api.refusal.…`) so a log line can
//! never be mistaken for a sentence.

use crate::crafting::Ingredient;

/// Why this layer refused a value or a grid.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The value is not a JSON object, and every reader here starts with one.
    NotAnObject,
    /// A field Java's `GsonHelper` requires is absent.
    MissingField { field: &'static str },
    /// A field holds a JSON kind this port does not read where it reads another.
    WrongType { field: &'static str },
    /// A count a `u32` cannot hold: negative, or beyond 4 294 967 295.
    ///
    /// Java stores `int` and would keep a negative amount until something
    /// compares it (`ItemStorage.java:39`, `:157`); this port refuses the value
    /// at the door instead of carrying a negative amount into a slot count.
    AmountOutOfRange { field: &'static str, found: i64 },
    /// The file-level reading failed: the value is not a recipe, an ingredient,
    /// or an item id this port can parse. The wrapped refusal says which.
    Ingredient(crate::crafting::Refusal),
    /// `minecolonies:counted` with a count of zero or less.
    ///
    /// `CountedIngredient` sets every matching stack's count to it
    /// (`CountedIngredient.java:56-66`), and a stack of count 0 is an empty stack
    /// in Java — an ingredient that admits nothing, silently. No shipped file asks
    /// for it, so this port refuses it by name rather than carrying a blank.
    CountedEmpty { found: i64 },
    /// A grid size outside 1..=3. `IGenericRecipe.getGridSize` documents the
    /// range and the reason: 3 means "not craftable in a 2x2"
    /// (`IGenericRecipe.java:27-36`).
    GridSize { found: u8 },
    /// A grid whose slot count is not `width * width`.
    GridShape { width: u8, slots: usize },
    /// The grid is narrower than the recipe needs: Java picks 2 or 3 from
    /// `canCraftInDimensions(2, 2)` (`GenericRecipe.java:357`).
    GridTooSmall { needs: u8, given: u8 },
    /// Every cell is empty and the recipe wants at least one item.
    GridEmpty,
    /// The recipe declares more inputs than the grid has cells.
    TooManyInputs { inputs: usize, slots: usize },
    /// No cell holds an item any alternative of this input accepts. `wanted` is
    /// [`describe`]'s rendering of the alternatives, so the message names them.
    NoCandidate {
        input: usize,
        wanted: String,
        needs: u32,
    },
    /// A cell accepts one of the alternatives but not in the quantity asked.
    ShortCount {
        input: usize,
        item: String,
        needs: u32,
        has: u32,
    },
    /// Items left in the grid once every input was satisfied: a shapeless match
    /// needs the container to end empty (see `grid.rs`, "the shape rule").
    Leftover { slot: usize, item: String },
}

impl Refusal {
    /// A stable name for logs and tests.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NotAnObject => "crafting.api.refusal.not_an_object",
            Self::MissingField { .. } => "crafting.api.refusal.missing_field",
            Self::WrongType { .. } => "crafting.api.refusal.wrong_type",
            Self::AmountOutOfRange { .. } => "crafting.api.refusal.amount_out_of_range",
            Self::Ingredient(_) => "crafting.api.refusal.bad_ingredient",
            Self::CountedEmpty { .. } => "crafting.api.refusal.counted_empty",
            Self::GridSize { .. } => "crafting.api.refusal.grid_size",
            Self::GridShape { .. } => "crafting.api.refusal.grid_shape",
            Self::GridTooSmall { .. } => "crafting.api.refusal.grid_too_small",
            Self::GridEmpty => "crafting.api.refusal.grid_empty",
            Self::TooManyInputs { .. } => "crafting.api.refusal.too_many_inputs",
            Self::NoCandidate { .. } => "crafting.api.refusal.no_candidate",
            Self::ShortCount { .. } => "crafting.api.refusal.short_count",
            Self::Leftover { .. } => "crafting.api.refusal.leftover",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Self::NotAnObject | Self::GridEmpty => Ok(()),
            Self::MissingField { field } | Self::WrongType { field } => write!(f, " ({field})"),
            Self::AmountOutOfRange { field, found } => write!(f, " ({field} = {found})"),
            Self::Ingredient(found) => write!(f, " ({found})"),
            Self::CountedEmpty { found } => write!(f, " (count = {found})"),
            Self::GridSize { found } => write!(f, " ({found})"),
            Self::GridShape { width, slots } => {
                write!(f, " ({width}x{width} wants {} slots, got {slots})", usize::from(*width) * usize::from(*width))
            }
            Self::GridTooSmall { needs, given } => write!(f, " (needs {needs}, got {given})"),
            Self::TooManyInputs { inputs, slots } => {
                write!(f, " ({inputs} inputs, {slots} slots)")
            }
            Self::NoCandidate {
                input,
                wanted,
                needs,
            } => write!(f, " (input {input} wants {needs} x {wanted})"),
            Self::ShortCount {
                input,
                item,
                needs,
                has,
            } => write!(f, " (input {input} wants {needs} x {item}, the cell holds {has})"),
            Self::Leftover { slot, item } => write!(f, " (slot {slot} keeps {item})"),
        }
    }
}

impl std::error::Error for Refusal {}

/// So a file-level refusal travels through `?` without losing its name.
impl From<crate::crafting::Refusal> for Refusal {
    fn from(found: crate::crafting::Refusal) -> Self {
        Self::Ingredient(found)
    }
}

/// `ingredient` written the way the file that declared it reads.
///
/// This is what a [`Refusal::NoCandidate`] shows a player or a log: the item id,
/// `#tag` for a tag (the id without its `#`, `crate::crafting::ingredient`), the
/// alternatives joined with ` | `, and the two MineColonies kinds under their
/// registry names — `minecolonies:food` with its bounds, because two food ranges
/// are not the same ingredient and a refusal that hid the bounds would name an
/// ingredient nobody can find in the pack.
pub fn describe(ingredient: &Ingredient) -> String {
    match ingredient {
        Ingredient::Any(alternatives) => alternatives
            .iter()
            .map(describe)
            .collect::<Vec<_>>()
            .join(" | "),
        Ingredient::Item(id) => id.to_string(),
        Ingredient::Tag(tag) => format!("#{tag}"),
        Ingredient::Food(range) => {
            let mut bounds = Vec::new();
            if let Some(value) = range.min_healing {
                bounds.push(format!("min-healing={value}"));
            }
            if let Some(value) = range.max_healing {
                bounds.push(format!("max-healing={value}"));
            }
            if let Some(value) = range.min_saturation {
                bounds.push(format!("min-saturation={value}"));
            }
            if let Some(value) = range.max_saturation {
                bounds.push(format!("max-saturation={value}"));
            }
            if bounds.is_empty() {
                "minecolonies:food".to_owned()
            } else {
                format!("minecolonies:food[{}]", bounds.join(","))
            }
        }
        Ingredient::Plant => "minecolonies:plant".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{FoodRange, ItemId};
    use crate::inventory::ItemName;

    fn item(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a valid name"))
    }

    #[test]
    fn every_refusal_has_its_own_name_and_the_namespace() {
        let all = [
            Refusal::NotAnObject,
            Refusal::MissingField { field: "x" },
            Refusal::WrongType { field: "x" },
            Refusal::AmountOutOfRange {
                field: "x",
                found: -1,
            },
            Refusal::Ingredient(crate::crafting::Refusal::NotAnObject),
            Refusal::CountedEmpty { found: 0 },
            Refusal::GridSize { found: 4 },
            Refusal::GridShape {
                width: 2,
                slots: 3,
            },
            Refusal::GridTooSmall { needs: 3, given: 2 },
            Refusal::GridEmpty,
            Refusal::TooManyInputs {
                inputs: 9,
                slots: 4,
            },
            Refusal::NoCandidate {
                input: 0,
                wanted: "x".into(),
                needs: 1,
            },
            Refusal::ShortCount {
                input: 0,
                item: "x".into(),
                needs: 4,
                has: 2,
            },
            Refusal::Leftover {
                slot: 0,
                item: "x".into(),
            },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(
                refusal.name().starts_with("crafting.api.refusal."),
                "{} lost the namespace",
                refusal.name()
            );
            for other in &all[index + 1..] {
                assert_ne!(
                    refusal.name(),
                    other.name(),
                    "two refusals share a name, so a log line cannot tell them apart"
                );
            }
        }
    }

    #[test]
    fn a_refusal_shows_what_it_refused() {
        assert_eq!(
            Refusal::ShortCount {
                input: 2,
                item: "minecraft:oak_planks".into(),
                needs: 4,
                has: 2
            }
            .to_string(),
            "crafting.api.refusal.short_count (input 2 wants 4 x minecraft:oak_planks, the cell holds 2)"
        );
        assert_eq!(
            Refusal::GridTooSmall { needs: 3, given: 2 }.to_string(),
            "crafting.api.refusal.grid_too_small (needs 3, got 2)"
        );
        // The wrapped file-level refusal keeps its own name inside the message.
        let wrapped = Refusal::from(crate::crafting::Refusal::MissingField {
            field: "item",
        });
        assert_eq!(
            wrapped.to_string(),
            "crafting.api.refusal.bad_ingredient (crafting.refusal.missing_field (item))"
        );
    }

    #[test]
    fn describe_writes_each_ingredient_the_way_its_file_does() {
        assert_eq!(describe(&Ingredient::Item(item("minecolonies:soybean"))), "minecolonies:soybean");
        assert_eq!(
            describe(&Ingredient::Tag("forge:chests".into())),
            "#forge:chests"
        );
        assert_eq!(describe(&Ingredient::Plant), "minecolonies:plant");
        assert_eq!(
            describe(&Ingredient::Any(vec![
                Ingredient::Item(item("minecraft:hay_block")),
                Ingredient::Item(item("minecraft:pumpkin")),
            ])),
            "minecraft:hay_block | minecraft:pumpkin"
        );
        assert_eq!(
            describe(&Ingredient::Food(FoodRange::default())),
            "minecolonies:food"
        );
        assert_eq!(
            describe(&Ingredient::Food(FoodRange {
                min_saturation: Some(1.0),
                ..FoodRange::default()
            })),
            "minecolonies:food[min-saturation=1]"
        );
    }
}
