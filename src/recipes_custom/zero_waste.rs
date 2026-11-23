//! `minecolonies:zero_waste` tel que le moteur le voit : un sérialiseur **lu seulement**, et la
//! règle du Java qui va avec.
//!
//! Java référence : `api/crafting/ZeroWasteRecipe.java` (la recette, son sérialiseur et son
//! constructeur de datagen), `apiimp/initializer/ModRecipeSerializerInitializer.java:24`
//! (l'enregistrement), `core/generation/` (le datagen qui écrit `soy_milk.json`).
//!
//! **Ce que la recette est.** Une `ShapelessRecipe` (`ZeroWasteRecipe.java:38`) dont une seule
//! méthode change : `getRemainingItems` remplit **tous** les emplacements avec
//! `ItemStack.EMPTY` (`:47-54`). La bouteille d'eau part, le lait de soja arrive, et l'établi ne
//! rend **rien** — là où une recette sans forme de la vanille rendrait la bouteille vide. C'est
//! toute la raison d'être du type, et c'est ce que [`crate::crafting::ZeroWaste::remainders`]
//! porte, avec ses règles de forme (`ShapelessRecipe.matches` : autant d'items que d'ingrédients,
//! puis un appariement un pour un).
//!
//! **Son type de recette est celui de la vanille.** Java enregistre un *sérialiseur*
//! (`ModRecipeSerializerInitializer.java:24`) et aucun `RecipeType` : `ShapelessRecipe.getType()`
//! répond déjà `RecipeType.CRAFTING` (`:56-61` renvoie le sérialiseur, pas un type). C'est
//! pourquoi `super::CRAFTING` est `minecraft:crafting`.
//!
//! **Pourquoi « lu seulement » ici alors que Java sait le fabriquer.** L'API permet d'enregistrer
//! un type fabriqué (`parts/crafting_recipes.rs:159-170`) mais pas d'y nommer des items :
//!
//! - `decode`, `matches` et `assemble` ne reçoivent qu'une valeur, un `CraftingGrid` et du JSON
//!   — **aucun `Host`** (`.../parts/crafting_recipes.rs:86-94`) ;
//! - `ItemKey` est opaque (`.../src/item/types.rs:35`, `pub struct ItemKey(pub(crate) u32)`) :
//!   rien ne rend le nom d'un item, donc rien ne compare une cellule de grille à un id de fichier ;
//! - la seule résolution d'id offerte à un mod est `Registrar::item_key`
//!   (`horizon-mod-api/src/parts/items.rs:1891-1904`), appelable **au démarrage seulement** — y
//!   graver les trois ids de `soy_milk` mettrait du contenu dans du code.
//!
//! Le type est donc déclaré et **validé** ici, et la fabrication reste à la porte : c'est
//! `MANQUANT.md` §1 de ce dossier, avec la signature proposée. Deux autres raisons, côté moteur,
//! disent la même chose : `Recipes::from_resolved` range tout `type` hors `minecraft:` dans
//! `by_type` **avant** de lire la recette (`crates/horizon-client/src/crafting.rs:1637-1642`), et
//! un type de mod rend `RecipeLookupError::NotMatchable`
//! (`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/notes.rs:2209`).

use crate::crafting::{Refusal, ZeroWaste};
use mod_api::serde_json::Value as Json;
use mod_api::{CraftingRecipeCodec, RecipeSerializer};

/// Le sérialiseur de `minecolonies:zero_waste`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ZeroWasteKind;

/// Un refus nommé, pour un message de chargement : `crafting.refusal.…` puis la valeur
/// (`Refusal::Display`, `src/crafting/mod.rs:185-201`).
fn refusal(refusal: Refusal) -> String {
    refusal.to_string()
}

/// Le fichier, validé et typé par les règles du Java ([`ZeroWaste::parse`]).
///
/// `result` est lu comme `ShapedRecipe.itemStackFromJson`
/// (`ZeroWasteRecipe.java:70`) : un objet `{"item": …}` — le format 1.21 de MineColonies, pas le
/// `id` de 26.3. `ingredients` est une liste d'ingrédients (`:71-76`).
pub fn parse(json: &str) -> Result<ZeroWaste, String> {
    let value: Json = mod_api::serde_json::from_str(json)
        .map_err(|error| format!("crafting.refusal.not_an_object: {error}"))?;
    ZeroWaste::parse(&value).map_err(refusal)
}

impl RecipeSerializer for ZeroWasteKind {
    /// Le fichier tel qu'il est écrit ; la valeur typée est [`crate::crafting::ZeroWaste`].
    type Value = String;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        parse(json)?;
        Ok(json.to_owned())
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        parse(value)?;
        Ok(value.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{ItemId, NoFacts};
    use std::path::PathBuf;

    const PACK: &str = "data/minecolonies/recipe";
    const HELD: &str = "recettes-custom";

    fn read_held(name: &str) -> String {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for dir in [root.join(HELD), root.join(PACK)] {
            let path = dir.join(name);
            if path.is_file() {
                return std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            }
        }
        panic!("{name} introuvable dans {HELD}/ ou {PACK}/");
    }

    fn item(id: &str) -> ItemId {
        ItemId::parse("item", id).expect("un id littéral de test se lit")
    }

    #[test]
    fn the_shipped_soy_milk_file_keeps_its_two_inputs_and_its_result() {
        let text = read_held("soy_milk.json");
        let recipe = parse(&text).unwrap_or_else(|error| panic!("soy_milk.json: {error}"));
        assert_eq!(recipe.ingredients.len(), 2, "ZeroWasteRecipe.java:71-76");
        assert_eq!(recipe.result, item("minecolonies:large_soy_milk_bottle"));
        assert_eq!(recipe.count, 1, "pas de `count` veut dire un (`:70`)");
    }

    #[test]
    fn the_grid_keeps_nothing_which_is_the_whole_point_of_the_type() {
        // `getRemainingItems` écrase chaque case avec `ItemStack.EMPTY`
        // (`ZeroWasteRecipe.java:49-53`) : une recette sans forme de la vanille rendrait la
        // bouteille d'eau vide, celle-ci ne rend rien.
        let text = read_held("soy_milk.json");
        let recipe = parse(&text).expect("soy_milk.json");
        assert_eq!(
            recipe.remainders(),
            vec![None, None],
            "une case vide par ingrédient, aucun item rendu"
        );
    }

    #[test]
    fn a_shapeless_grid_of_the_two_items_matches_and_a_longer_one_does_not() {
        // `ShapelessRecipe.matches` : autant d'items que d'ingrédients, appariement un pour un.
        let text = read_held("soy_milk.json");
        let recipe = parse(&text).expect("soy_milk.json");
        let bottle = item("minecolonies:large_water_bottle");
        let soybean = item("minecolonies:soybean");
        let bread = item("minecraft:bread");

        assert!(recipe.matches(&[Some(soybean.clone()), Some(bottle.clone())], &NoFacts));
        assert!(
            !recipe.matches(&[Some(bottle.clone())], &NoFacts),
            "un item manquant ne suffit pas"
        );
        assert!(
            !recipe.matches(&[Some(bottle), Some(soybean), Some(bread)], &NoFacts),
            "un item de trop ne rentre pas dans une recette sans forme"
        );
    }

    #[test]
    fn a_result_without_item_is_a_named_refusal() {
        // 26.3 écrit `id` là où ce format écrit `item` (`ZeroWasteRecipe.java:70`).
        let file =
            r#"{"ingredients":[],"result":{"id":"minecolonies:large_soy_milk_bottle"}}"#;
        let error = ZeroWasteKind.decode(file).expect_err("`id` seul ne se lit pas");
        assert!(error.starts_with("crafting.refusal.missing_field"), "{error}");
    }

    #[test]
    fn a_file_decodes_to_itself() {
        let text = read_held("soy_milk.json");
        assert_eq!(
            ZeroWasteKind.decode(&text).expect("le fichier livré passe"),
            text,
            "le JSON ressort tel quel"
        );
    }
}
