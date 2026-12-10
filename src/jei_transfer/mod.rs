//! Le raccordement des recettes a l'ecran : **d'une recette que le lecteur de
//! recettes montre a la case d'une fenetre**, ou le refus nomme qui dit pourquoi
//! rien ne bouge.
//!
//! Java reference : `core/compatibility/jei/transfer/` — **7 fichiers, 661
//! lignes** (mesure au `wc -l`).
//!
//! | Fichier | Lignes | Question |
//! | --- | ---: | --- |
//! | `AbstractTeachingGuiHandler` | 111 | quelles cases acceptent un depot, et quelle categorie la fenetre ouvre |
//! | `CraftingGuiHandler` | 85 | l'etabli : la zone cliquable, les cases, la grille envoyee |
//! | `FurnaceCraftingGuiHandler` | 70 | le four |
//! | `BrewingCraftingGuiHandler` | 82 | l'alambic |
//! | `PrivateCraftingTeachingTransferHandler` | 140 | une recette d'artisanat -> une grille, ou un refus |
//! | `PrivateSmeltingTeachingTransferHandler` | 86 | une recette de fonte -> une case |
//! | `PrivateBrewingTeachingTransferHandler` | 87 | une recette de brassage -> deux cellules |
//!
//! # Deux moities, et le meme ingredient n'y a pas le meme sort
//!
//! Le **depot** d'un seul ingredient (`AbstractTeachingGuiHandler.java:71-105`,
//! enregistre comme `IGhostIngredientHandler` en `:42`) et le **transfert** d'une
//! recette entiere (les trois `Private*TransferHandler`, enregistres en
//! `JEIPlugin.java:215-219`) sont deux chemins qui ne partagent aucun code cote
//! Java. Le depot ecrit la case puis renvoie la grille **telle qu'elle est**,
//! sans jamais refuser ; le transfert, lui, refuse une recette qui ne rentre pas
//! (`PrivateCraftingTeachingTransferHandler.java:100-105`). Un ingredient pose a
//! la main dans une mauvaise case ne produit donc aucune plainte, et c'est
//! vouloir porter un refus sur les deux chemins qui serait une invention : ce
//! module porte chaque regle la ou Java la met.
//!
//! # Les trois fenetres, et trois predicats qui lisent trois champs differents
//!
//! | Fenetre | Conteneur | Type de recette (lecteur) | Type enseigne (module) | Cases acceptees | Zone cliquable |
//! | --- | --- | --- | --- | --- | --- |
//! | etabli | `ContainerCrafting` | `minecraft:crafting` | `minecolonies:smallcrafting` | `Slot.container instanceof CraftingContainer` | 90, 34, 22x17 |
//! | four | `ContainerCraftingFurnace` | `minecraft:smelting` | `minecolonies:smelting` | `Slot.getSlotIndex() == 0` | 90, 34, 22x17 |
//! | alambic | `ContainerCraftingBrewingstand` | `minecraft:brewing` | `minecolonies:brewing` | `Slot.index >= 0 && <= 3` | 34, 15, 44x34 |
//!
//! Les trois predicats ne regardent pas la meme chose, et c'est le piege du
//! dossier : `Slot.container` est le conteneur **qui possede** la case,
//! `getSlotIndex()` est la place **dans ce conteneur**, et `Slot.index` est la
//! place **dans le menu** (`slot.index = slots.size()` au montage du menu). Pour
//! le four les deux premiers donnent la meme reponse ; pour l'alambic non, parce
//! que son menu pose l'ingredient en case 0 et les trois potions en 1 a 3
//! (`ContainerCraftingBrewingstand.java:176-180`) alors que le conteneur, lui,
//! les numerote 3 puis 0, 1, 2. Les trois champs sont dans [`window::DragSlot`].
//!
//! # Ce qui est ecarte, et par quelle porte
//!
//! 1. **Une recette MineColonies n'a pas de transfert du tout.** Les trois
//!    handlers ne revendiquent que trois types de recette vanilla
//!    (`PrivateCraftingTeachingTransferHandler.java:58`,
//!    `PrivateSmeltingTeachingTransferHandler.java:48`,
//!    `PrivateBrewingTeachingTransferHandler.java:56`), et les recettes
//!    `crafterrecipes/` du mod ne sont pas dans la table de recettes du jeu :
//!    elles vivent sous une categorie de metier, en `IGenericRecipe`, et
//!    **aucun handler ne revendique une categorie de metier**. Le bouton de
//!    transfert n'existe donc jamais pour elles. [`window::for_recipe_type`]
//!    rend `None` pour les six familles de
//!    [`crate::compatibility::recipes::Category`] et pour tout id de metier, et
//!    un test le mesure.
//! 2. **Une recette qui ne tient pas dans une grille 2x2 est refusee.** Des
//!    qu'une case d'entree d'indice [`grid::BLOCKED_SMALL`] porte un ingredient,
//!    Java rend une infobulle d'erreur et ne transfere rien
//!    (`PrivateCraftingTeachingTransferHandler.java:100-105`) ; la cle est
//!    [`TOO_LARGE_KEY`]. La cle parle d'inventaire du joueur, ce qui n'est pas
//!    ce qui manque : c'est la **grille d'enseignement** qui est trop petite.
//! 3. **Un ingredient manquant ne dit rien.** La fonte prend le premier
//!    ingredient **affiche** et, s'il n'y en a aucun, ne fait rien du tout
//!    (`PrivateSmeltingTeachingTransferHandler.java:68-74`) : pas d'erreur, pas
//!    de message. Le brassage est pire : une potion absente part en pile vide
//!    et `setContainer(EMPTY)` **efface les trois cases de potion**
//!    (`ContainerCraftingBrewingstand.java:286-291`). Les deux sont portes, et
//!    le second est nomme dans [`grid::from_recipe`].
//!
//! # Ce qui n'est pas ici
//!
//! Pas une fenetre, pas un pixel dessine, pas un paquet envoye : la case a
//! ecrire est un index de menu que l'appelant possede, et le message de Java
//! (`TransferRecipeCraftingTeachingMessage`) devient [`grid::Grid`], une carte
//! index de grille -> pile. Ce que le SDK Horizon offre a la place du message
//! est le hook `menu_transfer` (`crates/horizon-mod-vocab/src/hooks/menu_transfer.rs`)
//! et son `RecipeTransferResult` (`item/recipe_book.rs:43-53`), qui porte les
//! quatre reponses que Java exprime par un `null` ou une infobulle — voir
//! `MANQUANT.md` §2 et [`Refusal::result`].
//!
//! ### Aucun site d'appel externe dans l'arbre
//!
//! Mesure du 10/12/2026 (base `7d30c219b417`) : `grep -nw jei_transfer` hors
//! ce dossier ne rend que `src/lib.rs:146` — ni fonction de tick, ni
//! gestionnaire de paquet, ni initialiseur de registre, ni commande de ce
//! crate n'appelle ce module. Cote Java, l'appelant est JEI lui-meme, qui
//! enregistre les handlers (`JEIPlugin.java:215-219`, les transferts ;
//! `:223-228`, les fenetres) ; ce crate n'implemente aucun equivalent : son
//! `impl Hooks` (`src/lib.rs:302`) n'a ni hook d'ecran ni `menu_transfer`,
//! et les deux primitives du debut du chemin manquent au SDK — le glisser
//! depuis le lecteur (`MANQUANT.md` §1) et l'ouverture d'une categorie
//! (§3). Le seul site d'appel ajoute par T-0151 est donc interne :
//! [`window::clickable_area`] appelle [`category::resolve`] comme
//! `getGuiClickableAreas` appelle `getRecipeCategory`
//! (`AbstractTeachingGuiHandler.java:50-69`). Brancher ce module sur un
//! ecran reel demande soit ces primitives, soit un fichier appelant hors
//! `jei_transfer/` ; aucun appel creux n'est ajoute a la place.
//!
//! | Fichier | Question |
//! | --- | --- |
//! | `window` | quelle fenetre accepte quelle case, et quelle zone clique ouvre les recettes |
//! | `category` | quelle categorie une fenetre ouvre, sachant ce que son module enseigne |
//! | `grid` | une recette (ou une grille deja remplie) -> les cellules, ou le refus |
//! | `MANQUANT.md` | ce que le SDK ne donne pas, avec la recherche faite |

pub mod category;
pub mod grid;
pub mod window;

pub use category::{Category, ModuleView};
pub use grid::{from_brewing, from_craft_grid, from_furnace, from_recipe, writes, Grid, Item};
pub use window::{for_recipe_type, Area, DragSlot, Target, Window};

use crate::compatibility::Documented;

/// La cle de l'infobulle qu'une recette trop grande porte
/// (`PrivateCraftingTeachingTransferHandler.java:102`) : c'est une cle de JEI,
/// pas une des notres, donc elle est recopiee telle quelle et jamais traduite
/// ici. Elle parle d'inventaire du joueur ; ce qui manque est la grille, voir
/// [`Refusal::DoesNotFit`].
pub const TOO_LARGE_KEY: Documented<&str> = Documented::new(
    "jei.tooltip.error.recipe.transfer.too.large.player.getInventory()",
    "PrivateCraftingTeachingTransferHandler.java:102",
);

/// Les constantes de ce module et la ligne Java qui les fixe.
///
/// Meme forme que [`crate::compatibility::PROVENANCE`], et **liste locale** : ce
/// module n'ecrit pas dans `src/compatibility`, donc il porte son propre
/// manifeste. Un test refuse une ligne qui ne nomme pas un `.java:`.
pub const PROVENANCE: &[(&str, &str)] = &[
    ("TOO_LARGE_KEY", TOO_LARGE_KEY.source),
    ("DROP_AREA", window::DROP_AREA.source),
    ("BUTTON_CRAFTING", window::BUTTON_CRAFTING.source),
    ("BUTTON_FURNACE", window::BUTTON_FURNACE.source),
    ("BUTTON_BREWING", window::BUTTON_BREWING.source),
    ("BLOCKED_SMALL", grid::BLOCKED_SMALL.source),
    ("SMALL_TO_GRID", grid::SMALL_TO_GRID.source),
    ("BREWING_POTION_VIEW", grid::BREWING_POTION_VIEW.source),
    ("BREWING_INGREDIENT_VIEW", grid::BREWING_INGREDIENT_VIEW.source),
];

/// Pourquoi une recette ne peut pas etre portee dans la grille d'une fenetre.
///
/// Aucun variant n'est une cle de langue : [`TOO_LARGE_KEY`] en est une, et elle
/// est citee la ou elle s'applique. Ce qui est nomme ici, c'est la **condition**,
/// pour qu'un journal ou un test puisse dire laquelle.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// Une case d'entree de la recette tombe sur une cellule que le 2x2 n'a pas
    /// (`PrivateCraftingTeachingTransferHandler.java:100-105`). Java affiche
    /// [`TOO_LARGE_KEY`] et designe les cinq cellules bloquees ; `at` est celle
    /// qui a declenche le refus.
    DoesNotFit { at: usize },
    /// La recette montre plus de cases d'entree que la grille n'en a. Java pose
    /// l'indice dans la carte et le serveur **ne le lit jamais**
    /// (`TransferRecipeCraftingTeachingMessage.java:96-106`) : la perte est
    /// silencieuse, ici elle est nommee.
    TooManyInputs { at: usize, cells: usize },
    /// La recette du lecteur n'a pas les cases que le handler lit en dur. Java
    /// leve `IndexOutOfBoundsException` — `getSlotViews(...).get(3)` sur une
    /// recette qui en a moins (`PrivateBrewingTeachingTransferHandler.java:69-70`).
    NotEnoughInputs {
        window: Window,
        have: usize,
        wanted: usize,
    },
    /// La grille du menu est plus courte que la taille que la fenetre annonce —
    /// le meme desaccord que `crate::ui_window_09::refusal::Refusal::MatrixTooSmall`
    /// nomme pour le bouton « termine », mais atteint ici par le depot de JEI :
    /// Java lit `craftMatrix.getItem(i)` au-dela de la matrice
    /// (`CraftingGuiHandler.java:67-73`).
    GridTooSmall {
        window: Window,
        have: usize,
        wanted: usize,
    },
    /// Deux categories publient le meme id de type de recette : le
    /// `Collectors.toMap` du constructeur leve `IllegalStateException`
    /// (`AbstractTeachingGuiHandler.java:33-37`), et c'est tout le plugin JEI qui
    /// ne se charge pas.
    DuplicateCategory { job: String },
}

impl Refusal {
    /// Un nom stable, prefixes, qui ne peut pas etre confondu avec une phrase.
    pub fn name(&self) -> &'static str {
        match self {
            Self::DoesNotFit { .. } => "jei.refusal.does_not_fit",
            Self::TooManyInputs { .. } => "jei.refusal.too_many_inputs",
            Self::NotEnoughInputs { .. } => "jei.refusal.not_enough_inputs",
            Self::GridTooSmall { .. } => "jei.refusal.grid_too_small",
            Self::DuplicateCategory { .. } => "jei.refusal.duplicate_category",
        }
    }

    /// La reponse `menu_transfer` qui dit la meme chose, quand il y en a une.
    ///
    /// Les quatre valeurs sont celles de `RecipeTransferResult`
    /// (`crates/horizon-mod-vocab/src/item/recipe_book.rs:43-53`) : `NotIntoMenu`
    /// y est decrit comme « the recipe doesn't fit its grid, or the server doesn't
    /// know it », ce qui est mot pour mot [`Refusal::DoesNotFit`]. `Missing` est
    /// pour une case que rien ne remplit, `NoRoom` pour un inventaire plein —
    /// aucun refus de ce module ne dit cela, donc aucun ne rend l'un ni l'autre :
    /// une recette refusee ici ne rentre pas dans la **grille**, jamais dans
    /// l'inventaire.
    ///
    /// `None` pour [`Refusal::DuplicateCategory`] : ce n'est pas une reponse de
    /// transfert mais un echec d'enregistrement, et le hook n'est jamais appele
    /// puisque le lecteur ne s'est pas charge.
    pub fn result(&self) -> Option<&'static str> {
        match self {
            Self::DoesNotFit { .. } | Self::TooManyInputs { .. } => Some("NotIntoMenu"),
            Self::NotEnoughInputs { .. } => Some("Missing"),
            Self::GridTooSmall { .. } => Some("NotIntoMenu"),
            Self::DuplicateCategory { .. } => None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Self::DoesNotFit { at } => write!(f, " (cell {at})"),
            Self::TooManyInputs { at, cells } => write!(f, " (cell {at}, grid {cells})"),
            Self::NotEnoughInputs {
                window,
                have,
                wanted,
            } => write!(f, " ({}, {have} of {wanted})", window.java()),
            Self::GridTooSmall {
                window,
                have,
                wanted,
            } => write!(f, " ({}, {have} of {wanted})", window.java()),
            Self::DuplicateCategory { job } => write!(f, " ({job})"),
        }
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::DoesNotFit { at: 2 },
            Refusal::TooManyInputs { at: 9, cells: 9 },
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 2,
                wanted: 4,
            },
            Refusal::GridTooSmall {
                window: Window::Crafting,
                have: 4,
                wanted: 9,
            },
            Refusal::DuplicateCategory {
                job: "minecolonies:baker".into(),
            },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(
                    refusal.name(),
                    other.name(),
                    "two refusals share a name, so a log line cannot tell them apart"
                );
            }
            assert!(refusal.name().starts_with("jei.refusal."));
        }
    }

    #[test]
    fn every_refusal_names_the_sdk_result_that_says_the_same() {
        // `RecipeTransferResult`, en chaines: le module porte un nom de journal, pas
        // le vocabulaire du jeu.
        let known = ["Moves", "Missing", "NoRoom", "NotIntoMenu"];
        for refusal in [
            Refusal::DoesNotFit { at: 2 },
            Refusal::TooManyInputs { at: 9, cells: 9 },
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 2,
                wanted: 4,
            },
            Refusal::GridTooSmall {
                window: Window::Furnace,
                have: 0,
                wanted: 1,
            },
        ] {
            let result = refusal
                .result()
                .expect("a transfer refusal names a transfer result");
            assert!(
                known.contains(&result),
                "{} names no RecipeTransferResult",
                refusal.name()
            );
        }
        // Un echec d'enregistrement n'est pas une reponse de transfert.
        assert_eq!(
            Refusal::DuplicateCategory {
                job: "minecolonies:baker".into()
            }
            .result(),
            None
        );
        assert_eq!(Refusal::DoesNotFit { at: 2 }.result(), Some("NotIntoMenu"));
        assert_eq!(
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 1,
                wanted: 4
            }
            .result(),
            Some("Missing")
        );
        // `NoRoom` dit un inventaire plein : aucun refus de ce module n'en parle.
        for refusal in [
            Refusal::DoesNotFit { at: 2 },
            Refusal::TooManyInputs { at: 9, cells: 9 },
            Refusal::GridTooSmall {
                window: Window::Crafting,
                have: 4,
                wanted: 9,
            },
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 1,
                wanted: 4,
            },
        ] {
            assert_ne!(refusal.result(), Some("NoRoom"));
        }
    }

    #[test]
    fn a_refusal_carries_what_it_refused() {
        assert_eq!(
            Refusal::DoesNotFit { at: 5 }.to_string(),
            "jei.refusal.does_not_fit (cell 5)"
        );
        assert_eq!(
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 2,
                wanted: 4
            }
            .to_string(),
            "jei.refusal.not_enough_inputs (WindowBrewingstandCrafting, 2 of 4)"
        );
        assert_eq!(
            Refusal::DuplicateCategory {
                job: "minecolonies:baker".into()
            }
            .to_string(),
            "jei.refusal.duplicate_category (minecolonies:baker)"
        );
    }

    #[test]
    fn every_constant_names_its_java_line() {
        assert_eq!(PROVENANCE.len(), 9, "a constant was added without its row");
        for (name, source) in PROVENANCE {
            assert!(source.contains(".java:"), "{name} has no .java line: {source}");
        }
        assert_eq!(
            TOO_LARGE_KEY.source,
            "PrivateCraftingTeachingTransferHandler.java:102"
        );
        assert_eq!(
            TOO_LARGE_KEY.value,
            "jei.tooltip.error.recipe.transfer.too.large.player.getInventory()"
        );
    }
}
