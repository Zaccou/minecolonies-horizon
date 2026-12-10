//! Quelle fenetre accepte quelle case, et quelle zone ouvre les recettes.
//!
//! Java reference : `core/compatibility/jei/transfer/{AbstractTeachingGuiHandler
//! (111 lignes), CraftingGuiHandler (85), FurnaceCraftingGuiHandler (70),
//! BrewingCraftingGuiHandler (82)}.java`.
//!
//! # Deux choses differentes sont portees ici
//!
//! 1. **Les cases de depot** : les cases d'un menu ouvert qui acceptent qu'on y
//!    lache un ingredient venu du lecteur de recettes
//!    (`AbstractTeachingGuiHandler.java:71-105`). La zone est un carre de
//!    [`DROP_AREA`] pixels pose au coin de la case, decale de la position de la
//!    fenetre.
//! 2. **La zone cliquable « voir les recettes »** : le rectangle sur lequel un
//!    clic ouvre la categorie du metier
//!    (`CraftingGuiHandler.java:45`, `FurnaceCraftingGuiHandler.java:44`,
//!    `BrewingCraftingGuiHandler.java:45`). Elle n'existe **que** si la fenetre
//!    sait quelle categorie ouvrir, donc depend de [`crate::jei_transfer::category`],
//!    et l'argument `mouseX`/`mouseY` de `getGuiClickableAreas` n'est pas lu :
//!    c'est JEI qui teste la position, la fenetre declare seulement le rectangle.
//!
//! # Le depot ne verifie pas que l'ingredient a sa place
//!
//! `getTargetsTyped` filtre sur trois choses seulement : le type de l'ingredient
//! est `ItemStack` (`:78`), la case est active (`:82`, `Slot.isActive()`), et la
//! case est acceptee par la fenetre (`:82`, `isSupportedSlot`). **Rien** ne
//! regarde ce que contient la case, ni si l'objet y a le droit : le vrai controle
//! est celui du menu du jeu (`Slot.mayPlace`). Une case d'alambic vide accepte
//! donc n'importe quel objet au depot, et c'est `mayPlace` qui refuse ensuite
//! (`ContainerCraftingBrewingstand.java:155-172`).
//!
//! # Le predicat du four attrape aussi la premiere case de la barre rapide
//!
//! `FurnaceCraftingGuiHandler.java:58` teste `slot.getSlotIndex() == 0`, et
//! `getSlotIndex()` est l'index **dans le conteneur** de la case, pas dans le
//! menu. Les cases du joueur sont montees avec `new Slot(inv, i, ...)` pour la
//! barre rapide (`ContainerCraftingFurnace.java:211-216`), donc leur index de
//! conteneur va de 0 a 8 : la **premiere case de la barre rapide** passe le
//! predicat et devient une cible de depot du four. Lacher un ingredient dessus
//! ecrit la case du joueur cote client (`slot.set`, `:98`) puis renvoie l'entree
//! du four inchangee (`:62-69`) : un desaccord d'affichage, pas une dupe. Le port
//! garde le predicat tel quel dans [`Window::accepts`] et un test mesure les deux
//! cibles plutot que d'en cacher une.
//!
//! # Le bouton de l'etabli demande le type « petit », meme sur une grille 3x3
//!
//! `CraftingGuiHandler.java:53` teste `canLearn(SMALL_CRAFTING)` alors que la
//! fenetre qu'il decore peut etre la grille 3x3 (`WindowCrafting` monte l'une ou
//! l'autre selon le paquet, voir `crate::ui_window_09::crafting`). Un module qui
//! n'enseignerait que `largecrafting` n'a donc pas de bouton du tout, alors que
//! sa grille est la plus grande. Le port garde la demande telle quelle
//! ([`Window::taught`]) et le dit plutot que de la corriger.

use super::category::{self, Category, ModuleView};
use crate::compatibility::Documented;
use crate::crafting::Teaching;
use std::collections::BTreeMap;

/// La taille du carre de depot, `new Rect2i(..., 17, 17)`
/// (`AbstractTeachingGuiHandler.java:84`).
///
/// **17 et non 18** : la case que JEI dessine fait 18 pixels
/// (`IGuiHelper.getSlotDrawable`), la cible du depot en fait 17. Le pixel perdu
/// est le bord droit et le bord bas, donc une case se touche mais deux cibles ne
/// se chevauchent pas.
pub const DROP_AREA: Documented<i32> = Documented::new(17, "AbstractTeachingGuiHandler.java:84");

/// La zone cliquable de l'etabli, `createBasic(90, 34, 22, 17, ...)`
/// (`CraftingGuiHandler.java:45`).
pub const BUTTON_CRAFTING: Documented<Area> = Documented::new(
    Area {
        x: 90,
        y: 34,
        width: 22,
        height: 17,
    },
    "CraftingGuiHandler.java:45",
);

/// La zone cliquable du four, `createBasic(90, 34, 22, 17, ...)`
/// (`FurnaceCraftingGuiHandler.java:44`) — **les memes pixels que l'etabli**,
/// ecrits deux fois dans Java.
pub const BUTTON_FURNACE: Documented<Area> = Documented::new(
    Area {
        x: 90,
        y: 34,
        width: 22,
        height: 17,
    },
    "FurnaceCraftingGuiHandler.java:44",
);

/// La zone cliquable de l'alambic, `createBasic(34, 15, 44, 34, ...)`
/// (`BrewingCraftingGuiHandler.java:45`) : deux fois plus haute et deux fois plus
/// large que celle des deux autres, parce que le bouton y est dessine autrement.
pub const BUTTON_BREWING: Documented<Area> = Documented::new(
    Area {
        x: 34,
        y: 15,
        width: 44,
        height: 34,
    },
    "BrewingCraftingGuiHandler.java:45",
);

/// Les quatre cases possedees par le menu de l'alambic : une case d'ingredient et
/// trois de potion (`ContainerCraftingBrewingstand.java:176-180`).
///
/// C'est la borne du predicat de depot de l'alambic
/// (`BrewingCraftingGuiHandler.java:59`, `slot.index >= 0 && slot.index <= 3`),
/// ecrite ici comme un compte de cases possedees et non comme un `3` en dur.
pub const BREWING_OWNED: usize = 4;

/// Le message que les trois fenetres envoient apres un depot
/// (`CraftingGuiHandler.java:82`, `FurnaceCraftingGuiHandler.java:67`,
/// `BrewingCraftingGuiHandler.java:79`), porteur de la grille et du drapeau.
pub const MESSAGE: &str = "TransferRecipeCraftingTeachingMessage";

/// Un rectangle de la fenetre, en pixels d'interface.
///
/// Meme role que `net.minecraft.client.renderer.Rect2i`, sans le type du jeu :
/// `x`, `y` du coin haut-gauche, puis la taille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Area {
    /// Si le point est dans le rectangle, bords haut-gauche compris et bords
    /// bas-droit exclus — la convention de `Rect2i.contains`.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// Une case d'un menu ouvert, telle que ce module la lit.
///
/// **Trois champs pour trois fenetres**, parce que les trois predicats de Java ne
/// lisent pas la meme chose — c'est le piege du dossier, et le mettre dans un
/// seul champ forcerait a choisir une des trois lectures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct DragSlot {
    /// `Slot.index` : la place dans `menu.slots`. Le menu la pose lui-meme en
    /// ajoutant la case (`slot.index = slots.size()`), donc c'est un index de
    /// menu, pas de conteneur. Lu par l'alambic seulement.
    pub index: usize,
    /// `Slot.getSlotIndex()` : la place dans le conteneur qui possede la case.
    /// Lu par le four seulement.
    pub slot_index: usize,
    /// `Slot.container instanceof CraftingContainer` : la case appartient a une
    /// matrice d'artisanat. Lu par l'etabli seulement.
    pub craft_matrix: bool,
    /// `Slot.isActive()` (`AbstractTeachingGuiHandler.java:82`) : faux et la case
    /// n'est jamais une cible, quelle que soit la fenetre.
    pub active: bool,
    /// `Slot.x` : le coin haut-gauche de la case, relatif a la fenetre.
    pub x: i32,
    /// `Slot.y`.
    pub y: i32,
}

/// Une case qui accepte un depot, et la zone ou le lacher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Target {
    /// L'index de menu de la case : ce que l'appelant ecrit apres le depot
    /// (`slot.set(stack)`, `AbstractTeachingGuiHandler.java:98`).
    pub slot: usize,
    /// Le carre de depot, deja decale de la position de la fenetre (`:84`).
    pub area: Area,
}

/// Les trois fenetres d'enseignement.
///
/// Trois, et pas quatre : le coupeur d'architecte
/// (`minecolonies:architects_cutter`, voir `crate::crafting::Teaching`) n'a
/// **aucun** handler de transfert ni de depot dans Java. Il est dans le registre
/// des types enseignes, pas dans ce dossier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: Java registers exactly these three teaching transfers
pub enum Window {
    /// `WindowCrafting` + `ContainerCrafting`.
    Crafting,
    /// `WindowFurnaceCrafting` + `ContainerCraftingFurnace`.
    Furnace,
    /// `WindowBrewingstandCrafting` + `ContainerCraftingBrewingstand`.
    Brewing,
}

impl Window {
    pub const ALL: [Window; 3] = [Window::Crafting, Window::Furnace, Window::Brewing];

    /// La classe de fenetre que JEI decore (`getWindowClass`,
    /// `CraftingGuiHandler.java:30`, `FurnaceCraftingGuiHandler.java:29`,
    /// `BrewingCraftingGuiHandler.java:30`).
    pub fn java(self) -> &'static str {
        match self {
            Self::Crafting => "WindowCrafting",
            Self::Furnace => "WindowFurnaceCrafting",
            Self::Brewing => "WindowBrewingstandCrafting",
        }
    }

    /// La classe du menu, sous `api/inventory/container/`
    /// (`CraftingGuiHandler.java:66`, `FurnaceCraftingGuiHandler.java:65`,
    /// `BrewingCraftingGuiHandler.java:66`).
    pub fn container(self) -> &'static str {
        match self {
            Self::Crafting => "ContainerCrafting",
            Self::Furnace => "ContainerCraftingFurnace",
            Self::Brewing => "ContainerCraftingBrewingstand",
        }
    }

    /// Le type de recette du jeu que le handler de transfert revendique
    /// (`getRecipeType`, `PrivateCraftingTeachingTransferHandler.java:58`,
    /// `PrivateSmeltingTeachingTransferHandler.java:48`,
    /// `PrivateBrewingTeachingTransferHandler.java:56`) : c'est l'id de
    /// `RecipeTypes.CRAFTING`, `.SMELTING`, `.BREWING`.
    pub fn recipe_type(self) -> &'static str {
        match self {
            Self::Crafting => "minecraft:crafting",
            Self::Furnace => "minecraft:smelting",
            Self::Brewing => "minecraft:brewing",
        }
    }

    /// Le type de craft que le module doit enseigner pour que la zone cliquable
    /// existe (`isSupportedCraftingModule`, `CraftingGuiHandler.java:53`,
    /// `FurnaceCraftingGuiHandler.java:52`, `BrewingCraftingGuiHandler.java:53`).
    ///
    /// L'etabli demande [`Teaching::SmallCrafting`] et **pas**
    /// [`Teaching::LargeCrafting`], meme quand sa grille est la 3x3 : voir l'entete
    /// du module.
    pub fn taught(self) -> Teaching {
        match self {
            Self::Crafting => Teaching::SmallCrafting,
            Self::Furnace => Teaching::Smelting,
            Self::Brewing => Teaching::Brewing,
        }
    }

    /// La zone cliquable de la fenetre.
    pub fn button(self) -> Area {
        match self {
            Self::Crafting => BUTTON_CRAFTING.value,
            Self::Furnace => BUTTON_FURNACE.value,
            Self::Brewing => BUTTON_BREWING.value,
        }
    }

    /// La case accepte-t-elle un depot dans cette fenetre ?
    ///
    /// Les trois regles, et leur source, sont trois predicats differents sur trois
    /// champs differents de [`DragSlot`] :
    ///
    /// | Fenetre | Regle | Source |
    /// | --- | --- | --- |
    /// | etabli | `slot.container instanceof CraftingContainer` | `CraftingGuiHandler.java:59` |
    /// | four | `slot.getSlotIndex() == 0` | `FurnaceCraftingGuiHandler.java:58` |
    /// | alambic | `slot.index >= 0 && slot.index <= 3` | `BrewingCraftingGuiHandler.java:59` |
    pub fn accepts(self, slot: &DragSlot) -> bool {
        match self {
            Self::Crafting => slot.craft_matrix,
            Self::Furnace => slot.slot_index == 0,
            Self::Brewing => slot.index < BREWING_OWNED,
        }
    }
}

/// La fenetre qu'un type de recette du lecteur atteint, ou `None`.
///
/// Trois types seulement ont un handler de transfert (`JEIPlugin.java:215-219`).
/// Tout le reste — les cinq categories fixes du mod et une par metier — n'en a
/// aucun : une recette MineColonies ne peut donc pas etre transferee par ce
/// chemin, quelle que soit la categorie qui l'affiche.
pub fn for_recipe_type(recipe_type: &str) -> Option<Window> {
    Window::ALL
        .into_iter()
        .find(|window| window.recipe_type() == recipe_type)
}

/// La zone cliquable « voir les recettes », seulement si une categorie s'ouvre.
///
/// `getGuiClickableAreas` (`CraftingGuiHandler.java:37-48`, meme forme
/// `FurnaceCraftingGuiHandler.java:36-47`, `BrewingCraftingGuiHandler.java:37-48`) :
/// la zone n'est ajoutee que si `getRecipeCategory(...)` rend une categorie
/// (`AbstractTeachingGuiHandler.java:50-69`, ici [`category::resolve`]) ; sinon
/// la liste rendue est vide. [`Window::button`] seul rend le rectangle sans
/// cette condition — c'est cette fonction qui porte le `if`.
pub fn clickable_area(
    window: Window,
    index: &BTreeMap<&'static str, usize>,
    categories: &[Category],
    modules: &[ModuleView<'_>],
) -> Option<Area> {
    // `if (category != null)` (`CraftingGuiHandler.java:43`) : le test porte sur
    // la categorie resolue, pas sur le rectangle, qui est toujours le meme.
    category::resolve(index, categories, window, modules)?;
    Some(window.button())
}

/// Les cases qui acceptent un depot, dans l'ordre du menu.
///
/// `getTargetsTyped` (`AbstractTeachingGuiHandler.java:71-105`) : rien du tout
/// quand l'ingredient n'est pas une pile d'objet (`:78`, `getIngredientClass() ==
/// ItemStack.class`, ce qui ecarte un fluide), puis une cible par case active et
/// acceptee (`:80-101`).
pub fn targets(
    window: Window,
    gui_left: i32,
    gui_top: i32,
    item_stack: bool,
    slots: &[DragSlot],
) -> Vec<Target> {
    if !item_stack {
        return Vec::new();
    }
    let mut found = Vec::new();
    for slot in slots {
        if !slot.active || !window.accepts(slot) {
            continue;
        }
        found.push(Target {
            slot: slot.index,
            // `new Rect2i(gui.getGuiLeft() + slot.x, gui.getGuiTop() + slot.y, 17, 17)`
            // (`:84`).
            area: Area {
                x: gui_left + slot.x,
                y: gui_top + slot.y,
                width: DROP_AREA.value,
                height: DROP_AREA.value,
            },
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compatibility::recipes::Category;

    fn slot(index: usize, slot_index: usize, craft_matrix: bool) -> DragSlot {
        DragSlot {
            index,
            slot_index,
            craft_matrix,
            active: true,
            x: 10 * index as i32,
            y: 0,
        }
    }

    /// Les 36 cases du joueur, telles que les trois menus les montent : 27 cases
    /// de rangement (`new Slot(inv, j + i * 9 + 9, ...)`, donc un index de
    /// conteneur **9 a 35**) puis 9 de barre rapide (`new Slot(inv, i, ...)`, donc
    /// **0 a 8**).
    fn player_slots(first_menu_index: usize) -> Vec<DragSlot> {
        let mut slots = Vec::new();
        for row in 0..27 {
            slots.push(slot(first_menu_index + row, row + 9, false));
        }
        for hotbar in 0..9 {
            slots.push(slot(first_menu_index + 27 + hotbar, hotbar, false));
        }
        slots
    }

    /// Le menu de l'etabli tel que `ContainerCrafting.java:124-160` le monte : la
    /// case de resultat d'abord (conteneur `ResultContainer`), puis les quatre ou
    /// neuf cases de la matrice (`CraftingContainer`), puis l'inventaire du joueur.
    fn crafting_menu(slots: usize) -> Vec<DragSlot> {
        let mut menu = vec![slot(0, 0, false)];
        for index in 1..=slots {
            menu.push(slot(index, index - 1, true));
        }
        menu.extend(player_slots(slots + 1));
        menu
    }

    /// `ContainerCraftingFurnace.java:163-191` : l'entree (index 0 du conteneur),
    /// la sortie (index 1), puis le joueur.
    fn furnace_menu() -> Vec<DragSlot> {
        let mut menu = vec![slot(0, 0, false), slot(1, 1, false)];
        menu.extend(player_slots(2));
        menu
    }

    /// `ContainerCraftingBrewingstand.java:176-180` : l'ingredient d'abord (case 3
    /// du conteneur, case 0 du menu), puis les trois potions.
    fn brewing_menu() -> Vec<DragSlot> {
        let mut menu = vec![
            slot(0, 3, false),
            slot(1, 0, false),
            slot(2, 1, false),
            slot(3, 2, false),
        ];
        menu.extend(player_slots(4));
        menu
    }

    #[test]
    fn every_window_names_its_java_class_and_container() {
        assert_eq!(Window::Crafting.java(), "WindowCrafting");
        assert_eq!(Window::Furnace.java(), "WindowFurnaceCrafting");
        assert_eq!(Window::Brewing.java(), "WindowBrewingstandCrafting");
        assert_eq!(Window::Crafting.container(), "ContainerCrafting");
        assert_eq!(Window::Furnace.container(), "ContainerCraftingFurnace");
        assert_eq!(Window::Brewing.container(), "ContainerCraftingBrewingstand");
        // Les trois paires sont celles de `client_gui::containers`, qui les tient
        // deja des constructeurs : la couture est mesuree, pas recopiee.
        for window in Window::ALL {
            let menu = crate::client_gui::containers::menu(window.container())
                .expect("a window names a menu containers.rs knows");
            assert_eq!(menu.window, window.java());
        }
    }

    #[test]
    fn every_window_teaches_the_type_its_handler_asks_for() {
        assert_eq!(Window::Crafting.taught(), Teaching::SmallCrafting);
        assert_eq!(Window::Furnace.taught(), Teaching::Smelting);
        assert_eq!(Window::Brewing.taught(), Teaching::Brewing);
        // Le piege : l'etabli ne demande pas le type « grand ».
        assert_ne!(Window::Crafting.taught(), Teaching::LargeCrafting);
        // Et aucun des trois ne demande le coupeur d'architecte, qui n'a pas de
        // handler ici.
        for window in Window::ALL {
            assert_ne!(window.taught(), Teaching::ArchitectsCutter);
        }
    }

    #[test]
    fn the_three_recipe_types_are_exactly_the_transferred_ones() {
        assert_eq!(Window::Crafting.recipe_type(), "minecraft:crafting");
        assert_eq!(Window::Furnace.recipe_type(), "minecraft:smelting");
        assert_eq!(Window::Brewing.recipe_type(), "minecraft:brewing");
        for window in Window::ALL {
            assert_eq!(for_recipe_type(window.recipe_type()), Some(window));
        }
        // Un type que personne ne revendique : les cinq recettes fixes du mod.
        assert_eq!(for_recipe_type("minecolonies:composting"), None);
        assert_eq!(for_recipe_type("minecolonies:crops"), None);
        assert_eq!(for_recipe_type(""), None);
    }

    #[test]
    fn no_minecolonies_category_reaches_a_transfer_handler() {
        // `JEIPlugin.java:215-219` n'enregistre que trois types vanilla, donc
        // aucune categorie du mod — celle-ci ni une categorie de metier — n'a de
        // bouton de transfert.
        for category in [
            Category::Crops,
            Category::Composting,
            Category::Fishing,
            Category::Flowers,
            Category::Tools,
        ] {
            assert_eq!(for_recipe_type(category.id()), None, "{}", category.id());
        }
        for job in ["minecolonies:baker", "minecolonies:smelter", "minecolonies:chef"] {
            assert_eq!(for_recipe_type(&crate::compatibility::recipes::job_category_id(job)), None);
        }
    }

    #[test]
    fn the_button_rectangles_are_the_pixels_java_writes() {
        assert_eq!(
            Window::Crafting.button(),
            Area {
                x: 90,
                y: 34,
                width: 22,
                height: 17
            }
        );
        // Le four ecrit les memes nombres une seconde fois.
        assert_eq!(Window::Furnace.button(), Window::Crafting.button());
        assert_eq!(
            Window::Brewing.button(),
            Area {
                x: 34,
                y: 15,
                width: 44,
                height: 34
            }
        );
        // L'alambic n'a pas la meme forme : 44x34 n'est pas 22x17.
        assert_ne!(Window::Brewing.button(), Window::Crafting.button());
        assert_eq!(BUTTON_CRAFTING.source, "CraftingGuiHandler.java:45");
        assert_eq!(BUTTON_FURNACE.source, "FurnaceCraftingGuiHandler.java:44");
        assert_eq!(BUTTON_BREWING.source, "BrewingCraftingGuiHandler.java:45");
    }

    #[test]
    fn the_clickable_area_exists_only_when_a_category_resolves() {
        let categories = [crate::jei_transfer::category::Category {
            job: "minecolonies:baker",
        }];
        let index =
            crate::jei_transfer::category::index_categories(&categories).expect("one category");
        let craft: &[Teaching] = &[Teaching::SmallCrafting];
        let modules = [ModuleView {
            job: Some("minecolonies:baker"),
            taught: craft,
        }];
        // Categorie resolue -> la zone (`CraftingGuiHandler.java:42-46`).
        assert_eq!(
            clickable_area(Window::Crafting, &index, &categories, &modules),
            Some(Window::Crafting.button())
        );
        // Aucun module n'enseigne le type du four : pas de zone pour lui.
        assert_eq!(
            clickable_area(Window::Furnace, &index, &categories, &modules),
            None
        );
        // Le piege de l'etabli : `largecrafting` seul ne suffit pas
        // (`CraftingGuiHandler.java:53` demande `SMALL_CRAFTING`).
        let large: &[Teaching] = &[Teaching::LargeCrafting];
        let large_modules = [ModuleView {
            job: Some("minecolonies:baker"),
            taught: large,
        }];
        assert_eq!(
            clickable_area(Window::Crafting, &index, &categories, &large_modules),
            None
        );
        // Un module qui enseigne, mais dont le metier n'a pas de categorie publiee.
        let orphan = [ModuleView {
            job: Some("minecolonies:chef"),
            taught: craft,
        }];
        assert_eq!(
            clickable_area(Window::Crafting, &index, &categories, &orphan),
            None
        );
    }

    #[test]
    fn a_point_on_the_edge_is_inside_and_the_far_edge_is_not() {
        let area = Window::Crafting.button();
        assert!(area.contains(90, 34));
        assert!(area.contains(111, 50));
        assert!(!area.contains(112, 50));
        assert!(!area.contains(90, 51));
        assert!(!area.contains(89, 34));
    }

    #[test]
    fn the_three_predicates_read_three_different_fields() {
        // Une case de matrice d'artisanat, 4e du menu, 4e du conteneur.
        let grid = DragSlot {
            index: 4,
            slot_index: 3,
            craft_matrix: true,
            active: true,
            x: 0,
            y: 0,
        };
        assert!(Window::Crafting.accepts(&grid));
        assert!(!Window::Furnace.accepts(&grid), "slot_index 3 is not the input");

        // La sortie du four : index 1 du menu, index 1 du conteneur, pas matrice.
        let output = DragSlot {
            index: 1,
            slot_index: 1,
            craft_matrix: false,
            active: true,
            x: 0,
            y: 0,
        };
        assert!(!Window::Furnace.accepts(&output));
        assert!(!Window::Crafting.accepts(&output));

        // L'ingredient de l'alambic : case 0 du menu, case 3 du conteneur.
        let ingredient = DragSlot {
            index: 0,
            slot_index: 3,
            craft_matrix: false,
            active: true,
            x: 0,
            y: 0,
        };
        assert!(Window::Brewing.accepts(&ingredient));
        // Et il n'est pas la cible du four, qui ne regarde que `slot_index`.
        assert!(!Window::Furnace.accepts(&ingredient));
    }

    #[test]
    fn the_brewing_predicate_counts_menu_slots_not_container_slots() {
        // La 2e potion : case 2 du menu, case 1 du conteneur. Le predicat de
        // Java teste `slot.index`, donc elle est acceptee.
        let second_potion = DragSlot {
            index: 2,
            slot_index: 1,
            craft_matrix: false,
            active: true,
            x: 0,
            y: 0,
        };
        assert!(Window::Brewing.accepts(&second_potion));
        // La premiere case du joueur dans ce menu : index 4, et un index de
        // conteneur de 9 (le rangement commence a 9 dans l'inventaire du joueur).
        let inventory = DragSlot {
            index: 4,
            slot_index: 9,
            craft_matrix: false,
            active: true,
            x: 0,
            y: 0,
        };
        assert!(!Window::Brewing.accepts(&inventory));
        assert!(!Window::Furnace.accepts(&inventory));
        assert!(!Window::Crafting.accepts(&inventory));
    }

    #[test]
    fn an_inactive_slot_is_never_a_target() {
        let mut menu = crafting_menu(4);
        assert_eq!(targets(Window::Crafting, 0, 0, true, &menu).len(), 4);
        menu[1].active = false;
        let found = targets(Window::Crafting, 0, 0, true, &menu);
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|target| target.slot != 1));
    }

    #[test]
    fn a_fluid_ingredient_yields_no_target_at_all() {
        let menu = crafting_menu(9);
        assert!(targets(Window::Crafting, 0, 0, false, &menu).is_empty());
    }

    #[test]
    fn the_target_area_is_the_slot_shifted_by_the_window_and_17_pixels() {
        let menu = crafting_menu(4);
        let found = targets(Window::Crafting, 100, 20, true, &menu);
        // La 3e case de la grille est la 4e du menu, a x = 30, y = 0.
        let third = found
            .iter()
            .find(|target| target.slot == 3)
            .expect("the third grid cell is a target");
        assert_eq!(
            third.area,
            Area {
                x: 130,
                y: 20,
                width: 17,
                height: 17
            }
        );
        assert_eq!(DROP_AREA.value, 17);
    }

    #[test]
    fn only_the_grid_cells_of_the_crafting_menu_are_targets() {
        let menu = crafting_menu(4);
        let found = targets(Window::Crafting, 0, 0, true, &menu);
        assert_eq!(found.len(), 4);
        // La case 0 est la sortie, jamais une cible ; puis 1 a 4 sont la grille.
        assert_eq!(
            found.iter().map(|target| target.slot).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn a_large_crafting_menu_offers_nine_cells() {
        let menu = crafting_menu(9);
        let found = targets(Window::Crafting, 0, 0, true, &menu);
        assert_eq!(found.len(), 9);
        assert_eq!(found.last().map(|target| target.slot), Some(9));
    }

    #[test]
    fn the_furnace_predicate_also_matches_the_first_hotbar_slot() {
        // `FurnaceCraftingGuiHandler.java:58` teste `slot.getSlotIndex() == 0`,
        // c'est-a-dire l'index **dans le conteneur** de la case. La premiere case
        // de la barre rapide du joueur (`new Slot(inv, 0, ...)`) a exactement cet
        // index : elle est donc une cible de depot du four, elle aussi.
        let menu = furnace_menu();
        let found = targets(Window::Furnace, 0, 0, true, &menu);
        assert_eq!(found.len(), 2, "the input and the player's first hotbar slot");
        assert_eq!(
            found.iter().map(|target| target.slot).collect::<Vec<_>>(),
            vec![0, 29],
            "menu 0 is the input, menu 29 is the first hotbar slot"
        );
        // La case de sortie, elle, n'a pas l'index 0 : elle n'est pas une cible.
        assert!(!found.iter().any(|target| target.slot == 1));
    }

    #[test]
    fn the_brewing_menu_offers_its_four_owned_slots_and_nothing_else() {
        let menu = brewing_menu();
        let found = targets(Window::Brewing, 0, 0, true, &menu);
        assert_eq!(found.len(), 4);
        assert_eq!(
            found.iter().map(|target| target.slot).collect::<Vec<_>>(),
            vec![0, 1, 2, 3]
        );
    }

    #[test]
    fn an_empty_menu_has_no_target() {
        assert!(targets(Window::Crafting, 0, 0, true, &[]).is_empty());
    }

    #[test]
    fn the_message_is_the_one_the_three_windows_send() {
        assert_eq!(MESSAGE, "TransferRecipeCraftingTeachingMessage");
    }
}
