//! Quelle categorie une fenetre ouvre, sachant ce que son module enseigne.
//!
//! Java reference : `core/compatibility/jei/transfer/AbstractTeachingGuiHandler.java:33-37`
//! (la carte des categories, construite une fois) et `:50-69` (`getRecipeCategory`,
//! la question posee a chaque survol de la zone cliquable), plus
//! `core/colony/buildings/moduleviews/CraftingModuleView.java:155-158`
//! (`canLearn`) et `core/colony/buildings/views/AbstractBuildingView.java:698-707`
//! (`getModuleViews`).
//!
//! # Deux portes, et il faut les deux
//!
//! La carte du constructeur est indexee par **l'id du type de recette de la
//! categorie** (`category.getRecipeType().getUid()`, `:36`), qui est l'id du
//! metier (voir [`crate::compatibility::recipes::job_category_id`]). Puis
//! `getRecipeCategory` cherche, parmi les modules de craft du batiment, le
//! **premier** qui remplit deux conditions :
//!
//! 1. son module enseigne le type que la fenetre demande
//!    (`isSupportedCraftingModule(moduleView)`, `:55`), c'est-a-dire
//!    `canLearn(...)` (`CraftingModuleView.java:155-158`) ;
//! 2. son metier a une categorie publiee (`:57-66`).
//!
//! Les deux sont necessaires et aucune ne suffit : un module qui enseigne
//! l'etabli mais dont le metier n'a pas de categorie ne donne aucun bouton, et
//! une categorie publiee ne sert a rien si aucun module du batiment n'enseigne le
//! type. C'est pourquoi [`resolve`] prend la carte **et** la liste des modules.
//!
//! # « Le premier » n'est pas un ordre choisi
//!
//! `AbstractBuildingView.getModuleViews` filtre les valeurs d'une `Map` indexee
//! par l'id d'execution du producteur (`:698-707`) : l'ordre de parcours est
//! celui d'un `HashMap`, donc stable pour un meme ensemble de cles mais sans
//! regle metier. Un batiment qui porte deux modules de craft (etabli + four) ne
//! choisit donc pas « le bon » : il prend celui que la carte rend en premier. Le
//! port ne devine pas cet ordre — il prend la liste que l'appelant lui donne,
//! dans l'ordre ou `getModuleViews` la rend, et c'est le seul ordre qu'il puisse
//! rendre fidelement.
//!
//! # Une cle en double fait tomber tout le plugin
//!
//! `Collectors.toMap` sans fonction de fusion leve `IllegalStateException` sur
//! une cle repetee (`:33-37`) : deux categories qui publieraient le meme id de
//! type de recette empechent le plugin JEI entier de se charger. Le port refuse
//! par [`Refusal::DuplicateCategory`], en nommant le metier.

use super::window::Window;
use super::Refusal;
use crate::crafting::Teaching;
use std::collections::BTreeMap;

/// Une categorie de recette telle que ce module la voit : **son id, et rien
/// d'autre**.
///
/// Le reste d'une categorie (titre, icone, mise en page) est
/// `crate::compatibility::recipes` ; ici seule compte la cle par laquelle la
/// fenetre la retrouve, c'est-a-dire l'id du metier qui la produit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Category {
    /// L'id du metier : `minecolonies:baker` et ainsi de suite. C'est aussi l'id
    /// que la categorie publie (`GenericRecipeCategory.java:101-105`).
    pub job: &'static str,
}

impl Category {
    /// L'id du type de recette que la categorie publie, par
    /// [`crate::compatibility::recipes::job_category_id`] : l'identite, ecrite
    /// une seule fois dans ce crate.
    pub fn recipe_type(&self) -> String {
        crate::compatibility::recipes::job_category_id(self.job)
    }
}

/// Un module de craft d'un batiment, tel que la fenetre le lit.
///
/// Les deux seules choses que `getRecipeCategory` demande a un
/// `CraftingModuleView` : le metier qu'il produit (`getJobEntry()`, qui peut
/// etre `null` — le module est alors saute, `:57-58`) et les types qu'il enseigne
/// (`getSupportedCraftingTypes()`, que le client lit du paquet et non d'une
/// constante : `CraftingModuleView.java:88-97`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct ModuleView<'a> {
    /// `moduleView.getJobEntry().getKey()`, ou `None` quand `getJobEntry()` rend
    /// `null`.
    pub job: Option<&'a str>,
    /// `moduleView.getSupportedCraftingTypes()` : les types enseignes.
    pub taught: &'a [Teaching],
}

impl<'a> ModuleView<'a> {
    /// Si ce module enseigne le type de la fenetre (`:55`, `canLearn`).
    pub fn teaches(&self, window: Window) -> bool {
        self.taught.contains(&window.taught())
    }
}

/// La carte du constructeur : id de type de recette -> position dans
/// `categories`.
///
/// [`Refusal::DuplicateCategory`] pour une cle repetee, ce que Java laisse lever
/// en `IllegalStateException`.
pub fn index_categories(categories: &[Category]) -> Result<BTreeMap<&'static str, usize>, Refusal> {
    let mut by_type: BTreeMap<&'static str, usize> = BTreeMap::new();
    for (position, category) in categories.iter().enumerate() {
        // La cle de Java est `category.getRecipeType().getUid()` (`:36`), et cet id
        // est celui du metier (`job_category_id` l'ecrit comme une identite) : la
        // cle de cette carte est donc `category.job`, et `recipe_type()` ne sert
        // qu'a nommer le refus avec l'id que Java aurait affiche.
        if let Some(previous) = by_type.insert(category.job, position) {
            return Err(Refusal::DuplicateCategory {
                job: format!(
                    "{} (positions {previous} and {position})",
                    category.recipe_type()
                ),
            });
        }
    }
    Ok(by_type)
}

/// La categorie que la fenetre ouvre pour ce batiment, ou `None`.
///
/// `getRecipeCategory` (`AbstractTeachingGuiHandler.java:50-69`) : le premier
/// module qui enseigne le type de la fenetre et dont le metier a une categorie.
/// L'ordre est celui de `modules`, et il compte (voir l'entete du module).
pub fn resolve<'a>(
    index: &BTreeMap<&'static str, usize>,
    categories: &'a [Category],
    window: Window,
    modules: &[ModuleView<'_>],
) -> Option<&'a Category> {
    for module in modules {
        if !module.teaches(window) {
            continue;
        }
        let Some(job) = module.job else {
            continue;
        };
        let Some(position) = index.get(job) else {
            continue;
        };
        return categories.get(*position);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRAFT: &[Teaching] = &[Teaching::SmallCrafting];
    const LARGE: &[Teaching] = &[Teaching::LargeCrafting];
    const SMELT: &[Teaching] = &[Teaching::Smelting];
    const BREW: &[Teaching] = &[Teaching::Brewing];

    fn three_categories() -> Vec<Category> {
        vec![
            Category {
                job: "minecolonies:baker",
            },
            Category {
                job: "minecolonies:smelter",
            },
            Category {
                job: "minecolonies:chef",
            },
        ]
    }

    fn module<'a>(job: Option<&'a str>, taught: &'a [Teaching]) -> ModuleView<'a> {
        ModuleView { job, taught }
    }

    #[test]
    fn the_index_keys_each_category_by_its_job_id() {
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        assert_eq!(index.len(), 3);
        assert_eq!(index.get("minecolonies:smelter"), Some(&1));
        assert_eq!(index.get("minecolonies:baker"), Some(&0));
    }

    #[test]
    fn a_category_publishes_its_own_job_id_as_recipe_type() {
        let categories = three_categories();
        assert_eq!(categories[0].recipe_type(), "minecolonies:baker");
        // La carte est bien indexee par ce que la categorie publie.
        let index = index_categories(&categories).expect("three distinct jobs");
        for (job, position) in &index {
            assert_eq!(categories[*position].recipe_type(), *job);
        }
    }

    #[test]
    fn a_module_that_teaches_the_type_opens_its_category() {
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        let modules = [module(Some("minecolonies:smelter"), SMELT)];
        let found = resolve(&index, &categories, Window::Furnace, &modules)
            .expect("the smelter teaches smelting");
        assert_eq!(found.job, "minecolonies:smelter");
    }

    #[test]
    fn a_module_that_does_not_teach_the_type_is_skipped() {
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        // Le boulanger a bien une categorie, mais n'enseigne pas la fonte.
        let modules = [module(Some("minecolonies:baker"), CRAFT)];
        assert_eq!(resolve(&index, &categories, Window::Furnace, &modules), None);
        // Et la meme liste ouvre l'etabli.
        assert_eq!(
            resolve(&index, &categories, Window::Crafting, &modules).map(|found| found.job),
            Some("minecolonies:baker")
        );
    }

    #[test]
    fn a_module_without_a_job_entry_is_skipped() {
        // `if (jobEntry != null)` (`:57-58`) : un module sans metier ne donne rien,
        // meme quand il enseigne le bon type.
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        let modules = [module(None, SMELT)];
        assert_eq!(resolve(&index, &categories, Window::Furnace, &modules), None);
    }

    #[test]
    fn a_job_with_no_published_category_opens_nothing() {
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        // Le maçon n'a pas de categorie.
        let modules = [module(Some("minecolonies:mason"), SMELT)];
        assert_eq!(resolve(&index, &categories, Window::Furnace, &modules), None);
    }

    #[test]
    fn the_first_module_that_matches_wins() {
        // Un batiment qui porte un four puis une cuisine : la fenetre du four
        // prend le premier module qui enseigne la fonte.
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        let modules = [
            module(Some("minecolonies:baker"), CRAFT),
            module(Some("minecolonies:smelter"), SMELT),
            module(Some("minecolonies:chef"), BREW),
        ];
        assert_eq!(
            resolve(&index, &categories, Window::Furnace, &modules).map(|found| found.job),
            Some("minecolonies:smelter")
        );
        // L'ordre est celui de la liste, pas un ordre metier : en inversant les
        // deux derniers, c'est la cuisine qui ouvre la fenetre du four si elle
        // enseignait la fonte. Ici elle ne l'enseigne pas, donc rien.
        let reversed = [
            module(Some("minecolonies:chef"), BREW),
            module(Some("minecolonies:smelter"), SMELT),
        ];
        assert_eq!(
            resolve(&index, &categories, Window::Furnace, &reversed).map(|found| found.job),
            Some("minecolonies:smelter")
        );
    }

    #[test]
    fn a_large_only_crafter_opens_no_recipes_button() {
        // `CraftingGuiHandler.java:53` demande SMALL_CRAFTING : un module qui
        // n'enseigne que le grand etabli ne remplit pas la condition.
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        let modules = [module(Some("minecolonies:baker"), LARGE)];
        assert_eq!(
            resolve(&index, &categories, Window::Crafting, &modules),
            None
        );
    }

    #[test]
    fn an_empty_building_opens_nothing() {
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        for window in Window::ALL {
            assert_eq!(resolve(&index, &categories, window, &[]), None);
        }
        // Et sans categorie publiee non plus.
        let empty = index_categories(&[]).expect("an empty list has no duplicate");
        let modules = [module(Some("minecolonies:baker"), CRAFT)];
        assert_eq!(resolve(&empty, &[], Window::Crafting, &modules), None);
    }

    #[test]
    fn two_categories_on_the_same_type_refuse_by_name() {
        let categories = [
            Category {
                job: "minecolonies:baker",
            },
            Category {
                job: "minecolonies:baker",
            },
        ];
        let refusal = index_categories(&categories).expect_err("the same job twice is a duplicate");
        assert_eq!(refusal.name(), "jei.refusal.duplicate_category");
        // Le message nomme le metier et les deux positions, comme
        // `Collectors.toMap` nommerait la cle.
        assert!(refusal.to_string().contains("minecolonies:baker"));
        assert!(refusal.to_string().contains("positions 0 and 1"));
    }

    #[test]
    fn a_window_asks_the_type_its_own_handler_asks_for() {
        // La couture avec `window::Window::taught` : chaque fenetre ne s'ouvre que
        // sur son propre type, jamais sur celui d'une autre.
        assert!(module(Some("minecolonies:baker"), CRAFT).teaches(Window::Crafting));
        assert!(!module(Some("minecolonies:baker"), CRAFT).teaches(Window::Furnace));
        assert!(module(Some("minecolonies:smelter"), SMELT).teaches(Window::Furnace));
        assert!(!module(Some("minecolonies:smelter"), SMELT).teaches(Window::Brewing));
        assert!(module(Some("minecolonies:chef"), BREW).teaches(Window::Brewing));
        assert!(!module(Some("minecolonies:chef"), BREW).teaches(Window::Crafting));
    }

    #[test]
    fn a_stale_index_resolves_to_nothing_instead_of_panicking() {
        // Une carte construite sur une autre liste : Java n'a pas ce cas (la carte
        // et la liste sont le meme objet), le port refuse de lire hors bornes.
        let categories = three_categories();
        let index = index_categories(&categories).expect("three distinct jobs");
        let modules = [module(Some("minecolonies:chef"), BREW)];
        assert_eq!(
            resolve(&index, &categories[..1], Window::Brewing, &modules),
            None
        );
    }
}
