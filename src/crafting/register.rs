//! The two names the mod's own recipe files write, and nothing else since the declaration
//! moved to `src/recipes_custom/`.
//!
//! **What these names are.** Horizon resolves a recipe file's `type` to a registered
//! serializer before anything else, and Java registers exactly this much
//! (`apiimp/initializer/ModRecipeSerializerInitializer.java:19-25`):
//!
//! | Name | Serializer | Its recipe type |
//! | --- | --- | --- |
//! | `minecolonies:composting` | `CompostRecipe.Serializer` | `minecolonies:composting` — its **own** type (`:22`) |
//! | `minecolonies:zero_waste` | `ZeroWasteRecipe.Serializer` | `minecraft:crafting` — none of its own, it extends `ShapelessRecipe` (`:24`) |
//!
//! **This file declares nothing any more.** It used to register both names raw
//! (`register_raw_recipe_serializer` keeps each file's JSON as text and matches nothing,
//! `parts/recipe_serializers.rs:36-52`). `src/recipes_custom/mod.rs` declares the same two
//! names with the decoders that carry the Java rules, and `Hooks::register` (`src/lib.rs`)
//! calls it: two declarations of one name are refused by the engine at startup
//! (`horizon-mod-api/src/parts/crafting_recipes.rs:12-17`, `:40-46`), so only one of the two
//! modules may declare them, and it is the one that validates the files.
//!
//! The constants stay because the names are also what `src/recipes_content/excluded.rs`
//! checks, and they have one source: `src/recipes_custom/mod.rs`. What a decoded file still
//! lacks is written down in `src/crafting/MANQUANT.md`.

pub use crate::recipes_custom::{CRAFTING, COMPOSTING, ZERO_WASTE};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::Kind;

    #[test]
    fn the_two_serializers_do_not_share_a_recipe_type() {
        assert_ne!(
            COMPOSTING, CRAFTING,
            "composting declares a type of its own: ModRecipeSerializerInitializer.java:22"
        );
        assert!(
            !Kind::Composting.craftable(),
            "and that is why it has no crafting behaviour to give"
        );
        assert!(Kind::ZeroWaste.craftable());
    }
}
