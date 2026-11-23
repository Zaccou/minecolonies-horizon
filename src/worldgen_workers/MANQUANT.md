# MANQUANT — `src/worldgen_workers` : ce que la mission annonçait, et ce qui manque

Écrit pendant le port des 21 fichiers de
`core/generation/defaults/workers/` (2 601 lignes). Chaque point ci-dessous est un
manque **mesuré**, pas une difficulté evoquée : ce qui n'a pas pu être fait dit
pourquoi, et le code qui le contourne est nommé.

---

## 0. La prémisse de la mission est fausse, et voilà la mesure

**Ce qui était annoncé** : « quand une colonie de départ est générée, chaque métier a
un ouvrier par défaut : son nom, son niveau, son équipement, son bâtiment. Porte la
table exacte par métier. »

**Ce que le dossier contient réellement** : les 21 fichiers sont des
`net.minecraft.data.DataProvider` — de la datagen. Ils n'écrivent que du JSON sous
`data/minecolonies/crafterrecipes/` et `data/minecolonies/loot_table/`. Mesuré :

| Vérification | Résultat |
| --- | --- |
| `grep -rn "getName()"` dans le dossier | les 21 occurrences sont la méthode `DataProvider.getName()` (le nom du *provider*) |
| fichiers nommant un colon, un prénom, une compétence | **0** |
| fichiers nommant un équipement | **0** — le seul outil cité est `requiredTool(...)`, sous forme d'identifiant d'outil dans une recette |
| seuls entiers de niveau écrits | `min-building-level` / `max-building-level` — des niveaux **de bâtiment**, pas d'ouvrier |
| `grep "getDefaultWorker\|CITIZEN_COUNT\|initialCitizens"` sur tout le Java | **aucun résultat** |

**Ce que j'ai fait** : j'ai porté ce que le dossier contient vraiment pour chaque
métier — **la table des recettes de son atelier** — et pas une table inventée
d'ouvriers nommés. Les faits « par métier » qui existent RÉELLEMENT pour un colon
sont déjà portés ailleurs et ne sont pas dupliqués ici :

- l'outil que le métier déclare : `crate::jobs::Job::tools` (`jobs/tool.rs`) ;
- les deux compétences que sa hutte embauche et le nombre de têtes : `crate::jobs`
  (`employment.rs`) ;
- les objets qu'un visiteur demande pour se faire embaucher :
  `DefaultRecruitmentItemsProvider.java` — **pas** porté, et ce n'est pas mon
  dossier (voir §5).

La table par métier, dans ce dossier, c'est **ce que chaque atelier sait
fabriquer** : 161 recettes au total, dont 135 ici et 26 déjà dans
`crate::generation::workers`.

---

## 1. Deux constructeurs de recette, et le `matchType` du voisin

**Ce que je voulais faire** : réutiliser `generation::workers::CrafterRecipe` pour
les 135 recettes, comme la règle « ne duplique pas ce qui existe » le demande.

**Ce qui manque chez lui**, mesuré :

1. `tool` (`CustomRecipeProvider.java:108-116`, propriété `CustomRecipe.java:112`)
   n'a pas de setter — **8 des 135** recettes l'utilisent (6 de mécanisation + le
   fermier + le bûcheron) ;
2. `not-research-id` (`:127`, posé par `maxResearchId`,
   `CustomRecipeProvider.java:166-189`) n'a pas de setter non plus — **6 des 135**
   l'utilisent (le concasseur) ;
3. il écrit la clé **`matchtype`** (`src/generation/workers.rs:113`, et sa doc
   `:46`/`:105`), alors que la constante Java est `"matchType"`
   (`NbtTagConstants.java:727`) et que le lecteur du port — sur l'autre bord du
   même dossier — cherche `matchType` (`src/crafting/crafter.rs:106`). C'est un
   **bug latent** : aucun tamis ne demande `ignore_nbt`, donc aucun des 26 fichiers
   déjà générés ne porte la clé, donc aucun test ne pouvait le voir. Les cinq tomes
   de l'enchanteur en ont besoin.

**Ce que j'ai fait** : un constructeur dans `src/worldgen_workers/recipe.rs`, avec la
bonne clé, et **les deux ensembles de fichiers restent disjoints** — 26 + 135 = 161,
prouvé par `every_file_this_module_writes_is_new`. Je n'ai **pas** touché
`generation/workers.rs` : ce n'est pas mon dossier.

**Ce qu'il faudrait, et qui n'est pas à moi** : fusionner les deux constructeurs dans
`generation/workers.rs` (ajouter `tool` et `excluded_research`, corriger la clé en
`matchType`) puis supprimer `recipe.rs`. C'est un changement d'un fichier qui
appartient à l'orchestrateur ; la liste des champs à ajouter est le tableau en tête
de `recipe.rs`.

---

## 2. Cinq tables de butin citées et non générées

**Ce que je voulais faire** : que `every_loot_table_named_here_is_shipped` prouve
qu'une recette pointe vers une table que le pack écrit.

**Ce qui existe** : **16 recettes** nomment une table, sur **8 tables distinctes**.
Trois sont générées par `generation::loot::recipe_loot_tables()` —
`recipes/large_bottle` (6 boulanger + 1 fermier), `recipes/glass_bottle` (2
boulanger), `recipes/gravel` (2 concasseur). Les **cinq** de l'enchanteur
(`recipes/enchanter{1..5}`) sont un **refus nommé** du port :

```rust
// src/generation/loot.rs:1146-1152
pub fn enchanter_refusal() -> Refusal { Refusal::HandWritten { family: "enchanter loot", files: 5, … } }
```

**Ce que j'ai fait** : le test vérifie que la table existe **dans `data/`** (les 16 y
sont, ce sont des fichiers livrés) et `MANQUANT` §2 dit que 5 d'entre elles ne sont
pas *régénérées*. Générer une table de butin d'enchanteur demande de résoudre 32
enchantements vanilla en objets — c'est le dossier de `loot.rs`, pas le mien.

---

## 3. Le raccordement à `Pack::build` — une ligne, et un test qui casse

**Ce que je voulais faire** : que `generation::Pack::build()` inclue les 135
fichiers.

**Ce qui manque** : `worldgen_workers` est déclaré dans `lib.rs` mais
`generation/mod.rs` ne l'appelle pas — et je n'écris pas dans `generation/mod.rs`.

**La ligne exacte à ajouter** (`src/generation/mod.rs`, à côté de `:160-162`) :

```rust
pack.files.extend(crate::worldgen_workers::files());
```

**Et le test qui casse à ce moment-là**, pour que personne ne le découvre en rouge :
`src/generation/workers.rs:352-367`, `the_intermediate_is_written_even_when_it_is_air`,
assertion `air == 26` et `furnace == 0` sur **tout** le préfixe
`minecolonies/crafterrecipes/`. Il devient `air == 155`, `furnace == 6` : 155 + 6 =
161, ce que la datagen livrée confirme (« 155 of them `minecraft:air` », déjà écrit
dans le commentaire du test lui-même). Les 6 fourneaux sont les six recettes de
cuisson du boulanger.

---

## 4. Quatre métiers n'ont aucune recette à porter

**Ce que je voulais faire** : une table pour le charpentier, le planteur, le
souffleur de verre et le briquetier.

**Ce qui existe** : leurs quatre providers sont **vides** —
`registerRecipes(...) { }` (`:31-33` dans les quatre fichiers, 34 lignes chacun). Le
dossier `data/minecolonies/crafterrecipes/` n'a d'ailleurs **ni** `sawmill/`, **ni**
`planter/`, **ni** `glassblower/`, **ni** `stonesmeltery/` : mesuré, 15 dossiers pour
13 tables + `sifter` + `netherworker`.

**Ce que j'ai fait** : rien, et un test le dit
(`the_four_empty_providers_have_no_table`). Ces quatre ateliers n'ont **aucune
recette par défaut** dans le pack — ni générée, ni écrite à la main : mesuré,
aucun fichier de `data/minecolonies/crafterrecipes/` ne nomme `sawmill_crafting`,
`planter_crafting`, `glassblower_crafting` ni `stonesmeltery_crafting`. Inventer une
recette de planche pour le charpentier serait écrire du contenu que Java n'a pas.

---

## 5. Ce que les 21 fichiers ne couvrent pas, et qui n'est pas ici

Trois fichiers du domaine ne sont pas de la datagen et ne sont donc pas dans cette
mission :

- `DefaultRecruitmentItemsProvider.java` (le prix d'embauche d'un visiteur, 7
  paliers) — **pas porté**, à sa place dans `src/colony` ou `src/visitors` ;
- `data/minecolonies/crafterrecipes/lumberjack/strip_logs.json` et
  `strip_stems.json` — livrés, **jamais générés** : ce sont des
  `type: recipe-template` (substitution `[NS]`/`[PATH]` sur le tag `minecraft:logs`),
  dont le format est déjà porté par `src/crafter_recipes/template.rs`. Mon dossier ne
  les écrit pas : `DefaultLumberjackCraftingProvider` n'écrit que le bambou
  (`:40-46`), avec ce commentaire en clair : « Bamboo blocks, whilst they can be
  stripped, do not fall under the logs tag, hence they do not appear as part of the
  strip_logs.json ».

---

## 6. Un `intermediate` que Java lui-même trouve faux

**Ce que je voulais faire** : écrire `water` comme intermédiaire des 32 recettes du
mélangeur à béton, puisque la poudre a besoin d'eau.

**Ce qui existe** : la datagen écrit `minecraft:air` et le dit dans un TODO
(`DefaultConcreteMixerCraftingProvider.java:69-73`) : « it makes sense for this to
have WATER as an intermediate, but the RS logic and JEI rendering don't currently
support that. Previous versions just used air, so we'll do the same for now. »

**Ce que j'ai fait** : `air`, comme la datagen — le port suit les fichiers livrés, pas
l'intention. Le commentaire Java est recopié au-dessus de la table `CONCRETE_MIXER`
pour qu'un futur lecteur ne « corrige » pas la valeur.

---

## 7. L'ordre des clés JSON n'est pas reproduit

**Ce que je voulais faire** : un `diff` octet par octet contre `data/`.

**Ce qui existe** : `DataProvider.saveStable` ne rend pas l'ordre d'insertion du
builder, et `data/` est trié à la main par Gson (mesuré : `alchemist/magicpotion.json`
donne `type` en tête puis l'ordre alphabétique, `enchanter/tome1.json` donne
`type` puis `additional-output`…). L'ordre d'un objet JSON n'a pas de sens pour un
lecteur.

**Ce que j'ai fait** : un ordre fixe lisible, et une comparaison **valeur par
valeur** (`the_135_files_are_the_shipped_ones`) — c'est la même convention que
`generation/json.rs:18-23`. Les tableaux, eux, gardent leur ordre : c'est
significatif (`inputs`, `research-id`).

---

## 8. Ce que le module n'expose pas

Aucune fonction ne lit un fichier, ne consulte une horloge, n'appelle l'hôte : un
`Table` est une constante et `files()` rend un `Vec<File>`. Ce qui n'existe donc pas
ici, volontairement :

- **aucun refus** : rien à refuser. Une recette est une constante écrite à la main ;
  un `Result` n'aurait aucun cas d'erreur — d'où l'absence de `unwrap()` (il n'y a
  rien à déballer). Les tests qui lisent `data/` refusent par message nommé
  (`shipped()` rend `None` si le fichier est absent, et le test dit lequel).
- **aucune résolution d'objet** : les identifiants sont recopiés tels quels
  (`minecraft:potion{Potion:"minecraft:water"}` est un identifiant **avec** son tag,
  écrit par `stackAsJson`, `CustomRecipeProvider.java:229-236`). Le module ne vérifie
  pas que l'objet existe — c'est `src/items` qui le sait, et le pont n'existe pas
  encore.
