# `jei_transfer` — ce qui manque, avec la recherche faite

Chaque entree dit **ce que Java fait** (`fichier.java:ligne`), **la primitive Horizon qui le
couvrirait** — ou la preuve qu'aucune ne le couvre — et **ce que le port fait a la place**.
Aucune de ces fonctions n'est ecrite en code fictif.

## La recherche, pour toutes les entrees

Trois passes, refaites pour ce dossier :

1. `ls crates/horizon-mod-vocab/src/hooks/ | wc -l` → **752 fichiers de hooks**, lus par nom
   pour ce dossier : `menu_transfer`, `menu_slot_rules`, `menu_clicked`, `menu_button`,
   `menu_quick_move`, `menu_extra_data`, `menu_links`, `panel_event`, `screen_click`,
   `screen_mouse_button_pressed_pre`, `screen_mouse_dragged_pre`, `screen_exclusion_areas`,
   `recipe_sources`, `player_recipe_book_click`, `recipes_received`, `gui_layer_*`.
2. `grep -n "^    fn " crates/horizon-mod-vocab/src/host/recipes.rs` → les **14** methodes du
   lecteur de recettes : `recipes_of_type`, `recipe_ingredient`, `recipe_result`,
   `known_recipes`, `recipe_book_category`, `panel_items`, `panel_style`, `place_recipe`,
   `transfer_recipe`, `transfer_recipe_id`, `transfer_recipe_check`, `recipe_book_ids`,
   `recipe_ingredient_item_keys`, `recipe_ingredient_test`.
3. Une recherche par mot sur toute la crate, pour chaque notion du dossier : `ghost`,
   `ghost_ingredient`, `drag` (dans le sens d'un ingredient qu'on lache), `open.categor`,
   `MenuSlot`, `RecipeTransferResult`.

Ce qui tranche : **`ghost` n'apparait que deux fois** dans `horizon-mod-vocab`
(`host/recipes.rs:93` pour une recette manquante de la barre de recettes, `hooks/notes.rs:1440`
pour une recette fantome au sens du livre de recettes) et **jamais** au sens de JEI
(`IGhostIngredientHandler`). Aucun hook ne s'appelle `ghost_ingredient` ni `drag`.

---

## 1. Le depot d'un ingredient : le point de depart n'existe pas

**Publie** : un ingredient glisse depuis le lecteur de recettes vers une case de la fenetre,
sans le mode triche. Java participe aux **deux** bouts :

- la liste des cases cibles et le depot lui-meme —
  `IGhostIngredientHandler.getTargetsTyped` (`AbstractTeachingGuiHandler.java:71-105`) : la zone
  de chaque case (`new Rect2i(left + slot.x, top + slot.y, 17, 17)`, `:84`), puis
  `slot.set((ItemStack) ingredient)` a l'acceptation (`:98`) ;
- l'ecriture de la case, cote client, immediatement suivie de l'envoi de la grille
  (`updateServer`, `:99`).

**Realite** : trois primitives couvrent la **fin** du chemin, aucune le **debut**.

| Ce qu'il faudrait | Ce qui existe |
| --- | --- |
| savoir qu'un glisser a commence, et avec quel ingredient | rien : aucun hook de glisser, `ghost` absent de la crate (voir la recherche) |
| les cases cibles et leur rectangle | rien de generique ; `screen_click` (`hooks/screen_click.rs`) donne un clic sur un ecran de bloc, pas une cible de depot |
| ecrire la case | `ItemPlace::MenuSlot { menu, slot }` (`item/item_place.rs:96-101`) ecrit la case d'un menu ouvert et son inventaire de joueur — la fin du chemin est couverte |
| refuser une case a un objet | `menu_slot_rules` (`hooks/menu_slot_rules.rs`, `side = "both"`, `contract = "listen"`) : `may_place` par case, c'est-a-dire le `Slot.mayPlace` du menu |

**Ce que le port fait** : `window::targets` rend la liste des cases cibles avec leurs rectangles,
et `window::Window::accepts` porte les trois predicats ; l'ecriture d'une case et son envoi sont
laisses a l'appelant, qui a `ItemPlace::MenuSlot` pour l'un et `menu_transfer` (§2) pour l'autre.
Le port ne dessine ni la cible ni la pile fantome : ce serait le debut du chemin, et il n'existe
pas.

---

## 2. Le message de transfert : remplace, pas manquant

**Publie** : `TransferRecipeCraftingTeachingMessage`, un paquet client -> serveur qui porte une
`Map<Integer, ItemStack>` d'indices de grille plus un drapeau `complete`
(`core/network/messages/server/TransferRecipeCraftingTeachingMessage.java:47-76`), et son
execution serveur qui ecrit les cases du menu (`:86-136`).

**Realite** : le hook `menu_transfer` (`hooks/menu_transfer.rs`, `side = "server"`, `contract =
"replace"`) fait exactement ce travail, en mieux : il recoit le joueur, le **type** de menu, la
position du bloc, l'id de la recette, `max` et `dry_run`, et rend un `RecipeTransferResult`
(`item/recipe_book.rs:43-53`) : `Moves`, `Missing`, `NoRoom`, `NotIntoMenu`. Cote client,
`RecipesClientHost::transfer_recipe_id(recipe, max)` et `transfer_recipe_check(book_id)`
(`host/recipes.rs:100`, `:123`) sont le bouton « + » et sa verification a blanc, et
`RecipeTransferCheck.missing_cells` (`:60-67`) nomme les cases que rien ne remplit — c'est le
`missing_cells` que Java n'a pas et qui remplace l'infobulle de refus.

**Ce que le port fait** : `grid::Grid` est la carte, `grid::writes` la traduction cellule -> case
de menu (la partie que `menu_transfer` laisse au part), et `Refusal::result` rend le
`RecipeTransferResult` qui dit la meme chose. Ce qui **manque** est plus etroit :

| Manque | Detail |
| --- | --- |
| le pre-remplissage client | Java ecrit la matrice du client **avant** d'envoyer (`PrivateCraftingTeachingTransferHandler.java:113-132`). Avec `menu_transfer` le deplacement est fait par le part, cote serveur et sur les vrais emplacements : il n'y a plus de grille client a pre-remplir, donc rien a porter — mais le port garde `from_craft_grid` parce que le **depot** d'un seul ingredient en a besoin, lui |
| `dry_run` | Java n'a pas d'equivalent : `transferRecipe` repond `null` ou une erreur, sans distinguer « verifier » de « faire ». `menu_transfer` a les deux, et `Refusal::result` ne dit rien du `dry_run` — c'est l'appelant qui le passe |

---

## 3. La zone cliquable « voir les recettes » : le clic se prend, l'ouverture n'existe pas

**Publie** : `IGuiClickableArea.createBasic(90, 34, 22, 17, category.getRecipeType())`
(`CraftingGuiHandler.java:45`, `FurnaceCraftingGuiHandler.java:44`) et `(34, 15, 44, 34)` pour
l'alambic (`BrewingCraftingGuiHandler.java:45`) : un clic sur ce rectangle ouvre la categorie du
metier dans le lecteur de recettes.

**Realite** : le clic se prend (`screen_click`, `hooks/screen_click.rs`, `side = "client"`,
`contract = "replace"`, un ecran de bloc sans case ; `panel_event`, `hooks/panel_event.rs`, pour
le panneau du mod lui-meme). **L'ouverture d'une categorie, non** : aucune methode de
`RecipesClientHost` ne prend un id de categorie, et le panneau du lecteur n'affiche qu'une
**liste d'objets** (`panel_items`, `host/recipes.rs:74`, `panel_style`, `:87`) — pas une page de
recette (voir `crate::compatibility::MANQUANT` §1, meme constat cote affichage).

**Ce que le port fait** : `window::Window::button` porte les trois rectangles et
`category::resolve` decide *si* la zone existe (module qui enseigne le type **et** categorie
publiee pour ce metier). L'action reste dehors : le port s'arrete a « ce rectangle ouvre cette
categorie », et ce qui ouvrirait la categorie n'existe pas dans le SDK.

---

## 4. `getMenuType()` vide : une decision, pas un trou

**Publie** : les trois handlers rendent `Optional.empty()` pour le type de menu
(`PrivateCraftingTeachingTransferHandler.java:40-45`,
`PrivateSmeltingTeachingTransferHandler.java:37-42`,
`PrivateBrewingTeachingTransferHandler.java:44-49`), et JEI les fait correspondre par la **classe
du conteneur** seule.

**Realite** : Horizon nomme les menus par un id, et `menu_transfer` recoit `menu: &str`. Un
conteneur sans id n'aurait donc pas de part a interroger.

**Ce que le port fait** : `window::Window::container` garde le nom de la classe, et la couture
avec les menus deja portes est mesuree par un test contre
`crate::client_gui::containers::menu(...)` — les trois paires fenetre/conteneur y sont deja
ecrites depuis les constructeurs. Le passage du nom de conteneur a l'id de menu est du ressort de
l'appelant, qui seul sait sous quel id il enregistre son menu.

---

## 5. Ce qui n'est pas un manque

- **La grille et ses cellules** : entierement portee (`grid`), sans dependance a une API du jeu.
- **Les trois predicats de case** : entierement portes (`window::Window::accepts`), y compris le
  fait que le four attrape aussi la premiere case de la barre rapide du joueur.
- **La resolution de la categorie** : entierement portee (`category`), y compris les deux portes
  (type enseigne, categorie publiee) et le refus sur cle en double.
- **Les trois types de recette qui ont un transfert** : entierement portes
  (`window::for_recipe_type`), et le fait qu'aucune categorie du mod n'en a un est mesure par un
  test.
