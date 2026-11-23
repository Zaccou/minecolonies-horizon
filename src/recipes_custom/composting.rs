//! `minecolonies:composting` tel que le moteur le voit : un sérialiseur **lu seulement**.
//!
//! Java référence : `api/crafting/CompostRecipe.java` (la recette et son sérialiseur),
//! `apiimp/initializer/ModRecipeSerializerInitializer.java:21-22` (l'enregistrement),
//! `api/tileentities/AbstractTileEntityBarrel.java:14` (la capacité du baril).
//!
//! **Pourquoi « lu seulement » est la lecture fidèle.** Un `CompostRecipe` est une
//! `Recipe<Container>` dont `matches` rend `false` (`CompostRecipe.java:79-83`) et dont
//! `assemble` rend le résultat construit dans le constructeur (`:39-45`, `:85-90`) : il ne
//! matche aucune grille, il sert de **barème** au baril. Le moteur n'a donc rien à matcher, et
//! c'est exactement le contrat d'un sérialiseur lu seulement — « The engine publishes its source
//! JSON through recipes_of_type and never matches it »
//! (`.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/recipe_serializers.rs:1-4`).
//!
//! **Ce que le décodage ajoute au simple fait de charger.** Le fichier est validé au chargement
//! par les règles du Java, via [`crate::crafting::Composting::parse`] — les mêmes règles que
//! `CompostRecipe.Serializer.fromJson` (`:144-150`) : `input` obligatoire (`:146`), `strength`
//! par défaut 1 (`:147`). Un `strength` nul que Java accepte puis divise par zéro au premier
//! tick du baril (`:127-130`) est refusé ici, à la ligne, avec un nom. Le JSON rendu est
//! **verbatim** : le contenu ne se réécrit pas.

use crate::crafting::{Composting, Refusal};
use mod_api::serde_json::Value as Json;
use mod_api::{CraftingRecipeCodec, RecipeSerializer};

/// Le sérialiseur de `minecolonies:composting`.
///
/// Sans état : le type est déclaré dans `REGISTRATIONS` (`super::REGISTRATIONS`), et la valeur
/// décodée est le fichier lui-même, que le moteur publie par `Host::recipes_of_type`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CompostingKind;

/// Un refus nommé, pour un message de chargement : `crafting.refusal.…` puis la valeur
/// (`Refusal::Display`, `src/crafting/mod.rs:185-201`).
fn refusal(refusal: Refusal) -> String {
    refusal.to_string()
}

/// Le fichier, validé et typé par les règles du Java ([`Composting::parse`]).
///
/// Une erreur n'est jamais un silence : elle nomme la règle violée, et le moteur ne jette que
/// ce fichier-là (`parts/recipe_serializers.rs:12-13`).
pub fn parse(json: &str) -> Result<Composting, String> {
    let value: Json = mod_api::serde_json::from_str(json)
        .map_err(|error| format!("crafting.refusal.not_an_object: {error}"))?;
    Composting::parse(&value).map_err(refusal)
}

impl RecipeSerializer for CompostingKind {
    /// Le fichier tel qu'il est écrit : la valeur typée vit dans [`crate::crafting::Composting`],
    /// et le moteur n'a besoin que du JSON (`item/crafting.rs:143-175`, champ `json`).
    type Value = String;

    /// Un codec Wire est exigé par l'enregistrement lui-même
    /// (`parts/recipe_serializers.rs:56-63` passe par `typed_handler`, qui refuse sans codec) ;
    /// `String` en a un (`wire/mod.rs:770`).
    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        parse(json)?;
        Ok(json.to_owned())
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        // Une valeur qui ne passe plus les règles n'est pas écrite : c'est le même refus que
        // `decode`, pour que l'aller-retour ne puisse pas inventer une recette valide.
        parse(value)?;
        Ok(value.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const PACK: &str = "data/minecolonies/recipe";
    const HELD: &str = "recettes-custom";

    fn read_held(name: &str) -> String {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for dir in [root.join(HELD), root.join(PACK)] {
            let path: PathBuf = dir.join(name);
            if path.is_file() {
                return std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            }
        }
        panic!("{name} introuvable dans {HELD}/ ou {PACK}/");
    }

    #[test]
    fn the_three_files_carry_the_strengths_the_java_scale_needs() {
        // Les trois fichiers livrés, et le barème qu'ils dessinent :
        // `strength` 8 → 8 par opération, 4 → 16, 2 → 32 (`CompostRecipe.java:127-130`,
        // `AbstractTileEntityBarrel.java:14`).
        for (name, strength, per_item) in [
            ("compostables.json", 4u32, 16u32),
            ("compostables_poor.json", 2, 32),
            ("compostables_rich.json", 8, 8),
        ] {
            let text = read_held(name);
            let recipe = parse(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(recipe.strength, strength, "{name}");
            assert_eq!(recipe.per_item(), per_item, "{name}");
            // Le résultat n'est pas dans le fichier : le constructeur le fixe
            // (`CompostRecipe.java:31`, `:44`).
            assert_eq!(recipe.output(), ("minecolonies:compost", 6), "{name}");
        }
    }

    #[test]
    fn a_file_decodes_to_itself() {
        let text = read_held("compostables.json");
        assert_eq!(
            CompostingKind.decode(&text).expect("le fichier livré passe"),
            text,
            "le JSON ressort tel quel"
        );
    }

    #[test]
    fn a_strength_of_zero_is_refused_at_load_instead_of_dividing_by_zero() {
        // Java le garde et lève `ArithmeticException` au premier tick du baril
        // (`CompostRecipe.java:129`).
        let file = r#"{"type":"minecolonies:composting","input":[{"tag":"minecolonies:compostables"}],"strength":0}"#;
        let error = CompostingKind
            .decode(file)
            .expect_err("un strength nul doit être refusé");
        assert!(
            error.starts_with("crafting.refusal.strength_not_positive"),
            "{error}"
        );
    }

    #[test]
    fn a_missing_input_is_a_named_refusal() {
        // `Ingredient.fromJson(json.get("input"))` lève sur `null` (`CompostRecipe.java:146`).
        let file = r#"{"type":"minecolonies:composting","strength":4}"#;
        let error = CompostingKind
            .decode(file)
            .expect_err("input est obligatoire");
        assert!(
            error.starts_with("crafting.refusal.missing_field"),
            "{error}"
        );
    }

    #[test]
    fn a_value_that_no_longer_parses_is_not_written() {
        assert!(CompostingKind.write(&"{}".to_owned()).is_err());
        let text = read_held("compostables_poor.json");
        assert_eq!(
            CompostingKind.write(&text).expect("le fichier livré s'écrit"),
            text
        );
    }

    #[test]
    fn the_strength_default_is_one_like_the_serializer() {
        // `GsonHelper.getAsInt(json, "strength", 1)` (`CompostRecipe.java:147`).
        let file = r#"{"input":[{"tag":"minecolonies:compostables"}]}"#;
        let recipe = parse(file).expect("un fichier sans strength est valide");
        assert_eq!(recipe.strength, 1);
        assert_eq!(recipe.per_item(), 64);
    }
}
