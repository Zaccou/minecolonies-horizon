//! Une recette (ou une grille deja remplie) -> les cellules du message, ou le
//! refus qui dit pourquoi rien ne part.
//!
//! Java reference : les trois `Private*TeachingTransferHandler` pour la recette,
//! les trois `*CraftingGuiHandler.updateServer` pour la grille deja remplie, et
//! `core/network/messages/server/TransferRecipeCraftingTeachingMessage.java:86-136`
//! pour ce que le serveur fait des cellules recues.
//!
//! # Une seule carte, deux sources, un drapeau
//!
//! Les six bouts de Java remplissent tous la meme chose : une
//! `Map<Integer, ItemStack>` dont la **cle est un indice de grille** 0 a 8 dans
//! l'ordre 3x3 (ligne par ligne), plus un booleen `complete` qui dit si la
//! grille du menu fait 3x3 ou 2x2. D'ou [`Grid`] et [`Grid::complete`].
//!
//! | Qui remplit | Depuis | Cellules |
//! | --- | --- | --- |
//! | `CraftingGuiHandler.updateServer` | la matrice du menu | 0, 1, 3, 4 (2x2) ou 0..8 (3x3) |
//! | `FurnaceCraftingGuiHandler.updateServer` | la case d'entree du menu | 0 |
//! | `BrewingCraftingGuiHandler.updateServer` | l'ingredient et **la premiere** potion | 0, 1 |
//! | `PrivateCraftingTeachingTransferHandler` | les cases d'entree de la recette | 0, 1, 3, 4, ou 0..8 |
//! | `PrivateSmeltingTeachingTransferHandler` | la premiere case d'entree remplie | 0 |
//! | `PrivateBrewingTeachingTransferHandler` | la case de potion et celle d'ingredient | 0, 1 |
//!
//! # Une cellule absente est une cellule a **effacer**, jamais une cellule a
//! laisser telle quelle
//!
//! Java ecrit la carte entiere et le serveur la relit avec
//! `getOrDefault(slot, ItemStack.EMPTY)` (`TransferRecipeCraftingTeachingMessage.java:98-114`) :
//! une cle qui manque vaut une pile vide, et une pile vide **vide la case**.
//! [`Grid::get`] rend donc `None` pour « ce que l'ecriture doit poser est vide »,
//! et non pour « ne touche pas a cette case ». C'est le sens qui compte pour
//! l'appelant qui ecrit les cases du menu : suivre [`writes`] et poser
//! `None` comme une pile vide.
//!
//! Pour le brassage, ce detail n'est pas anodin : `setContainer(EMPTY)` ecrit la
//! meme pile dans **les trois** cases de potion
//! (`ContainerCraftingBrewingstand.java:286-291`), donc une recette de brassage
//! dont la potion n'est pas resolue **efface les potions en cours**.
//!
//! # Ce que la source dit et que le bon sens refuse
//!
//! 1. **La boucle de l'alambic lit toujours la meme case.** `for (int slot = 1;
//!    slot <= 3; ++slot)` puis `inventory.getSlot(1)` a l'interieur
//!    (`BrewingCraftingGuiHandler.java:69-77`) : la boucle tourne trois fois et
//!    lit trois fois la case 1. Les deuxieme et troisieme potions ne sont donc
//!    jamais lues, meme remplies. [`from_brewing`] prend les trois et n'en lit
//!    qu'une, et un test le mesure.
//! 2. **Le depot de l'alambic n'envoie pas ce qu'on vient de lacher quand la case
//!    d'ingredient est concernee.** `matrix.put(0, inventory.getSlot(0))` lit la
//!    case du menu, ce qui est bien la case d'ingredient — mais la boucle qui
//!    suit, elle, ne regarde que la case 1 (`:68-77`). Le depot remplit donc 0 et
//!    eventuellement 1, jamais 2 ni 3.
//! 3. **Un ingredient hors de la grille est perdu sans un mot.** Une recette
//!    d'entree qui montre plus de neuf cases pose l'indice dans la carte et le
//!    serveur ne le lit jamais (`:96-106` ne lit que 0 a 8). Le port refuse par
//!    [`crate::jei_transfer::Refusal::TooManyInputs`].
//!
//! # Ce que le port ne copie pas
//!
//! Java pose des piles **vides** dans la carte pour les quatre (ou neuf)
//! cellules a effacer ([`Grid::of`] ne fait que les declarer). Ici une cellule
//! n'est retenue que si elle porte un objet : le message est donc plus court a
//! l'envoi (`size()`), et le serveur ne peut pas faire la difference, puisque
//! `getOrDefault` rend exactement la meme chose pour une cle absente et pour une
//! pile vide.

use super::window::Window;
use super::Refusal;
use crate::compatibility::Documented;
use crate::crafting::ItemId;
use std::collections::BTreeMap;

/// Les quatre cellules d'une grille 2x2 ramenees a leurs indices 3x3 :
/// `[0, 1, 3, 4]`.
///
/// Ecrit deux fois dans Java, avec le meme contenu : a l'envoi, ou la 3e case de
/// la matrice devient la cellule 3 (`CraftingGuiHandler.java:75-80`) et au
/// transfert, ou la cellule 3 de la recette revient dans la 3e case
/// (`PrivateCraftingTeachingTransferHandler.java:126-132`).
pub const SMALL_TO_GRID: Documented<[usize; 4]> = Documented::new(
    [0, 1, 3, 4],
    "CraftingGuiHandler.java:75-80, PrivateCraftingTeachingTransferHandler.java:126-132",
);

/// Les cellules de la grille 3x3 qu'une grille 2x2 n'a pas : `2, 5, 6, 7, 8`.
///
/// `ImmutableSet.of(2, 5, 6, 7, 8)` (`PrivateCraftingTeachingTransferHandler.java:91`).
/// Un test verifie que c'est exactement le complement de [`SMALL_TO_GRID`] dans
/// `0..9` — Java l'ecrit a la main, le port garde la main de Java et mesure
/// l'accord.
pub const BLOCKED_SMALL: Documented<[usize; 5]> = Documented::new(
    [2, 5, 6, 7, 8],
    "PrivateCraftingTeachingTransferHandler.java:91",
);

/// La case de la recette de brassage qui porte la **potion** :
/// `getSlotViews(INPUT).get(0)` (`PrivateBrewingTeachingTransferHandler.java:69`).
pub const BREWING_POTION_VIEW: Documented<usize> =
    Documented::new(0, "PrivateBrewingTeachingTransferHandler.java:69");

/// La case de la recette de brassage qui porte l'**ingredient** :
/// `getSlotViews(INPUT).get(3)` (`PrivateBrewingTeachingTransferHandler.java:70`).
///
/// Trois cases de potion viennent avant, dans l'ordre du lecteur de recettes,
/// alors que la carte du message met l'ingredient en cellule 0 et la potion en
/// cellule 1 : l'ordre des cases de la recette et l'ordre des cellules du message
/// sont **inverses**. C'est la seule transformation de ce module qui inverse
/// quelque chose.
pub const BREWING_INGREDIENT_VIEW: Documented<usize> =
    Documented::new(3, "PrivateBrewingTeachingTransferHandler.java:70");

/// Le nombre de cases d'entree qu'une recette de brassage doit montrer pour que
/// Java puisse la lire : l'indice le plus grand plus un, soit quatre.
pub const BREWING_VIEWS: usize = 4;

/// Les quatre cellules d'une grille 2x2 (`new TransientCraftingContainer(this, 2, 2)`,
/// `ContainerCrafting.java:117-122`).
pub const SMALL_CELLS: usize = 4;

/// Les neuf cellules d'une grille 3x3 (`:117-122`).
pub const LARGE_CELLS: usize = 9;

/// Une pile telle que le lecteur de recettes la montre, telle que Java l'ecrit
/// dans le message.
///
/// `net.minecraft.world.item.ItemStack` = un id, un NBT facultatif et un compte.
/// Aucun type du crate ne porte les trois : `crate::inventory::Stack` a le compte
/// mais pas le NBT, `crate::crafting::ItemId` a le NBT mais pas le compte. Ce
/// type est l'accouplement des deux, et rien de plus.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Item {
    id: ItemId,
    count: u32,
}

impl Item {
    /// Un exemplaire de `id`.
    pub fn one(id: ItemId) -> Self {
        Item { id, count: 1 }
    }

    /// Une pile de `count` exemplaires, ou `None` pour un compte nul.
    ///
    /// `ItemStack.setCount(0)` est une pile **vide**, et une pile vide n'est pas
    /// un objet : la case est a effacer, donc pas une cellule de [`Grid`].
    pub fn stack(id: ItemId, count: u32) -> Option<Self> {
        if count == 0 {
            None
        } else {
            Some(Item { id, count })
        }
    }

    pub fn id(&self) -> &ItemId {
        &self.id
    }

    pub fn count(&self) -> u32 {
        self.count
    }
}

/// La carte du message : **indice de grille 3x3 -> pile a poser**, et le drapeau
/// qui dit combien de cellules le serveur lit.
///
/// Voir l'entete du module : une cellule absente est une cellule a effacer.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Grid {
    complete: bool,
    cells: BTreeMap<usize, Item>,
}

impl Grid {
    /// Une grille vide, avec le drapeau que le message portera.
    pub fn of(complete: bool) -> Self {
        Grid {
            complete,
            cells: BTreeMap::new(),
        }
    }

    /// `complete` : la grille du menu fait 3x3 (`ContainerCrafting.isComplete`,
    /// `ContainerCrafting.java:393-396`).
    pub fn complete(&self) -> bool {
        self.complete
    }

    /// Pose une cellule, ou la laisse a effacer pour `None`.
    ///
    /// Java ecrit une pile vide (`matrix.put(i, ItemStack.EMPTY)`) ; ici l'effacement
    /// est l'absence de cellule, ce qui revient au meme a la relecture (voir
    /// l'entete).
    pub fn put(&mut self, index: usize, item: Option<Item>) {
        match item {
            Some(item) => {
                self.cells.insert(index, item);
            }
            None => {
                self.cells.remove(&index);
            }
        }
    }

    /// La pile que cette cellule doit recevoir, `None` pour « effacer ».
    pub fn get(&self, index: usize) -> Option<&Item> {
        self.cells.get(&index)
    }

    /// Les cellules qui portent quelque chose, dans l'ordre des indices — l'ordre
    /// dans lequel Java les ecrit sur le fil n'est pas defini (une `HashMap`), donc
    /// le port choisit le seul ordre qu'il puisse montrer.
    pub fn cells(&self) -> impl Iterator<Item = (&usize, &Item)> + '_ {
        self.cells.iter()
    }

    /// Le nombre de cellules non vides, c'est-a-dire la taille que le message
    /// annonce (`buf.writeInt(itemStacks.size())`,
    /// `TransferRecipeCraftingTeachingMessage.java:68-75`).
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

/// Les cellules que le serveur lit, et la case de menu qui recoit chacune.
///
/// Le message porte des indices de **grille** ; le serveur les ecrit dans des
/// cases de **menu**, qui ne portent pas le meme numero. La traduction, telle
/// quelle :
///
/// | Fenetre | Grille | Case de menu | Source |
/// | --- | --- | --- | --- |
/// | etabli 3x3 | 0..8 | 1..9 | `TransferRecipeCraftingTeachingMessage.java:96-106` |
/// | etabli 2x2 | 0, 1, 3, 4 | 1, 2, 3, 4 | `:108-114` |
/// | four | 0 | 0 | `:118-122` |
/// | alambic | 0 | 0 | `:124-134`, `setInput` |
/// | alambic | 1 | 1, 2 et 3 | `:124-134`, `setContainer` (`ContainerCraftingBrewingstand.java:286-291`) |
///
/// La cellule 1 de l'alambic apparait **trois fois** : c'est une seule potion
/// ecrite dans les trois cases.
pub fn writes(window: Window, complete: bool) -> Vec<(usize, usize)> {
    match window {
        Window::Crafting => {
            if complete {
                (0..LARGE_CELLS).map(|cell| (cell, cell + 1)).collect()
            } else {
                // La cellule est un indice **3x3**, la case de menu est la place
                // dans la matrice **2x2** plus un (le resultat occupe la case 0).
                // Donc `getSlot(3)` recoit la cellule 3, qui est la 3e case du 2x2,
                // et non `cell + 1`.
                SMALL_TO_GRID
                    .value
                    .into_iter()
                    .enumerate()
                    .map(|(small, cell)| (cell, small + 1))
                    .collect()
            }
        }
        Window::Furnace => vec![(0, 0)],
        // `setInput(getSlot(0))` puis `setContainer(getSlot(1)), (2), (3)`.
        Window::Brewing => vec![(0, 0), (1, 1), (1, 2), (1, 3)],
    }
}

/// Ce que la fenetre envoie quand on lache une pile : la matrice du menu, ramenee
/// aux indices de grille.
///
/// `CraftingGuiHandler.updateServer` (`:62-84`) : la grille 3x3 part entiere, la
/// 2x2 se compacte par [`SMALL_TO_GRID`]. `cells` est le contenu de la
/// `CraftingContainer` du menu, **dans son propre ordre** (4 ou 9), pas celui des
/// cases du menu qui commencent par le resultat.
///
/// [`Refusal::GridTooSmall`] pour une matrice plus courte que la taille annoncee :
/// Java lit `getItem(i)` et leve `IndexOutOfBoundsException` (`:67-73`).
pub fn from_craft_grid(complete: bool, cells: &[Option<Item>]) -> Result<Grid, Refusal> {
    let wanted = if complete { LARGE_CELLS } else { SMALL_CELLS };
    if cells.len() < wanted {
        return Err(Refusal::GridTooSmall {
            window: Window::Crafting,
            have: cells.len(),
            wanted,
        });
    }
    let mut grid = Grid::of(complete);
    if complete {
        for (index, cell) in cells.iter().take(LARGE_CELLS).enumerate() {
            grid.put(index, cell.clone());
        }
    } else {
        for (small, cell) in cells.iter().take(SMALL_CELLS).enumerate() {
            grid.put(SMALL_TO_GRID.value[small], cell.clone());
        }
    }
    Ok(grid)
}

/// Ce que la fenetre du four envoie : la case d'entree, et rien d'autre
/// (`FurnaceCraftingGuiHandler.java:61-69`).
pub fn from_furnace(input: Option<Item>) -> Grid {
    let mut grid = Grid::of(false);
    grid.put(0, input);
    grid
}

/// Ce que la fenetre de l'alambic envoie : l'ingredient en cellule 0, et **la
/// premiere** potion en cellule 1 (`BrewingCraftingGuiHandler.java:62-81`).
///
/// Les trois potions sont demandees pour que l'appelant voie la case que Java
/// lit vraiment : la boucle `for (slot = 1; slot <= 3; ++slot)` lit `getSlot(1)`
/// a chaque tour (`:69-77`), donc `potions[1]` et `potions[2]` ne sont jamais
/// envoyees.
pub fn from_brewing(ingredient: Option<Item>, potions: [Option<Item>; 3]) -> Grid {
    let mut grid = Grid::of(false);
    grid.put(0, ingredient);
    // La case 1 du menu, trois fois dans Java : une seule potion.
    grid.put(1, potions.into_iter().next().flatten());
    grid
}

/// Ce que la recette montre, transforme en grille — ou ce qui l'empeche.
///
/// `inputs` est la suite des cases d'entree de la recette **dans l'ordre du
/// lecteur** ; `None` pour une case dont aucun ingredient n'est affiche
/// (`getDisplayedIngredient(...)` rend vide).
///
/// Le retour :
///
/// | Fenetre | Reponse | Pourquoi |
/// | --- | --- | --- |
/// | etabli | `Ok(Some(grid))` toujours | Java envoie, meme une carte vide : les cellules effacees sont celles que la grille n'a pas remplies (`PrivateCraftingTeachingTransferHandler.java:111-136`) |
/// | four | `Ok(Some(grid))` si un ingredient, `Ok(None)` sinon | sans ingredient Java ne fait **rien du tout**, sans erreur (`PrivateSmeltingTeachingTransferHandler.java:68-74`) |
/// | alambic | `Ok(Some(grid))` | les deux cellules partent, potion vide comprise, et `setContainer(EMPTY)` efface les trois potions (`ContainerCraftingBrewingstand.java:286-291`) |
///
/// `complete` n'est lu que pour l'etabli : les deux autres handlers ecrivent
/// `false` en dur (`PrivateSmeltingTeachingTransferHandler.java:80`,
/// `PrivateBrewingTeachingTransferHandler.java:81`), et un test le mesure.
pub fn from_recipe(
    window: Window,
    complete: bool,
    inputs: &[Option<Item>],
) -> Result<Option<Grid>, Refusal> {
    match window {
        Window::Crafting => from_crafting_recipe(complete, inputs).map(Some),
        Window::Furnace => from_smelting_recipe(inputs),
        Window::Brewing => from_brewing_recipe(inputs).map(Some),
    }
}

/// `PrivateCraftingTeachingTransferHandler.java:61-139` : chaque case d'entree de
/// la recette va dans la cellule du meme indice, et la 2x2 refuse celle qui n'a
/// pas de place.
fn from_crafting_recipe(complete: bool, inputs: &[Option<Item>]) -> Result<Grid, Refusal> {
    let mut grid = Grid::of(complete);
    // `inputIndex` avance a chaque case de la recette, remplie ou non (`:108`), et
    // seules les cases remplies sont posees (`:94-107`).
    for (index, shown) in inputs.iter().enumerate() {
        // `inputIndex` avance a chaque case de la recette, remplie ou non (`:108`),
        // et seules les cases remplies sont posees (`:94-107`) : une case vide
        // au-dela de la neuvieme ne pose rien et ne dit donc rien.
        let Some(item) = shown else {
            continue;
        };
        if index >= LARGE_CELLS {
            return Err(Refusal::TooManyInputs {
                at: index,
                cells: LARGE_CELLS,
            });
        }
        if !complete && BLOCKED_SMALL.value.contains(&index) {
            return Err(Refusal::DoesNotFit { at: index });
        }
        grid.put(index, Some(item.clone()));
    }
    Ok(grid)
}

/// `PrivateSmeltingTeachingTransferHandler.java:60-86` : le **premier** ingredient
/// affiche, et rien si la recette n'en montre aucun.
fn from_smelting_recipe(inputs: &[Option<Item>]) -> Result<Option<Grid>, Refusal> {
    // `.flatMap(slot -> slot.getDisplayedIngredient(...).stream()).findFirst()`
    // (`:69-72`).
    let Some(item) = inputs.iter().flatten().next() else {
        return Ok(None);
    };
    let mut grid = Grid::of(false);
    grid.put(0, Some(item.clone()));
    Ok(Some(grid))
}

/// `PrivateBrewingTeachingTransferHandler.java:58-86` : la potion et l'ingredient,
/// dans cet ordre inverse.
fn from_brewing_recipe(inputs: &[Option<Item>]) -> Result<Grid, Refusal> {
    if inputs.len() < BREWING_VIEWS {
        // `getSlotViews(INPUT).get(3)` (`:70`) sur une recette qui montre moins de
        // quatre cases : Java leve, le port refuse par son nom.
        return Err(Refusal::NotEnoughInputs {
            window: Window::Brewing,
            have: inputs.len(),
            wanted: BREWING_VIEWS,
        });
    }
    let mut grid = Grid::of(false);
    // La case 3 de la recette (l'ingredient) va en cellule 0, la case 0 (la potion)
    // en cellule 1 (`:72-74`).
    grid.put(0, inputs[BREWING_INGREDIENT_VIEW.value].clone());
    grid.put(1, inputs[BREWING_POTION_VIEW.value].clone());
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str) -> Item {
        Item::one(ItemId::parse("ingredient", name).expect("a literal id in a test is valid"))
    }

    fn none() -> Option<Item> {
        None
    }

    /// Une recette 2x2 qui tient : les quatre cellules `0, 1, 3, 4`, c'est-a-dire
    /// deux en haut et deux en dessous.
    fn small_recipe() -> Vec<Option<Item>> {
        vec![
            Some(item("minecraft:oak_planks")),
            Some(item("minecraft:oak_planks")),
            None,
            Some(item("minecraft:oak_planks")),
            Some(item("minecraft:oak_planks")),
            None,
            None,
            None,
            None,
        ]
    }

    #[test]
    fn a_two_by_two_grid_compacts_through_the_shared_table() {
        let cells = [
            Some(item("minecraft:oak_planks")),
            Some(item("minecraft:stick")),
            Some(item("minecraft:coal")),
            Some(item("minecraft:iron_ingot")),
        ];
        let grid = from_craft_grid(false, &cells).expect("four cells for a 2x2");
        assert!(!grid.complete());
        assert_eq!(grid.len(), 4);
        // La 3e case de la matrice est la cellule 3, la 4e la cellule 4.
        assert_eq!(
            grid.get(0).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:oak_planks")
        );
        assert_eq!(
            grid.get(3).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:coal")
        );
        assert_eq!(
            grid.get(4).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:iron_ingot")
        );
        // Et rien dans les cinq cellules que la 2x2 n'a pas.
        for blocked in BLOCKED_SMALL.value {
            assert_eq!(grid.get(blocked), None, "cell {blocked} is not a 2x2 cell");
        }
    }

    #[test]
    fn a_two_by_two_grid_that_is_too_short_is_refused_by_name() {
        let cells = [Some(item("minecraft:stick")), None, None];
        let refusal = from_craft_grid(false, &cells).expect_err("three cells, four wanted");
        assert_eq!(refusal.name(), "jei.refusal.grid_too_small");
        assert_eq!(
            refusal,
            Refusal::GridTooSmall {
                window: Window::Crafting,
                have: 3,
                wanted: 4
            }
        );
    }

    #[test]
    fn a_three_by_three_grid_keeps_the_indices_java_keeps() {
        let mut cells: Vec<Option<Item>> = (0..9).map(|i| Some(item(&format!("minecraft:i{i}")))).collect();
        cells[4] = None;
        let grid = from_craft_grid(true, &cells).expect("nine cells for a 3x3");
        assert!(grid.complete());
        assert_eq!(grid.len(), 8, "the empty cell is not written");
        assert_eq!(grid.get(4), None);
        assert_eq!(
            grid.get(8).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:i8")
        );
    }

    #[test]
    fn a_three_by_three_grid_of_four_cells_is_refused() {
        let cells = [None, None, None, None];
        assert_eq!(
            from_craft_grid(true, &cells).expect_err("four is a 2x2"),
            Refusal::GridTooSmall {
                window: Window::Crafting,
                have: 4,
                wanted: 9
            }
        );
    }

    #[test]
    fn the_furnace_sends_its_input_in_cell_zero() {
        let grid = from_furnace(Some(item("minecraft:raw_iron")));
        assert_eq!(grid.len(), 1);
        assert!(!grid.complete());
        assert!(grid.get(0).is_some());
    }

    #[test]
    fn an_empty_furnace_sends_a_message_that_clears_the_input() {
        // Java pose quand meme la cellule (`matrix.put(0, ...)`), avec une pile vide.
        let grid = from_furnace(None);
        assert!(grid.is_empty());
        assert_eq!(grid.get(0), None);
        // La cellule 0 est quand meme ecrite par le serveur : voir `writes`.
        assert_eq!(writes(Window::Furnace, false), vec![(0, 0)]);
    }

    #[test]
    fn the_brewing_window_sends_the_ingredient_and_the_first_potion() {
        let grid = from_brewing(
            Some(item("minecraft:nether_wart")),
            [Some(item("minecraft:potion")), None, None],
        );
        assert_eq!(grid.len(), 2);
        assert_eq!(
            grid.get(0).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:nether_wart")
        );
        assert_eq!(
            grid.get(1).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:potion")
        );
    }

    #[test]
    fn the_brewing_window_reads_only_the_first_potion() {
        // La boucle de Java lit `getSlot(1)` trois fois
        // (`BrewingCraftingGuiHandler.java:69-77`) : les deux autres potions ne
        // partent jamais.
        let grid = from_brewing(
            None,
            [
                None,
                Some(item("minecraft:potion")),
                Some(item("minecraft:splash_potion")),
            ],
        );
        assert_eq!(grid.get(1), None);
        assert_eq!(grid.len(), 0);
    }

    #[test]
    fn a_two_by_two_recipe_that_fits_is_fully_transferred() {
        let grid = from_recipe(Window::Crafting, false, &small_recipe())
            .expect("a 2x2 recipe reaches the 2x2 grid")
            .expect("the crafting handler always sends");
        assert_eq!(grid.len(), 4);
        assert_eq!(
            grid.cells().map(|(cell, _)| *cell).collect::<Vec<_>>(),
            vec![0, 1, 3, 4]
        );
    }

    #[test]
    fn a_recipe_with_a_top_right_ingredient_does_not_fit_a_two_by_two() {
        // La case 2 est le coin haut-droit du 3x3 : la 2x2 n'en a pas.
        let mut recipe = small_recipe();
        recipe[2] = Some(item("minecraft:redstone"));
        let refusal = from_recipe(Window::Crafting, false, &recipe)
            .expect_err("a 3x3-only cell is refused");
        assert_eq!(refusal, Refusal::DoesNotFit { at: 2 });
        assert_eq!(refusal.name(), "jei.refusal.does_not_fit");
        // Et c'est la cle de JEI, pas une des notres.
        assert_eq!(
            crate::jei_transfer::TOO_LARGE_KEY.value,
            "jei.tooltip.error.recipe.transfer.too.large.player.getInventory()"
        );
    }

    #[test]
    fn the_same_recipe_fits_a_three_by_three_grid() {
        let mut recipe = small_recipe();
        recipe[2] = Some(item("minecraft:redstone"));
        recipe[8] = Some(item("minecraft:gunpowder"));
        let grid = from_recipe(Window::Crafting, true, &recipe)
            .expect("a 3x3 grid holds it")
            .expect("the crafting handler always sends");
        assert!(grid.complete());
        assert_eq!(grid.len(), 6);
        assert!(grid.get(2).is_some());
        assert!(grid.get(8).is_some());
    }

    #[test]
    fn a_recipe_showing_more_cells_than_the_grid_has_is_refused() {
        // Dix cases d'entree : Java ecrirait la dixieme dans la carte et le serveur
        // ne la lirait jamais (`:96-106`).
        let recipe: Vec<Option<Item>> = (0..10)
            .map(|i| Some(item(&format!("minecraft:i{i}"))))
            .collect();
        assert_eq!(
            from_recipe(Window::Crafting, true, &recipe).expect_err("ten cells, nine at most"),
            Refusal::TooManyInputs {
                at: 9,
                cells: 9
            }
        );
    }

    #[test]
    fn an_empty_cell_past_the_ninth_is_not_a_refusal() {
        // Java n'ecrit que les cases remplies (`:94-107`) : une dixieme case vide ne
        // pose rien, donc il n'y a rien a refuser.
        let mut recipe: Vec<Option<Item>> = (0..9)
            .map(|i| Some(item(&format!("minecraft:i{i}"))))
            .collect();
        recipe.push(None);
        let grid = from_recipe(Window::Crafting, true, &recipe)
            .expect("nothing is posed past the ninth cell")
            .expect("always sent");
        assert_eq!(grid.len(), 9);
    }

    #[test]
    fn an_empty_cell_of_the_recipe_does_not_shift_later_cells() {
        // `inputIndex` avance a chaque case de la recette, remplie ou non (`:108`).
        let recipe = [
            Some(item("minecraft:oak_planks")),
            None,
            Some(item("minecraft:stick")),
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let grid = from_recipe(Window::Crafting, true, &recipe)
            .expect("it fits")
            .expect("always sent");
        assert_eq!(grid.len(), 2);
        assert!(grid.get(0).is_some());
        assert_eq!(grid.get(1), None);
        assert!(
            grid.get(2).is_some(),
            "the stick stays in the cell the recipe shows it in"
        );
    }

    #[test]
    fn the_furnace_takes_the_first_displayed_input() {
        let recipe = [
            none(),
            Some(item("minecraft:raw_iron")),
            Some(item("minecraft:raw_gold")),
        ];
        let grid = from_recipe(Window::Furnace, false, &recipe)
            .expect("the furnace never refuses")
            .expect("one ingredient is enough");
        assert_eq!(grid.len(), 1);
        assert_eq!(
            grid.get(0).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:raw_iron")
        );
    }

    #[test]
    fn the_furnace_ignores_every_input_after_the_first() {
        let recipe = [
            Some(item("minecraft:raw_iron")),
            Some(item("minecraft:raw_gold")),
        ];
        let grid = from_recipe(Window::Furnace, false, &recipe)
            .expect("never refuses")
            .expect("one ingredient");
        assert_eq!(grid.len(), 1, "the second input is not sent");
    }

    #[test]
    fn a_furnace_recipe_without_a_displayed_input_sends_nothing_at_all() {
        let recipe = [none(), none()];
        assert_eq!(
            from_recipe(Window::Furnace, false, &recipe),
            Ok(None),
            "Java returns null and sends no message (`:74`)"
        );
        // Meme une recette vide de cases ne dit rien.
        assert_eq!(from_recipe(Window::Furnace, false, &[]), Ok(None));
    }

    #[test]
    fn the_smelting_message_never_claims_a_three_by_three_grid() {
        // `new TransferRecipeCraftingTeachingMessage(guiIngredients, false)`
        // (`PrivateSmeltingTeachingTransferHandler.java:80`).
        let grid = from_recipe(Window::Furnace, true, &[Some(item("minecraft:raw_iron"))])
            .expect("never refuses")
            .expect("one ingredient");
        assert!(!grid.complete(), "the caller's flag is not read for a furnace");
    }

    #[test]
    fn the_brewing_recipe_reverses_the_two_orders() {
        // Cases du lecteur : potion, potion, potion, ingredient.
        let recipe = [
            Some(item("minecraft:potion")),
            Some(item("minecraft:potion")),
            Some(item("minecraft:potion")),
            Some(item("minecraft:nether_wart")),
        ];
        let grid = from_recipe(Window::Brewing, false, &recipe)
            .expect("four views are enough")
            .expect("the brewing handler always sends");
        // Cellule 0 = l'ingredient, cellule 1 = la potion.
        assert_eq!(
            grid.get(0).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:nether_wart")
        );
        assert_eq!(
            grid.get(1).map(Item::id).map(|id| id.name().as_str()),
            Some("minecraft:potion")
        );
        assert_eq!(grid.len(), 2);
    }

    #[test]
    fn a_brewing_recipe_with_fewer_than_four_views_is_refused_by_name() {
        let recipe = [Some(item("minecraft:potion")), None, None];
        assert_eq!(
            from_recipe(Window::Brewing, false, &recipe).expect_err("three views, four read"),
            Refusal::NotEnoughInputs {
                window: Window::Brewing,
                have: 3,
                wanted: 4
            }
        );
    }

    #[test]
    fn a_brewing_recipe_without_a_potion_sends_an_empty_cell_that_clears_the_potions() {
        // `setContainer(EMPTY)` ecrit la meme pile dans les trois cases de potion
        // (`ContainerCraftingBrewingstand.java:286-291`).
        let recipe = [
            None,
            None,
            None,
            Some(item("minecraft:nether_wart")),
        ];
        let grid = from_recipe(Window::Brewing, false, &recipe)
            .expect("four views")
            .expect("always sent");
        assert_eq!(grid.len(), 1);
        assert_eq!(grid.get(1), None);
        // Et la cellule 1 est quand meme ecrite par le serveur, trois fois.
        assert_eq!(
            writes(Window::Brewing, false)
                .into_iter()
                .filter(|(cell, _)| *cell == 1)
                .count(),
            3
        );
    }

    #[test]
    fn the_brewing_message_never_claims_a_three_by_three_grid() {
        let recipe = [
            Some(item("minecraft:potion")),
            None,
            None,
            Some(item("minecraft:nether_wart")),
        ];
        let grid = from_recipe(Window::Brewing, true, &recipe)
            .expect("four views")
            .expect("always sent");
        assert!(!grid.complete());
    }

    #[test]
    fn the_small_crafting_write_table_is_the_compaction_plus_one() {
        // `getSlot(1) <- 0`, `getSlot(2) <- 1`, `getSlot(3) <- 3`, `getSlot(4) <- 4`.
        assert_eq!(
            writes(Window::Crafting, false),
            vec![(0, 1), (1, 2), (3, 3), (4, 4)]
        );
    }

    #[test]
    fn the_large_crafting_write_table_is_nine_slots() {
        let table = writes(Window::Crafting, true);
        assert_eq!(table.len(), 9);
        assert_eq!(table.first(), Some(&(0, 1)));
        assert_eq!(table.last(), Some(&(8, 9)));
        // Chaque cellule ecrit une case distincte.
        let mut slots: Vec<usize> = table.iter().map(|(_, slot)| *slot).collect();
        slots.dedup();
        assert_eq!(slots.len(), 9);
    }

    #[test]
    fn the_furnace_write_table_is_its_input() {
        assert_eq!(writes(Window::Furnace, false), vec![(0, 0)]);
    }

    #[test]
    fn the_brewing_write_table_writes_one_potion_into_three_slots() {
        assert_eq!(
            writes(Window::Brewing, false),
            vec![(0, 0), (1, 1), (1, 2), (1, 3)]
        );
    }

    #[test]
    fn every_cell_the_transfer_fills_is_a_cell_the_server_reads() {
        // La couture entre les deux moities : ce que la recette remplit doit etre
        // exactement ce que le message d'une grille de meme taille fait ecrire.
        for (window, complete) in [
            (Window::Crafting, false),
            (Window::Crafting, true),
            (Window::Furnace, false),
            (Window::Brewing, false),
        ] {
            let read: Vec<usize> = writes(window, complete).into_iter().map(|(cell, _)| cell).collect();
            // Pour l'alambic la cellule 1 apparait trois fois : on deduplique.
            let mut unique = read.clone();
            unique.sort_unstable();
            unique.dedup();
            if window == Window::Crafting {
                assert_eq!(unique.len(), if complete { 9 } else { 4 });
            }
            assert!(
                read.iter().all(|cell| *cell < LARGE_CELLS),
                "{window:?} writes a cell outside the 3x3 grid"
            );
        }
    }

    #[test]
    fn the_blocked_cells_are_the_complement_of_the_compaction() {
        let mut all: Vec<usize> = SMALL_TO_GRID.value.to_vec();
        all.extend(BLOCKED_SMALL.value);
        all.sort_unstable();
        assert_eq!(
            all,
            (0..LARGE_CELLS).collect::<Vec<_>>(),
            "the two tables must cover 0..9 exactly once"
        );
        // Et l'ordre de `SMALL_TO_GRID` est celui d'une lecture en lignes.
        assert_eq!(SMALL_TO_GRID.value, [0, 1, 3, 4]);
    }

    #[test]
    fn an_absent_cell_is_a_cell_to_clear() {
        // Ce que l'appelant doit comprendre : `get` rend `None` pour une cellule
        // que l'ecriture doit vider, pas pour une cellule a laisser en place.
        let grid = Grid::of(false);
        assert_eq!(grid.get(0), None);
        assert_eq!(writes(Window::Furnace, false), vec![(0, 0)]);
        // Une grille vide envoyee au four efface donc son entree, et c'est ce que
        // Java fait aussi (`getOrDefault(0, EMPTY)`).
        assert!(grid.is_empty());
    }

    #[test]
    fn a_stack_of_zero_is_not_an_item() {
        let id = ItemId::parse("ingredient", "minecraft:stick").expect("a literal id");
        assert_eq!(Item::stack(id.clone(), 0), None);
        assert_eq!(
            Item::stack(id.clone(), 3).map(|item| item.count()),
            Some(3)
        );
        assert_eq!(Item::one(id).count(), 1);
    }

    #[test]
    fn putting_none_removes_a_cell_that_was_there() {
        let mut grid = Grid::of(false);
        grid.put(0, Some(item("minecraft:stick")));
        assert_eq!(grid.len(), 1);
        grid.put(0, None);
        assert_eq!(grid.len(), 0);
        assert_eq!(grid.get(0), None);
    }

    #[test]
    fn the_cells_come_out_in_index_order_not_in_insertion_order() {
        let mut grid = Grid::of(false);
        grid.put(4, Some(item("minecraft:d")));
        grid.put(0, Some(item("minecraft:a")));
        grid.put(3, Some(item("minecraft:c")));
        assert_eq!(
            grid.cells().map(|(cell, _)| *cell).collect::<Vec<_>>(),
            vec![0, 3, 4]
        );
    }
}
