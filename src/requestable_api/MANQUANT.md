# Ce qui manque pour finir les demandables

Chaque entrée : ce que je voulais faire, ce qui n'existe pas, et le repli tenu
dans le code. Rien de fictif n'a été écrit à la place.

## M-1 — Le compound d'un demandable n'est écrit nulle part

Les sept classes Java portent chacune deux codecs : NBT (`Stack.java:188-236`,
`StackList.java:191-250`, `RequestTag.java:206-262`, `Tool.java:70-133`,
`Food.java:80-127`, `Burnable.java:52-78`) et réseau (`FriendlyByteBuf`). Aucun des
deux n'est porté ici.

- **NBT** : faisable techniquement — `mod_api::Compound` et `Tag` existent, et
  `crate::requests::nbt` écrit déjà le compound d'une *requête*. Mais ce compound
  est celui du **demandable**, il voyage dans la clé `request` de la requête, et
  l'endroit qui l'écrit appartiendra à `requests::nbt` ou au gestionnaire. Écrire un
  second écrivain ici aurait fait deux propriétaires pour la même clé.
- **Réseau** : pas de pendant. `mod_api` n'a pas de `FriendlyByteBuf` ni de curseur
  d'octets ; c'est le même constat que `rs_factory/MANQUANT.md` §1.

Repli : rien n'est sauvegardé. Ce que ça coûte : une colonie rechargée perd ses
demandes, comme le note déjà `RAPPORT_PORT_REQUESTS.md` (à la racine de `workspace/`,
pas dans ce dépôt de port).

## M-2 — Aucune table de taille de pile maximale

`Stack.java:90` et `StackList.java:170` bornent le compte à
`stack.getMaxStackSize()`. `inventory::ItemLimits` est une table **par conteneur**,
fournie par l'appelant ; il n'y a pas de registre global `max_stack_size(item)`.

Repli : le compte vient de l'appelant, qui a lu la pile. C'est le même trou que
`requests_factory/MANQUANT.md` §M-5.

## M-3 — Les cinq questions d'hôte n'ont pas d'implémentation

`super::Facts` est un trait, et le seul implémenteur livré est `NoFacts` (tout
faux). Les cinq réponses viennent du monde :

| Question | Ce qu'il faudrait |
| --- | --- |
| `in_tag` | le registre de tags d'objets |
| `food` | déjà décrit par `crafting::Facts` (composant `minecraft:food`) |
| `equipment_level` | `checkIsEquipment` + `getMiningLevel` : actions d'outil, classe d'arme, durabilité |
| `max_enchantment_level` | le composant `minecraft:enchantments` de la pile |
| `is_fuel`, `smelting_result` | la recette `minecraft:fuel` et la table de cuisson |

`crate::crafting::Facts` documente déjà la route par composant pour l'aliment. Les
quatre autres n'ont **aucun** appel d'hôte dans ce port, et je ne l'ai pas inventé :
un appelant réel les remplit depuis `mod_api`. Rien ici ne dépend du wasm.

## M-4 — Les clés `lang` ne sont pas résolues

`display::Short::text()` rend `com.minecolonies.coremod.request.food`, pas « Menu ».
Les traductions vivent dans `assets/minecolonies/lang/`, que ce module ne possède
pas (règle du dépôt : `assets/` n'est pas à moi).

Repli : les clés et leur composition (le nombre, le nom d'objet, les préfixes, le
« and », les grades). Un appelant avec un traducteur remplace chaque
`display::Key` par sa phrase ; **la composition est déjà juste**, c'est la partie
qui se trompe quand on la refait à la main.

## M-5 — `EXCLUDED_FOOD` n'est pas ré-exporté par `crafting`

`crate::crafting::ingredient` est public et sa constante aussi
(`ingredient.rs:42`), mais le `pub use` de `crafting/mod.rs:55` ne la reprend pas :
`crate::crafting::EXCLUDED_FOOD` n'existe pas.

Repli : je l'écris par son chemin complet, `crate::crafting::ingredient::EXCLUDED_FOOD`.
Ce qu'il faudrait : un mot de plus dans cette ligne de `pub use` — un fichier qui
n'est pas à moi.

## M-6 — `requests::Request` ne porte pas le demandable

Ce module fournit `Deliverable`, mais `requests::Request` (`request.rs:130-140`) ne
garde qu'un `ItemName` et deux comptes : une requête ne sait pas encore *laquelle*
des sept formes elle a. C'est la même chose que `requests_factory/MANQUANT.md` §M-1,
vu de l'autre côté.

Repli : aucun dans ce module — il ne touche pas à `Request`. Ce qu'il faudrait :
un champ `kind: Kind` (ou `Deliverable`) sur `Request`, sérialisé avec elle. Une
fois ce champ là, `Deliverable::matches` est la fonction que les resolveurs
appellent au lieu du `Site::is_food()` d'`attempt.rs:391-400`.
