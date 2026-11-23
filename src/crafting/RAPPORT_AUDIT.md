# Audit de fidélité — `src/crafting/` contre le Java de MineColonies

18/11/2026. Périmètre : les 8 fichiers de `src/crafting/` — 4 084 lignes de Rust
et 245 lignes de `MANQUANT.md` à l'ouverture. Java de référence :
`minecolonies-src/src/main/java/com/minecolonies/` — `api/crafting/`,
`api/crafting/registry/`, `apiimp/initializer/`, `core/colony/crafting/`,
`core/datalistener/`, `core/recipes/`, `core/tileentities/`,
`core/generation/`, `api/util/`, `api/tileentities/`.

Aucune ligne écrite hors de `src/crafting/`. Aucune compilation lancée (voir §7).

---

## 0. D'où vient la liste de travail

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`.** La liste vient donc, comme
le prévoit la méthode, de `MANQUANT.md` (8 sections) et des doc-comments des 8
fichiers.

`MANQUANT.md` s'est révélé fiable sur **toutes** ses affirmations vérifiables —
c'est assez rare pour être dit, et c'est aussi ce qui rend le §8 suspect : c'était
la seule affirmation fausse du lot, et c'était un argument de clôture (« le bug est
clos, la branche restante est laissée à l'appelant »).

| Affirmation de `MANQUANT.md` | Vérifiée contre | Résultat |
| --- | --- | --- |
| 161 fichiers `crafterrecipes/` en datagen + 2 à la main | `find` sur la source | exact (32/25/16/16/15/14/12/9/6/6/3/3/2/1/1 = 161) |
| 16 clés de crafter, et leurs comptes (19/6, 16, 15, 32, 14, 9, 3, 12, 6, 16, 6, 1, 3, 2, 1) | `grep '"crafter":'` | exact, 16 clés, somme 161 |
| 3 fichiers `composting`, 1 `zero_waste` | `recettes-custom/` | exact (4 fichiers + README) |
| 154 recettes dans la table du port, perdues par un seul fichier | `find data/minecolonies/recipe` | exact = 154 |
| `Raw::matches` rend `false`, `Raw::assemble` rend `None` | SDK `.horizon/sdk/api/crates/horizon-mod-vocab/src/parts/recipe_serializers.rs:36-52` | exact |
| `register_recipe_type` est une méthode de `RecipeSerializersRegistrar` | `parts/crafting_recipes.rs:181` | exact |
| `item_default_component` / `item_key` / `item_from_snbt` | `host/items.rs:30`, `:22`, `:64` | exact |
| `recipe-multi-in` déclaré, jamais traité, sans `default` | `CustomRecipe.java:62`, `CrafterRecipeListener.java:50-63` | exact |
| `not-research-id` est un ET, et ça ressemble à un bug | `CustomRecipe.java:725-732` | exact |
| §8 « `same_recipe` est clos, seule la branche `recipeSource` reste à l'appelant » | `CustomRecipe.java:782` | **faux** — voir §4 |

Deux compteurs du brief de mission étaient faux, et le dire fait partie du
livrable (§6).

---

## 1. Les quantités (`getCount`) — trois corrections

### 1.1 `Composting::strength` disait l'inverse de ce qu'il fait

**Le pire défaut du lot**, et c'est exactement la classe « une doc qui dit l'inverse
du champ qu'elle décrit ».

Ce que disait `compost.rs` (en-tête, `:11-12`) :

> « `strength` 8 means eight compost per barrel-load, 2 means two »

Citait `CompostRecipe.java:63-69`. Voilà ce que ces lignes disent vraiment :

```java
// CompostRecipe.java:63-69
 * Get the strength of this recipe.  A higher strength means fewer input items are required to craft the same
 * quantity of output compost/dirt.
```

Et le code, aux **deux** sites qui lisent ce nombre :

```java
// CompostRecipe.java:127-130 — le compte affiché par JEI
private int calculateIngredientCount() { return AbstractTileEntityBarrel.MAX_ITEMS / this.strength; }

// TileEntityBarrel.java:161-175 — le vrai remplissage du baril
final int factor = recipe.getStrength();
final int availableItems = itemStack.getCount() * factor;   // des POINTS, pas des items
final int neededItems = AbstractTileEntityBarrel.MAX_ITEMS - items;
int itemsToRemove = Math.min(neededItems, availableItems);
this.items += itemsToRemove;
itemsToRemove /= factor;                                    // ici seulement, des items
```

Donc : le baril dépense un budget de **64 points**
(`AbstractTileEntityBarrel.java:14`) et chaque item en paie `strength`. `strength`
8 remplit le baril avec **huit items** ; la sortie est de **six compost, toujours**
(`CompostRecipe.java:31`, `:44`). Écrit « huit compost par chargement », `strength`
dit le contraire de sa sémantique — et la ligne `:63-69` citée en preuve dit
elle-même l'inverse.

**Corrigé** : en-tête, doc du champ, doc de `BARREL_CAPACITY`, doc de `per_item`,
avec les deux divisions citées. Test ajouté
(`strength_spends_input_points_and_never_multiplies_the_compost`) qui verrouille
l'invariant `per_item() × strength == 64` **et** `output() == (compost, 6)`.

### 1.2 `per_item` : « 3 → 21, il reste trois items inutilisés » — le compte était faux

`strength` 3 : 21 items = 63 points. Le compte annoncé est bon, la conséquence ne
l'est pas. Le baril demande alors **1 point**, et pour l'item suivant
`itemsToRemove = min(1, 3) = 1` puis `itemsToRemove /= 3` → **0** : le 22ᵉ item est
gratuit (`TileEntityBarrel.java:168-175`). Rien n'est « laissé inutilisé » ; le
dernier item est sous-facturé. Doc corrigée, toujours dans `per_item`.

### 1.3 `count` lu alors que Java ne le lit pas

```java
// CustomRecipe.java:341-344
if (recipeJson.has(COUNT_PROP) && !ItemStackUtils.isEmpty(recipe.result))
{
    recipe.result.setCount(recipeJson.get(COUNT_PROP).getAsInt());
}
```

Le port lisait `count` **inconditionnellement**, avec la validation
`CountNotPositive`. Conséquence réelle : une recette **sans** `result` (une recette
à `loot-table`, forme parfaitement légale, `:278-285` pose une pile vide) avec
`"count": 0` était **refusée en entier** pour un champ que la source ne lit jamais.

**Corrigé** : `count` n'est lu que si `result` est présent, sinon 1. Test
`a_count_without_a_result_is_not_read_and_cannot_refuse_the_file`, qui vérifie
aussi que la validation reste active quand il y a un résultat (la divergence
délibérée documentée par `Refusal::CountNotPositive` n'est pas diluée).

---

## 2. Le refus qui ne citait qu'un de ses deux sites

Le brief vise cette classe en priorité. Elle était là, deux fois, dans le même
module.

### 2.1 `Refusal::StrengthNotPositive`

Doc d'origine : « Java does not refuse it — it **divides by it**
(`CompostRecipe.java:129`) ». Java divise par `strength` à **deux** endroits :
`CompostRecipe.java:129` (compte JEI) et `TileEntityBarrel.java:174` (remplissage
réel). Un seul était cité, et c'était le moins grave des deux : le premier se
déclenche quand un mod regarde les recettes, le second au premier clic droit d'un
joueur sur le baril. Corrigé, les deux cités.

### 2.2 `Input::parse` — l'air était un input

Doc d'origine : « An element **without** an `item` key becomes an empty storage in
Java (`ItemStorage.java:160-167`) and is then dropped by the caller
(`CustomRecipe.java:265-269`) ».

`isEmpty()` couvre **deux** formes, pas une :

```java
// CustomRecipe.java:265-273
ItemStorage parsed = new ItemStorage(ingredient);
if (!parsed.isEmpty()) { recipe.inputs.add(parsed); }

// ItemStorage.java:316-319
public boolean isEmpty() { return ItemStackUtils.isEmpty(stack) || amount <= 0; }
```

Un élément sans `item` donne une pile d'air (`ItemStorage.java:160-167`) ; un
élément dont l'id **est** `minecraft:air` donne aussi une pile vide
(`ItemStackUtils.java:824-827`). Le port ne jetait que le premier, donc
`inputs.len()` (et tout ce qui se dimensionne dessus : requêtes, demande
d'ingrédients) était faux dès qu'un pack écrivait `"item": "minecraft:air"`.

**Corrigé** : les deux formes sont jetées, les deux sites cités. Test
`an_input_that_is_air_is_dropped_like_an_input_with_no_item`.

---

## 3. Citations qui ne pointaient sur rien

Le brief demande de dire ce que la ligne citée dit vraiment. Quatre citations
étaient fausses au point de ne pas exister.

| Citation d'origine | Réalité | Corrigé en |
| --- | --- | --- |
| `MultiOutputRecipe.java:78-89` (`kinds.rs`, `StorageType::shows_secondary`) | le fichier fait **47 lignes** ; `getOutputDisplayStacks` est en `:28-40` | `MultiOutputRecipe.java:28-40` (+ `:11-47` pour `source()`) |
| `CustomRecipe.java:59-61` (`Field.source` de `recipe-id-to-remove`) | `:59-61` est le commentaire de `RECIPE_TYPE_RECIPE_MULT_IN` ; la clé est `RECIPE_ID_TO_REMOVE_PROP` en `:77`, lue en `CrafterRecipeListener.java:60` | `CrafterRecipeListener.java:60` |
| `ItemStackUtils.java:42` (le `getPath().replace(...)` de `parseIdTemplate`, test `a_replacement_whose_pattern_is_absent_leaves_the_path_alone`) | `:42` n'a rien à voir ; l'expression est en `:861` | `:861` |
| `FoodIngredient.java:42-43` (« le commentaire de classe dit `max` exclusif ») | `:42` est un exemple JSON (`"max-saturation": 1.0`) et `:43` une accolade ; la règle est écrite en `:39` et `:46` | `:39`, `:46`, plus `:118`/`:120` |
| `RecipeStorage.java:348-359` (`getCleanedInput`) | `:348-359` est le début de `processInputsAndTools` ; la boucle de fusion est `:365-412`, le getter `:423-426` | les trois |
| `Teaching::Smelting` → `"(:4-6)"` | ne nomme aucun fichier ; l'enregistrement est `ModCraftingTypesInitializer.java:32-33` | nommé |

Deux tests structurels empêchent le retour du style « `(:4-6)` » :
`every_field_of_every_kind_cites_a_java_file_and_a_line` et le contrôle ajouté à
`the_five_teaching_types_are_not_recipe_types_either`.

---

## 4. La règle à deux branches dont une seule était écrite

`isPrecursorRecipeMissing` (`CustomRecipe.java:771-796`) reconnaît une recette
précurseur sur **deux** branches :

```java
// CustomRecipe.java:782-786
if ((storage.getRecipeSource() != null && storage.getRecipeSource().equals(recipeSource)) || (
  ItemStackUtils.compareItemStacksIgnoreStackSize(storage.getPrimaryOutput(), compareStorage.getPrimaryOutput(), false, true) &&
    storage.getCleanedInput().containsAll(compareStorage.getCleanedInput())
    && compareStorage.getCleanedInput().containsAll(storage.getCleanedInput())))
```

`same_recipe` n'implémentait que la seconde, et `MANQUANT.md` §8 argumentait que
la première revenait à l'appelant. C'est faux : c'est un **OU** qui
court-circuite tout le reste, il compare une donnée que le type porte
(`CrafterRecipe::id`, posée par `with_id`), et sans lui un fichier de crafter
enseigné deux fois n'était pas reconnu comme le même s'il avait changé d'entrées.

Deuxième moitié du même défaut, plus discrète : `ItemStorage.equals` compare le NBT
seulement si **les deux** côtés le demandent —

```java
// ItemStorage.java:266
return ItemStackUtils.compareItemStacksIgnoreStackSize(that.getItemStack(), this.getItemStack(),
    !(this.shouldIgnoreDamageValue || that.shouldIgnoreDamageValue),
    !(this.shouldIgnoreNBTValue || that.shouldIgnoreNBTValue));

// ItemStorage.java:158-159 — matchType: "ignore" est ce drapeau
this.shouldIgnoreNBTValue = GsonHelper.getAsString(jObject, MATCHTYPE_PROP, "exact").equals(MATCH_NBTIGNORE);
```

Le port **parsait** `matchType` (`Input::ignore_nbt`) et ne s'en servait dans
aucune comparaison : `cleaned_items()` garde le suffixe NBT, donc deux entrées
`{matchType: ignore}` étaient « différentes » alors que Java les dit égales.

**Corrigé** : `same_recipe` teste d'abord l'id, puis compare les deux ensembles
d'entrées avec `ItemId::same_item(item, ignore_nbt_a || ignore_nbt_b)`. Deux tests :
`the_same_recipe_source_is_the_same_recipe_before_any_input_is_compared` et
`two_inputs_differing_only_in_nbt_are_the_same_when_either_says_ignore`. Le test
existant `the_same_recipe_ignores_counts_but_not_inputs` n'a pas été touché et
passe inchangé (vérifié à la main sur les trois cas qu'il pose).

---

## 5. `excluded_food` : la doc citait une clause que le code n'avait pas

`Food::is_standard` annonçait « nutrition above zero, saturation above zero, **and
not in the excluded-food tag** », en citant `ItemStackUtils.java:146-152`. La ligne
citée contient bien trois clauses de plus que deux :

```java
// ItemStackUtils.java:146-152
public static final Predicate<ItemStack> ISFOOD = stack -> {
    final FoodProperties foodProperties = stack.isEdible() ? stack.getFoodProperties(null) : null;
    return ItemStackUtils.isNotEmpty(stack) && foodProperties != null && foodProperties.getNutrition() > 0
        && foodProperties.getSaturationModifier() > 0 && !stack.is(ModTags.excludedFood);
};
```

Le tag est `minecolonies:excluded_food` (`TagConstants.java:30`), peuplé en
`DefaultItemTagsProvider.java:151-160` (pomme dorée enchantée, patate empoisonnée,
chair de zombie, œil d'araignée, poissons tropicaux, ragoût suspect…). Le code du
port ne testait que les deux nombres : la doc disait plus que le code.

**Corrigé** : `Ingredient::admits` (branche `Food`) demande
`!facts.in_tag(EXCLUDED_FOOD, item)` — la question existe déjà dans `Facts`
(`in_tag`), donc aucune API inventée, et `NoFacts` répond `false`, ce qui laisse le
comportement antérieur intact pour un appelant sans monde. `Question` mise à jour
(`Food` pose maintenant deux questions). Test
`a_food_in_the_excluded_food_tag_is_not_a_food_ingredient_even_with_good_numbers`.

---

## 6. Un placeholder accepté que le Java refuse

`substitute` documentait « trois placeholders, et trois seulement », et son test
`an_unclosed_placeholder_is_copied_through_rather_than_guessed` affirmait que ce que
la regex de Java ne reconnaît pas « survit tel quel ». Le code faisait autre chose :

```rust
let Some(rest) = inner.strip_prefix("PATH") else { ... };   // accepte [PATHX]
let Some(pair) = rest.strip_prefix(':') else { return base.path().to_owned(); };
```

`[PATHX]` était donc remplacé par le chemin de l'item de base — un item que la
source ne nomme jamais — alors que le motif de Java (`ItemStackUtils.java:68`,
`\[PATH(?::([^=]*)=([^]]*))?]`) exige `PATH` suivi de `]` ou de `:` et laisse
`[PATHX]` intact, ce qui fait ensuite échouer `ForgeRegistries.ITEMS.containsKey`
(`:866`) et rejette le membre.

**Corrigé** : `resolve` copie tel quel tout `[...]` qui commence par `PATH` sans
être `PATH` ou `PATH:…`. Test
`a_bracket_that_only_starts_like_a_placeholder_is_copied_through`
(`[PATHX]`, `[NSX]`, `[FOO]`).

---

## 7. Deux mesures qui étaient justes, et que je n'ai pas touchées

Contrôlées parce que le brief vise les compteurs faux en premier ; elles sont
exactes, donc rien à corriger :

- les **16 clés de crafter** et leurs nombres (`crafter.rs:32-41`) : recomptés un
  par un sur les 161 fichiers, somme 161 ;
- les **154 recettes** perdues par un seul fichier `type` inconnu (`mod.rs:36`,
  `register.rs:10`) : `data/minecolonies/recipe/` contient exactement 154 fichiers.

---

## 8. Compilation

**Aucune compilation lancée**, conformément à la consigne : un build lancé par moi
mettrait l'hôte en famine E/S (deux gels au compteur). L'orchestrateur compile.

La commande que j'aurais lancée :

```sh
ssh deb '/home/zaccou/bin/port-check crafting'
```

et, pour le seul module, sans le verrou du wrapper :

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 crafting::'
```

Contrôles faits à la place, dans le conteneur : équilibre accolades/parenthèses/
crochets des 8 fichiers après retrait des commentaires et littéraux (outil ad hoc,
0 écart sur les 8, identique à `HEAD` avant modification) ; relecture du diff
complet ; vérification que `Identifier` dérive `PartialEq` (nécessaire au nouveau
test d'id) dans `.horizon/sdk/api/crates/horizon-core/src/identifier.rs:10`.

Risque résiduel assumé : je n'ai pas de `rustc`, donc une erreur de type reste
possible. Les points que je surveillerais en premier : la projection
`compared_inputs() -> Vec<&Input>` et son usage dans `cleaned_items`
(l'emprunt d'un temporaire dans une même expression), et `items` dans le test de
`compost.rs` (typage `u32` explicite sur le premier élément du tableau seulement).

---

## 9. Récapitulatif

| # | Fichier | Défaut | Classe | Test |
| --- | --- | --- | --- | --- |
| 1 | `compost.rs` | `strength` décrit comme un nombre de compost, il compte des items | doc inverse du champ | `strength_spends_input_points_and_never_multiplies_the_compost` |
| 2 | `compost.rs` | « 3 → 21, trois items inutilisés » | compteur faux | idem |
| 3 | `crafter.rs` | `count` lu sans `result`, refuse une recette `loot-table` valide | quantité | `a_count_without_a_result_is_not_read_and_cannot_refuse_the_file` |
| 4 | `mod.rs` | `StrengthNotPositive` ne citait qu'une des deux divisions | refus à deux sites | — (doc) |
| 5 | `crafter.rs` | input `minecraft:air` gardé alors que Java le jette | refus à deux sites | `an_input_that_is_air_is_dropped_like_an_input_with_no_item` |
| 6 | `kinds.rs` | `MultiOutputRecipe.java:78-89` n'existe pas (fichier de 47 lignes) | citation fausse | `every_field_…cites_a_java_file_and_a_line` |
| 7 | `kinds.rs` | `recipe-id-to-remove` citait `CustomRecipe.java:59-61` | citation fausse | idem |
| 8 | `crafter.rs` | `ItemStackUtils.java:42` au lieu de `:861` | citation fausse | — (commentaire) |
| 9 | `ingredient.rs` | bornes exclusives citées `:42-43` | citation fausse | — (doc) |
| 10 | `crafter.rs` | `getCleanedInput` cité `:348-359` | citation fausse | — (doc) |
| 11 | `kinds.rs` | `Teaching` : « grid 3 » sans « et pas 2×2 » | règle à deux moitiés | `the_five_teaching_types_…` |
| 12 | `crafter.rs` | `same_recipe` sans la branche `recipeSource` (`:782`) | règle à deux branches | `the_same_recipe_source_…` |
| 13 | `crafter.rs` | `matchType: ignore` parsé, jamais appliqué | argument qui masque la sémantique | `two_inputs_differing_only_in_nbt_…` |
| 14 | `ingredient.rs` | `excluded_food` annoncé, absent du code | doc dit plus que le code | `a_food_in_the_excluded_food_tag_…` |
| 15 | `crafter.rs` | `[PATHX]` substitué, Java le laisse | doc contre code | `a_bracket_that_only_starts_like_a_placeholder_…` |
| 16 | `mod.rs` | `NotAnObject` : « le listener saute ce fichier » | doc inverse du code | — (doc) |
| 17 | `zero_waste.rs` | `strict = false` lu comme « tolérant » | argument inversé | `an_ingredient_element_that_is_not_an_ingredient_…` |

**95 tests avant, 104 après** (9 ajoutés, aucun supprimé, aucun désactivé, aucune
attente réécrite). Fichiers touchés : `compost.rs`, `crafter.rs`, `ingredient.rs`,
`kinds.rs`, `mod.rs`, `zero_waste.rs`, `MANQUANT.md` (+ `RAPPORT_AUDIT.md`).
`register.rs` et `resolve.rs` : **aucune correction** — leurs citations ont été
vérifiées une par une et sont exactes (`ModRecipeSerializerInitializer.java:19-25`,
`:21`, `:22`, `:24`, `CrafterRecipeListener.java:31`, `:48`, `:50`, `:65-68`,
`parts/recipe_serializers.rs:36-52` et `:65-69`).

---

## 10. Ce que je n'ai pas pu vérifier

Trois prémisses du brief sont fausses pour cette base de code, et un point dépend
de sources absentes du workspace. Je le dis plutôt que de le contourner.

### 10.1 « les multiplicateurs de four (`SMELTING` vs `BLASTING`, le x2) »

**Il n'y a aucun `BLASTING` dans le code de recettes de ce dépôt.** Recherche
exhaustive : `grep -rn "BlastingRecipe\|RecipeType.BLASTING"` sur tout
`src/main/java` → **zéro** résultat. Les seules mentions de « blasting » sont deux
recettes de datagen (`DefaultRecipeProvider.java:695-697`, épée → pépite de fer) et
les enchantements « Blast Protection » des livres de l'enchanteresse.

Le seul multiplicateur x2 du chemin four est un **rythme d'accélération**, pas une
quantité :

```java
// AbstractEntityAIRequestSmelter.java:122
final int accelerationTicks = (worker.getCitizenData().getCitizenSkillHandler().getLevel(getModuleForSecondarySkill()) / 10) * 2;
// :131-137 puis FurnaceBlockEntity.serverTick(...) accelerationTicks fois
```

Un fournisseur de recettes ne lit que `RecipeType.SMELTING`
(`core/util/FurnaceRecipes.java:41`) et construit `RecipeStorage ±four`
intermédiaire (`:49-55`). Rien de tout ça n'est dans `src/crafting/`, et rien de
tout ça n'est un ×2 de sortie. Si la règle « ×2 » existe, elle vient d'un autre
mod ou d'une autre version de MineColonies que celle de ce dépôt — je ne peux pas
la corriger sans la voir.

### 10.2 « les délais (`getRequiredProgress`) »

**Aucune méthode de ce nom dans l'arbre.** La seule qui s'en approche est
`getRequiredProgressForMakingRawMaterial` :

```java
// AbstractEntityAICrafting.java:734-738
private int getRequiredProgressForMakingRawMaterial() {
    final int jobModifier = worker.getCitizenData().getCitizenSkillHandler().getLevel(
        ((CraftingWorkerBuildingModule) getModuleForJob()).getCraftSpeedSkill()) / 2;
    return PROGRESS_MULTIPLIER / Math.min(jobModifier + 1, MAX_LEVEL) * HITTING_TIME;  // 10 / min(x+1, MAX) * 3
}
```

appelée en `:561`. C'est de l'IA d'ouvrier (`src/ai_work_*`, `src/jobs/`), pas du
module de recettes : `src/crafting/` n'a aucune notion de durée et n'en revendique
aucune. Non audité ici, par périmètre.

### 10.3 « l'ordre de préférence des ateliers »

**Il n'existe pas dans cette couche.** Ce qui en tient lieu :

- une recette nomme **un** crafter, `<hut>_<module>`, et c'est une égalité de clé,
  pas un ordre (`CustomRecipeProvider.java:80`, `CustomRecipeManager.java:87-94`) ;
- `CustomRecipeManager.getRecipes(String crafter)` rend un `Set<CustomRecipe>`
  (`:152`) — donc **sans ordre** ;
- les seuls tris du dossier `core/colony/crafting/` sont les probabilités de butin
  (`LootTableAnalyzer.java:133`, `:294`) et l'ordre des outils
  (`ToolsAnalyzer.java:49`).

Si « l'ordre de préférence des ateliers » désigne une règle d'affectation de
requête (quel bâtiment répond à une demande), elle est dans
`core/colony/requestsystem/`, hors de ce module et hors de ma zone d'écriture.

### 10.4 `Ingredient.fromJson(element, false)` — sources de vanilla absentes

`ZeroWasteRecipe.java:75` passe `false` en second argument. L'ancienne doc de
`zero_waste.rs` en tirait « strict = false, donc un élément illisible devient un
ingrédient vide ». Les sources de Minecraft ne sont pas dans ce workspace : je ne
peux pas nommer ce paramètre. La doc ne prétend donc plus rien sur lui et dit ce que
le port fait (refuser l'élément en le nommant, ce qui n'est jamais plus permissif).
Détail et conséquences : `MANQUANT.md` §9.

### 10.5 Deux détails de Java que je n'ai pas modélisés

- `RecipeStorage` accepte un `builder.recipeType` explicite qui **prime** sur les
  sorties (`:336-337`) ; `StorageType::for_outputs` ne connaît que les sorties. Cet
  override n'est posé nulle part dans `CustomRecipe.getRecipeStorage`
  (`:806-815`), donc aucun fichier ne peut l'atteindre aujourd'hui — mais le type
  du port ne peut pas le représenter.
- `Refusal::UnparsableItem` refuse un id à trois segments (`a:b:c`), là où Java
  journalise une erreur et **garde `a:b`** (`ItemStackUtils.java:797-808`). C'est
  déjà écrit dans `MANQUANT.md` §7 ; je le répète ici parce que la conséquence est
  une recette refusée là où Java en charge une bancale.

### 10.6 Ce que je n'ai pas exécuté

Tout ce registre de `data/minecolonies/` (154 recettes + 163 `crafterrecipes/` non
portés) n'a **pas** été passé dans `resolve` : sans `cargo`, c'est un script Python
qui aurait dû réimplémenter les règles, donc une seconde implémentation à maintenir
— exactement ce que ce module existe pour éviter. La couverture repose sur les
fichiers verbatim des tests (`BREAD`, `CAKE`, `PADDING`, `STRIP_LOGS`,
`COMPOSTABLES`, `POOR`, `RICH`, `SOY_MILK`) et sur les comptages du §0.
