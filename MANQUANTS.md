# MANQUANTS — ce que les recettes réclament et que le port n'a pas encore

Écrit par `convertir_recettes.py`, qui relit les recettes portées. **Ne pas éditer à la
main** : relancer le script. Les recettes sont conservées telles quelles même quand un id
manque — Horizon ne refuse pas une recette pour un item qu'il ne connaît pas, il la garde
et elle ne produit rien de plaçable ; un **type** de recette inconnu, lui, est fatal, donc
les types maison ne sont pas dans `data/minecolonies/recipe/` (voir plus bas).

## Items `minecolonies:` cités par une recette et absents du port

0 items sur 145 cités.

Aucun.

## Tags absents du port

Un ingrédient `#tag` que rien ne définit ne résout aucun item : la recette ne se place pas.
Les tags `minecraft:` sont ceux de la vanille, Horizon les charge avec elle.

- `#forge:chests`
- `#forge:ingots/gold`

`forge:` est le namespace de tags de Forge ; Horizon 26.3 n'en définit aucun (ses
conventions sont en `c:`). Ces recettes demandent un tag `c:` équivalent, ou un tag
`forge:` fourni par une autre source — sinon elles restent impossibles à placer.

## Items d'un autre mod (hors périmètre du port)

Ces recettes nomment l'item d'un autre mod, en ingrédient ou en résultat : elles n'ont de
sens qu'avec lui installé.

- `structurize:sceptergold`
- `structurize:shapetool`

## Recettes mises de côté : type de recette non enregistré

`Recipes::from_resolved` (`crates/horizon-client/src/crafting.rs:1622-1632`) refuse **toute
la table de recettes** dès qu'un fichier nomme un serialiseur que personne n'a enregistré
(`crafting/mod_kinds.rs:24-43`) : un seul de ces fichiers ferait donc échouer le chargement
de l'ensemble.

Ils sont recopiés **intacts** dans `recettes-custom/`, hors du dossier que le moteur lit.
Les charger demande d'implémenter leur `CraftingRecipeHandler` en Rust, puis de les
déplacer dans `data/minecolonies/recipe/`.

- `compostables.json` — type `minecolonies:composting`
- `compostables_poor.json` — type `minecolonies:composting`
- `compostables_rich.json` — type `minecolonies:composting`
- `soy_milk.json` — type `minecolonies:zero_waste`

## Ce qui n'est pas dans cette tranche

- `data/minecolonies/crafterrecipes/` (source : 2 gabarits `recipe-template`, `lumberjack/`) :
  les recettes des **colons artisan**, un système propre à MineColonies, pas des recettes
  vanilla. Elles ne se chargent pas comme des recettes.

## Ce qui a été porté, par type

| type | recettes |
|---|---:|
| `minecraft:crafting_shaped` | 88 |
| `minecraft:crafting_shapeless` | 46 |
| `minecraft:smelting` | 7 |
| `minecraft:campfire_cooking` | 6 |
| `minecraft:smoking` | 6 |
| `minecraft:blasting` | 1 |
| **total** | **154** |
