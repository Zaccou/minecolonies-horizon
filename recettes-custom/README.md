# recettes-custom — les recettes de MineColonies que le moteur ne sait pas encore lire

Ces quatre fichiers sont **une copie intacte** des recettes de la source Java :

```
minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes/
```

Ils ne sont pas dans `data/minecolonies/recipe/` parce que leur `type` n'est pas un serialiseur
que le moteur enregistre :

| fichier | type |
|---|---|
| `compostables.json` | `minecolonies:composting` |
| `compostables_poor.json` | `minecolonies:composting` |
| `compostables_rich.json` | `minecolonies:composting` |
| `soy_milk.json` | `minecolonies:zero_waste` |

## Pourquoi ils sont dehors, et pas dedans « tels quels »

Un type inconnu n'est pas ignoré : il **fait échouer le chargement de toute la table de recettes**.

- `Recipes::from_resolved` (`crates/horizon-client/src/crafting.rs:1622-1632`) commence par
  `mod_kinds::recipe_type(&recipe.name, serializer)?` sur chaque fichier lu.
- `recipe_type` (`crates/horizon-client/src/crafting/mod_kinds.rs:24-43`) ne connaît que
  `VANILLA_RECIPE_SERIALIZERS` (22 entrées, `crafting.rs:1216-1239`) et les serialiseurs qu'un mod
  a enregistrés ; sinon il rend `Err("recipe …, unregistered recipe serializer …")`.
- Cet `Err` remonte : **aucune** recette n'est chargée, pas seulement la fautive. (Le « skip d'un
  seul fichier » ne vaut que pour une recette *mal formée* d'un type connu.)

Un seul de ces fichiers dans `recipe/` suffirait donc à rendre les 154 autres recettes
inutilisables.

## Ce qu'il faudrait pour les charger

1. Implémenter le type en Rust : enregistrer le serialiseur à l'installation du mod, avec un
   `CraftingRecipeHandler` qui sait décoder (et, pour `zero_waste`, façonner) son JSON
   (`mod_api::__private::parts_installation::recipe_serializer`). `composting` n'a même pas de
   `result` : c'est un barème de compostage, pas une recette de fabrication — il lui faut une
   station qui le lise.
2. Puis déplacer les fichiers dans `data/minecolonies/recipe/` sans changer un octet.

Tant que ce code n'existe pas, ces recettes sont des données mortes : elles restent ici pour que
rien ne soit perdu, et `MANQUANTS.md` les cite.
