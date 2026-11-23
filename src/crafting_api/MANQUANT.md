# MANQUANT — ce que `src/crafting_api/` demande et que le port n'a pas

Écrit par l'agent qui a porté la partie **valeurs** de `api/crafting/`. Chaque
point est vérifié dans `minecolonies-src/`, dans `.horizon/sdk/api/crates/` ou
dans ce dépôt ; rien n'est supposé. Ce qui suit n'est **pas** dans le code : un
appel inventé serait pire qu'un trou nommé.

Mesuré le 23/11/2026 : `api/crafting/` = **20 fichiers, 3 352 lignes**
(`wc -l`), plus `registry/` (3 fichiers). Avant ce lot, `src/crafting/` en
couvrait 7 entièrement (`CompostRecipe`, `ZeroWasteRecipe`, `ModRecipeTypes`,
`ModCraftingTypes`, `AbstractRecipeType`, `ClassicRecipe`, `MultiOutputRecipe`)
et 3 par un nom seulement (`ItemStorage` réduit à un couple item/compte dans
`crafting::crafter::Input`, la taille de grille dans les tables `ai_*`, les
fabriques par leurs constantes). Les 10 restants sont ce module.

---

## 1. La durabilité n'existe pas dans l'identité d'un item

`ItemStorage` porte deux drapeaux (`ItemStorage.java:29`, `:34`) et
`ignore_damage` **n'a aucun répondant** ici : 26.3 n'a plus de valeur de dégât sur
une pile, c'est la composante `minecraft:damage`, et l'identité d'item de ce port
est un nom plus un suffixe SNBT (`crate::crafting::ItemId`,
`ItemStackUtils.java:791-802`).

Ce que je voulais faire : `ItemStorage.ignore_damage` est conservé (Java le met à
`true` pour toute ligne lue d'un fichier, `:159`, et `matchDefinitionEquals` le
compare, `:274-278`) mais **rien ne le lit**. Conséquence concrète : deux pioches
du même id, l'une neuve et l'autre usée, sont **le même** `ItemStorage`. Java les
distingue (`ItemStackUtils.java:555-557`, `getDamageValue()`), donc une recette
qui exige une pioche intacte ne peut pas être exprimée ici.

Ce qu'il faudrait : un état de composantes dans l'identité de l'item, ou un
`Host::item_default_component(item, "minecraft:damage")` appelé à la frontière
(`crates/horizon-mod-vocab/src/host/items.rs:30` en expose déjà la lecture par
nom de composante). Le second ne suffit pas : il répond sur un *plan* d'item, pas
sur une pile qui a vécu.

## 2. `matchNBTExactly` ne diffère pas de la comparaison ordinaire

`ExactMatchItemStorage.equals` appelle la variante à six arguments avec
`matchNBTExactly = true` (`ExactMatchItemStorage.java:31`, sixième paramètre à
`ItemStackUtils.java:545-600`). En Java, la différence avec la comparaison
ordinaire ne se voit que sur les items qui ont des clés NBT « vérifiées » : la
comparaison normale ne regarde que celles-là (`ItemStackUtils.java:582-600`,
`CHECKED_NBT_KEYS`, alimentées par `core/generation/ItemNbtCalculator.java`), la
comparaison exacte regarde tout le tag.

Ce que j'ai fait : `ExactMatch` est un type à part (donc la comparaison croisée
avec un `ItemStorage` simple ne s'écrit pas), mais sa comparaison est la même
égalité de texte que celle du type simple, faute de sémantique NBT dans le port —
le suffixe est une chaîne, jamais un arbre de tags.

Ce qu'il faudrait : analyser le suffixe en arbre et lire
`crate::generation::nbt` (le port de `ItemNbtCalculator`, 253 lignes) pour la
liste des clés vérifiées par item. Tant que ce n'est pas fait, un `ExactMatch` et
un `ItemStorage` qui ignorent tous deux le NBT répondent la même chose.

## 3. Les sources de vanilla ne sont pas dans l'espace de travail

`ShapelessRecipe.matches` et `ShapedRecipe.matches` ne sont nulle part sous
`/workspace` : ni `minecolonies-src`, ni `strukturize-src`, ni le SDK. Le fichier
`src/crafting/zero_waste.rs` a déjà buté dessus et l'écrit (`:62-67`).

Ce que j'ai fait : la règle de forme est **énoncée** dans `grid.rs` (chaque entrée
satisfaite par une case distincte et non vide, aucune case restante) et adossée
aux deux seuls sites du dépôt qui la nomment — `ZeroWasteRecipe extends
ShapelessRecipe` (`ZeroWasteRecipe.java:38`) et le matcher du port
(`src/crafting/zero_waste.rs:97-119`) — plus la raison pour laquelle les positions
sont déjà perdues (`IGenericRecipe.java:80-82`).

Ce qu'il faudrait : la source de 1.20.1 (ou de 26.3) pour vérifier deux détails
que personne ici ne peut prouver — l'ordre de consommation (glouton, premier
match) et le traitement d'une pile qui pourrait servir deux entrées. Le port est
**plus strict** que le glouton sur le second : il cherche une affectation complet
(`grid::fit`, seconde passe) au lieu de refuser sur un ordre malheureux.

## 4. Les « restes d'artisanat » ne sont pas exposés

`processInputsAndTools` déduit un conteneur du reste d'artisanat de chaque entrée
quand la liste des sorties secondaires est `null`
(`RecipeStorage.java:374-379`, `getCraftingRemainingItem`), et `canFulfill` s'en
sert pour ne pas multiplier un conteneur qui revient (`:514-518`).

Ce que j'ai fait : la branche `null` n'a **aucun appelant** dans le port (le
constructeur prend toujours une liste), et `can_fulfill` multiplie donc toute
entrée qui n'est pas une sortie gardée. C'est l'answer conservatrice : un seau
qui revient dans une recette sans sortie secondaire est compté `amount * qty`
alors que Java le compte `amount`. Le refus est donc possiblement trop sévère,
jamais trop indulgent.

Ce qu'il faudrait : le hook de reste d'artisanat côté moteur (la table
`minecraft:crafting_remaining_item` d'une recette), à appeler à la frontière et à
passer à `RecipeStorage::builder`. Le type est prêt : un `ItemStorage` de plus
dans `secondary_outputs` suffit, c'est la lecture qui manque.

## 5. Pas de jeton, donc pas de `IRecipeManager`

`IRecipeManager` (77 lignes) est la table `IToken -> IRecipeStorage` d'un monde :
`getRecipes`, `addRecipe`, `checkOrAddRecipe`, `registerUse`, `write(CompoundTag)`,
`read(CompoundTag)` (`IRecipeManager.java:11-77`). Rien de tout cela n'est ici :
`IToken` appartient au système de requêtes, et sa sérialisation passe par
`StandardFactoryController` (`RecipeStorage.java:331`).

Ce que j'ai fait : `RecipeStorage` n'a pas de champ `token`, et
`RecipeStorage::same_recipe` est la comparaison que `checkOrAddRecipe` utilise
(« la même recette est-elle déjà connue ? »). Le reste de la classe — un
dictionnaire — n'apporte aucune règle et attend son propriétaire.

Ce qu'il faudrait : `crate::requests` (jeton + `IFactoryController`) d'abord, puis
un `RecipeManager` dans ce module, avec `crate::persistence` pour le
`CompoundTag`. À ce moment-là `RecipeStorage::same_recipe` devient le test
d'insertion, sans changement.

## 6. Les tables de butin ne se tirent pas sans niveau

`RecipeStorage.insertCraftedItems` remplace `lootTable` par la table du serveur et
la tire (`:797-805`), et c'est ce qui donne son sens à une recette « loot » sans
sortie primaire (`IGenericRecipe.java:47-53`).

Ce que j'ai fait : `loot_table` est conservé et comparé (`same_recipe`), et
`GenericRecipe::primary_output` rend `None` pour une telle recette — le contrat de
l'interface. Aucun tirage.

Ce qu'il faudrait : l'accès aux tables de butin d'un niveau, qui n'existe pas dans
la couche pure (`crates/horizon-mod-vocab` n'expose pas de `LootParams`). À
raccorder dans `crate::inventory` ou `crate::colony_requests`, pas ici.

## 7. `IngredientStacks.merge` apparie par position ; ce port apparie par item

`GenericRecipe.compactInputs` regroupe les entrées qui ont le même **ensemble**
d'items (`:586-589`, `:596-604`) puis fusionne deux groupes en additionnant la
i-ème pile de l'un à la i-ème de l'autre (`:624-631`). L'appariement est
positionnel, donc il n'est correct que si les deux listes sont dans le même ordre
— ce que la clé (un `Set`) ne garantit pas : `[a, b]` et `[b, a]` ont le même
ensemble et des positions inversées.

Ce que j'ai fait : `GenericRecipe::compact` ajoute le compte à l'entrée qui nomme
le **même item** (`merge_into`), et n'ajoute que si l'item est absent. L'intention
est respectée ; le résultat diffère de Java uniquement sur des listes réordonnées,
et il n'y a alors pas de « bonne » réponse dans la source.

Ce qu'il faudrait pour être identique : rien de plus — sauf décider, en amont, que
l'ordre d'une liste d'alternatives est significatif. Ce n'est écrit nulle part.

## 8. Les fabriques de sérialisation ne sont pas portées

`IItemStorageFactory` (63), `IImmutableItemStorageFactory` (50),
`IRecipeStorageFactory` (21), `registry/RecipeTypeEntry` (85) et
`registry/ModRecipeSerializer` (17) sont du **transport** : elles prennent un
`IFactoryController` et des `Object...`, vérifient les types et délèguent
(`IItemStorageFactory.java:16-51`). `IRecipeStorageFactory` ne fait même que
lever `NotImplementedException` (« use `RecipeStorage.builder()` instead »,
`:16-19`).

Ce que j'ai fait : rien, volontairement. Le peu qui porte une règle est déjà
ailleurs — `RecipeTypeEntry` et les deux types d'affichage sont
`crate::crafting::StorageType` (`for_outputs`, `shows_secondary`, `source`, tous
cités sur `RecipeStorage.java:336-338`), et les constantes
`PARAMS_ITEMSTORAGE` sont des longueurs de tableau.

Ce qu'il faudrait : `crate::persistence` pour le `CompoundTag` et
`crate::network` pour la `FriendlyByteBuf` — deux dossiers qui ne sont pas les
miens. Le contrat à respecter est écrit dans `ItemStorageFactory.java:55-104` :
la pile dont le **compte est forcé à 1**, le montant dans `size`, les deux
drapeaux dans leurs clés.

## 9. `GenericRecipe.of(Recipe<?>)` demande un niveau

`GenericRecipe.of` (642 lignes, `:336-361`) part d'une recette **vanilla chargée**
et lui demandé son résultat (`recipe.getResultItem(world.registryAccess())`) et
ses dimensions (`canCraftInDimensions`). Les deux exigent le gestionnaire de
recettes et le niveau, que la couche pure n'a pas.

Ce que j'ai fait : `GenericRecipe::grid_size_for(fits_2x2, smelting)` est la seule
règle de cette méthode qui ne demande pas de monde (`:351-358`), donc l'appelant
qui a le niveau n'a pas à la re-dériver. `RecipeCraftingType.findRecipes`
(`:43-73`) n'est pas porté : c'est une boucle sur le `RecipeManager` avec un
filtre et deux refus (`isSpecial()`, résultat vide).

Ce qu'il faudrait : le hook de recettes chargées côté moteur. À ce moment-là, une
`GenericRecipe` se construit avec `grid_size_for` et `compact`, qui existent tous
les deux.

## 10. Le filtre de l'outil de construction est un nom, pas une référence

Java compare l'objet du registre (`==`, `RecipeStorage.java:358`, `:369`) ; ce port
compare le nom `structurize:sceptergold` (`BUILD_TOOL`, déjà nommé par
`src/generation/recipes.rs:168`). Un pack de données qui renommerait l'outil
passerait la comparaison ici et pas là-bas — c'est un cas qui n'existe pas dans ce
dépôt (Structurize n'est pas porté) et qui est écrit pour ne pas surprendre.

## 11. Ce qui a été lu mais ne demande rien

Deux points ont été vérifiés et **ne manquent pas** :

- `AbstractRecipeType.getOutputDisplayStacks` (`:41-44`) et ses deux overrides
  (`ClassicRecipe.java:29-41`, `MultiOutputRecipe.java:28-40`) sont déjà la règle
  `StorageType::shows_secondary` de `src/crafting/kinds.rs`, et l'ordre
  (« primaire puis secondaires », « primaire puis alternatifs ») se lit dans les
  deux listes que `RecipeStorage` garde. Rien à ajouter.
- `CountedIngredient.toJson` et son codec réseau (`:68-75`, `:112-126`) écrivent
  ce que le port ne fait pas : ce module **lit** les fichiers et rien d'autre.
  L'ordre du codec (le compte, puis l'enfant) est noté au cas où une écriture
  arriverait.

---

## Ce que je n'ai pas pu vérifier

**Aucune compilation n'a été lancée**, sur consigne de la mission (deux gels de
l'hôte par famine E/S, et le wrapper `port-check` sérialisé pour les autres
agents). Les fichiers ci-dessus n'ont donc été relus qu'à la main. Si le build
rougit, la cause est une erreur de ma part, pas un désaccord avec le Java : les
règles sont citées ligne par ligne, et un test qui échoue se tranche contre
`minecolonies-src/`, jamais en réécrivant le test.
