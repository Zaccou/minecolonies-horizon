# MANQUANT — ce que `src/recipes_custom/` demande et que le SDK ne donne pas

Écrit par l'agent qui a enregistré les deux types de recette de MineColonies. Tout ce qui suit est
vérifié dans `.horizon/sdk/api/crates/` (le SDK installé fait foi), dans
`/workspace/horizon/crates/horizon-client/src/` (l'arbre du jeu présent sur cette machine) et dans
`minecolonies-src/`. Rien n'est supposé, et aucun fichier hors de ce dossier n'est modifié ici.

---

## 1. Un type de recette **fabriqué** ne peut pas nommer d'items

C'est la seule surface qui manque vraiment, et elle tient `zero_waste` hors de l'établi.

**Les trois lignes qui la ferment.**

| Fait | `fichier:ligne` |
| --- | --- |
| `decode` ne reçoit que le JSON | `parts/crafting_recipes.rs:87` |
| `matches` ne reçoit qu'une valeur et une grille — **aucun `Host`** | `parts/crafting_recipes.rs:91` |
| `assemble` non plus | `parts/crafting_recipes.rs:94` |
| `ItemKey` est opaque : aucun nom en sort | `src/item/types.rs:35` (`pub struct ItemKey(pub(crate) u32)`) |
| la seule résolution d'id pour un mod est au démarrage | `horizon-mod-api/src/parts/items.rs:1891-1904` (`Registrar::item_key`) |

Conséquence mesurable : un `CraftingRecipeKind` sait comparer des **formes** (le test du SDK le fait :
`.horizon/sdk/api/crates/horizon-mod-api/src/parts/crafting_recipes.rs:75-96`, des positions dans la
grille), pas des **items**. Or `zero_waste` est une recette sans forme : sa règle est « la grille
contient exactement ces deux items, et rend zéro item » (`ZeroWasteRecipe.java:38`, `:47-54`).

Deux contournements ont été écartés, pas ignorés :

- **graver les trois ids dans le code** (`large_water_bottle`, `soybean`,
  `large_soy_milk_bottle`) via `Registrar::item_key` : ça met du contenu dans du code, alors que le
  contenu se copie verbatim depuis `data/` ;
- **passer par `register_raw_recipe_serializer`** : `Raw::matches` rend toujours `false`
  (`parts/recipe_serializers.rs:29-31`) — c'est ce que fait déjà `src/crafting/register.rs:60-61`, et
  ça ne fabrique rien.

**La surface à ajouter, avec sa signature.** Un seul paramètre, pas une nouvelle méthode d'hôte —
`Host::item_key` existe déjà (`src/host/items.rs:22`) :

```rust
// parts/crafting_recipes.rs, trait CraftingRecipeKind
fn decode(&self, json: &str, host: &dyn Host) -> Result<Self::Value, String>;
fn matches(&self, value: &Self::Value, grid: CraftingGrid, host: &dyn Host) -> bool;
fn assemble(&self, value: &Self::Value, grid: CraftingGrid, host: &dyn Host) -> Option<ItemStack>;
fn remaining_items(
    &self,
    value: &Self::Value,
    grid: CraftingGrid,
    host: &dyn Host,
) -> Option<Vec<Option<ItemStack>>> { None }
```

**Pourquoi `Host` et pas un `ItemKey` dans la valeur.** `Value` doit traverser le Wire
(`parts/crafting_recipes.rs:81-85`), donc ses clés sont résolues une fois au chargement et vivent
dans la valeur — mais `decode` est le seul endroit où elles peuvent être résolues, et c'est
précisément là que le `Host` manque. Le `Host` dans `matches` sert aux tags (`#minecolonies:…`) et
aux prédicats de composants, qu'aucune table de clés ne peut remplacer (`RecipePropertyAddition`
n'existe que pour les *sets* de propriétés, pas pour les tags d'ingrédient).

**Et côté moteur, une seconde question.** `Recipes::from_resolved` range tout `type` hors
`minecraft:` dans `by_type` **avant** de lire la recette
(`crates/horizon-client/src/crafting.rs:1637-1642`) : un sérialiseur déclaré sous
`register_crafting_recipe_serializer` (`parts/crafting_recipes.rs:159-170`, qui l'attache à
`minecraft:crafting`) ne serait donc jamais atteint par un fichier dont le `type` est
`minecolonies:zero_waste`. Il faut que le moteur demande l'avis de l'API de mods avant ce
`continue`, ou que le mod fasse le matching en mémoire — ce que la doc de l'hôte prescrit déjà pour
les types de mod (`src/hooks/notes.rs:2209` : « Mod-owned types return
`RecipeLookupError::NotMatchable`: cache `recipes_of_type` once per load/reload and match in mod
memory »).

⚠️ **À vérifier contre l'arbre épinglé `db7638b30c`** : l'arbre présent sur cette machine
(`/workspace/horizon`, commit `3540b64b6e`) **n'a pas** le module `recipe_serializers` du SDK — il
est antérieur. La répartition (« le sérialiseur est-il consulté par `recipe_for` ? ») ne peut donc
pas être citée en `fichier:ligne` depuis lui ; seule la doc du SDK (ci-dessus) la décrit. C'est un
point à trancher sur l'arbre du jeu, pas ici.

---

## 2. Les quatre fichiers restent dans `recettes-custom/` — deux blocages, aucun choix

Le brief demande de les déplacer dans `data/minecolonies/horizon/recipe/`. Ce chemin est **refusé par
la clôture de contenu** du paquet :

- `crates/horizon-mod-package/src/content.rs:1148-1166` : sous `data/<ns>/horizon/`, seuls
  `block/`, `item/`, `mob_effect/`, `creative_tab/`, `fluid/`, `entity_type/` et `menu/` sont
  acceptés, et toute autre chose est refusée par une erreur nommée
  (`content.rs:1163-1165` : `data/<mod>/horizon/ holds block/, item/, mob_effect/, creative_tab/,
  fluid/, entity_type/ and menu/*.json only`). Un `recipe/` là-dedans empêche le paquet de se
  charger — c'est pire que le statu quo.

Le dossier que le moteur lit vraiment est `data/<namespace>/recipe/`
(`src/host/recipes.rs:10-11`, `src/hooks/notes.rs:3025`). Y déplacer les quatre fichiers est
**inoffensif pour la table** — un `type` hors `minecraft:` devient un instantané et ne coûte rien aux
154 autres (`crates/horizon-client/src/crafting.rs:1626-1642`) — mais un autre module du port
l'interdit par test :

- `src/recipes_content/mod.rs:116-159` : `MEASURED_RECIPES.files` vaut 154 et le test refuse que
  `minecolonies:composting` / `minecolonies:zero_waste` apparaissent dans `data/minecolonies/recipe/`.

**Ce que l'orchestration doit faire pour déplacer** (hors du périmètre de ce dossier) :

1. `git mv recettes-custom/*.json data/minecolonies/recipe/` ;
2. `src/recipes_content/mod.rs:127-132` : `MEASURED_RECIPES.files` → `158` (ou la constante
   `MEASURED_RECIPES.files` de `src/recipes_content/renames.rs:251-260`, à passer à 158) ;
3. retirer l'assertion d'absence (`src/recipes_content/mod.rs:133-144`) ;
4. régénérer `MANQUANTS.md` (`python3 convertir_recettes.py`), dont la section « recettes mises de
   côté » devient vide et dont le tableau des types gagne `minecolonies:composting` (3) et
   `minecolonies:zero_waste` (1) ;
5. vérifier que `Host::recipes_of_type("minecolonies:composting")` rend bien trois recettes : c'est
   le seul point que ces tests ne couvrent pas.

Les tests de ce dossier survivent au déplacement : ils cherchent les quatre fichiers dans **les deux**
dossiers (`src/recipes_custom/mod.rs`, `custom_files`) et comptent la table comme
`154 + (fichiers maison déjà déplacés)`.

---

## 3. Un seul des deux enregistrements doit être branché, sinon le démarrage est refusé

`src/crafting/register.rs:56-62` déclare déjà les deux mêmes noms, en brut :

```rust
registrar.register_recipe_type(COMPOSTING);
registrar.register_raw_recipe_serializer(COMPOSTING, COMPOSTING);
registrar.register_raw_recipe_serializer(ZERO_WASTE, CRAFTING);
```

`super::register` (ce dossier) déclare les mêmes noms en **lu seulement validé**. Les deux branchés
ensemble dans `Hooks::register` font refuser le démarrage, par nom :
`horizon-mod-api/src/parts/crafting_recipes.rs:12-17` (« registered recipe type … twice ») et `:40-46`
(« registered recipe serializer … twice »).

**Recommandation** : brancher `recipes_custom::register(registrar)` et supprimer
`src/crafting/register.rs` (son test `the_two_names_belong_to_the_namespace_the_package_declares`
garde sa valeur et peut être déplacé ici). Tant que ce n'est pas fait, `recipes_custom::register`
n'est appelé par personne : le module compile, ses tests tournent, mais aucun type n'est déclaré en
jeu.
