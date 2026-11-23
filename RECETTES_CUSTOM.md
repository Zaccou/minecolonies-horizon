# Les quatre recettes maison : le type est enregistrable, la table ne bouge pas

Réponse à la question posée avant d'écrire, puis ce qui a été écrit, puis ce qui reste à trancher.
Tout `fichier:ligne` ci-dessous a été ouvert, pas deviné.

## 1. La question — **oui, l'API sait enregistrer un type de recette**

Le SDK installé (`.horizon/sdk/api/crates/`, le seul qui fasse foi) contient la surface complète :

| Ce qu'il faut | `fichier:ligne` |
| --- | --- |
| déclarer un type de recette | `horizon-mod-vocab/src/parts/crafting_recipes.rs:180-181` — `fn register_recipe_type(&mut self, name: &str)` |
| enregistrer un sérialiseur **lu seulement** (jamais matché) | `.../parts/recipe_serializers.rs:53-64` — `register_read_only_recipe_serializer<S: RecipeSerializer>(name, recipe_type, serializer)` |
| enregistrer un sérialiseur **brut** (JSON conservé) | `.../parts/recipe_serializers.rs:65-69` — `register_raw_recipe_serializer(name, recipe_type)` |
| enregistrer un type **fabriqué** (`matches`/`assemble`) | `.../parts/crafting_recipes.rs:159-170` — `register_crafting_recipe_serializer<K: CraftingRecipeKind>(name, kind)` |
| le trait d'un sérialiseur lu seulement | `.../parts/recipe_serializers.rs:5-16` — `trait RecipeSerializer { type Value; fn codec(); fn decode(&self, json: &str); fn write(&self, value) }` |
| le trait d'un type fabriqué | `.../parts/crafting_recipes.rs:79-106` — `trait CraftingRecipeKind` |
| l'implémentation réelle, avec validation de namespace et refus nommés | `horizon-mod-api/src/parts/crafting_recipes.rs:3-51` |
| `Registrar` en hérite | `horizon-mod-vocab/generated/parts_modules.rs:82` |
| relire les recettes en jeu | `horizon-mod-vocab/src/host/recipes.rs:9-29` — `recipes_of_type(kind) -> Arc<[Recipe]>`, et le JSON du fichier pour un type de mod (`src/item/crafting.rs:143-175`) |

Donc : **oui pour l'enregistrement**. Ce que l'API ne donne pas, c'est un type **fabriqué** qui
nomme des items : `decode`/`matches`/`assemble` ne reçoivent aucun `Host`
(`parts/crafting_recipes.rs:86-94`) et `ItemKey` est opaque (`src/item/types.rs:35`,
`pub struct ItemKey(pub(crate) u32)`). C'est `src/recipes_custom/MANQUANT.md` §1, avec la signature
proposée.

## 2. La raison écrite était fausse — et c'est mesuré

La note reprise dans `MANQUANTS.md:37-40` et dans `src/crafting/register.rs:3-10` dit qu'un type
inconnu fait refuser **toute** la table, en citant `crates/horizon-client/src/crafting.rs:1622-1632`
et `crafting/mod_kinds.rs:24-43`. Dans l'arbre du jeu présent ici :

- `crates/horizon-client/src/crafting.rs:1626-1636` : un fichier dont le `type` ne commence pas par
  `minecraft:` devient un `RecipeSnapshot` de son type — **gardé**, pas refusé ;
- `:1637-1642` : il est rangé dans `by_type` puis `continue` — il ne coûte rien aux autres fichiers
  et il est relisible par `Host::recipes_of_type` ;
- `:1509` : le contrôle des **types d'ingrédient** — le seul qui jette un fichier (`:1521-1527`) —
  n'est fait que pour les fichiers dont le `type` est `minecraft:` (`:1486-1488`). Les trois
  `compostables*.json` (`minecolonies:food`, `minecolonies:plant`) échappent donc aussi à ce filtre ;
- **`crafting/mod_kinds.rs` n'existe pas** dans cet arbre, et la chaîne « unregistered recipe
  serializer » non plus : la citation d'origine ne désigne aucun fichier.

Conséquence : enregistrer les deux types n'évite aucune catastrophe — ça rend chaque fichier **typé,
vérifié au chargement et relisible** au lieu d'être une donnée opaque que personne ne lit. C'est ce
que fait le code livré ici.

## 3. La sémantique, dans le Java

### `minecolonies:composting` — un barème, pas une fabrication

- `api/crafting/CompostRecipe.java:28` : la recette est une `Recipe<Container>` ;
- `:79-83` : **`matches` rend `false`** — elle ne matche aucune grille ;
- `:39-45` + `:31` : le résultat est construit dans le constructeur, `6 × minecolonies:compost` —
  il n'est **pas** dans le fichier ;
- `:127-130` : `MAX_ITEMS / strength` items par opération, `MAX_ITEMS = 64`
  (`api/tileentities/AbstractTileEntityBarrel.java:14`) → strength 8 = 8 items, 4 = 16, 2 = 32 ;
- `:144-150` : sérialisation — `input` obligatoire (`:146`), `strength` par défaut 1 (`:147`) ;
- `apiimp/initializer/ModRecipeSerializerInitializer.java:21-22` : le sérialiseur **et** un
  `RecipeType` propre, tous deux nommés `composting`.

### `minecolonies:zero_waste` — une recette sans forme qui ne rend rien

- `api/crafting/ZeroWasteRecipe.java:38` : étend `ShapelessRecipe` ;
- `:47-54` : `getRemainingItems` écrase **toutes** les cases avec `ItemStack.EMPTY` — la bouteille
  d'eau ne revient pas ; c'est sa seule différence avec une recette sans forme de la vanille ;
- `:70-79` : `result` lu par `ShapedRecipe.itemStackFromJson` (objet `{"item": …}`, pas le `id` de
  26.3), `ingredients` lus un par un ;
- `ModRecipeSerializerInitializer.java:24` : un sérialiseur, **aucun** `RecipeType` — le type est
  donc `minecraft:crafting`.

## 4. Ce que j'ai écrit

Uniquement dans `src/recipes_custom/` :

| Fichier | Contenu |
| --- | --- |
| `mod.rs` | la table `REGISTRATIONS` (2 entrées, **seule source**), `register(&mut dyn Registrar)` qui la parcourt — `register_recipe_type("minecolonies:composting")` puis un `register_read_only_recipe_serializer` par entrée —, `decode(type, json)` qui route vers le bon sérialiseur, et les tests |
| `composting.rs` | `CompostingKind : RecipeSerializer`, `Value = String` (le fichier ressort verbatim), décodage **validé** par `crate::crafting::Composting::parse` (les règles du `fromJson` Java, y compris le refus d'un `strength` nul que Java divise par zéro, `CompostRecipe.java:129`) |
| `zero_waste.rs` | `ZeroWasteKind : RecipeSerializer`, même forme, validé par `crate::crafting::ZeroWaste::parse` ; doc de la règle « la grille ne rend rien » et du pourquoi elle n'est pas encore fabricable |
| `MANQUANT.md` | les trois points qui ne dépendent pas de ce dossier (surface manquante, déplacement, double enregistrement) |

Aucune duplication de règle : les règles Java vivent dans `src/crafting/` (`Composting`,
`ZeroWaste`, `Refusal`) et sont **réutilisées**, pas recopiées. `lib.rs`, `Cargo.toml` et
`horizon-mod.toml` n'ont pas été touchés.

## 5. Le compte des recettes : 154 avant, 154 après

Mesuré sur ce dossier :

| Dossier | Fichiers |
| --- | ---: |
| `data/minecolonies/recipe/` (ce que le moteur lit) | **154** |
| `recettes-custom/` (tenus hors table) | **4** |
| total | 158 |

Enregistrer les deux types **n'ajoute ni ne retire rien** à la table : ce module ne déplace aucun
fichier. Le test `the_engine_table_is_the_same_before_and_after_this_module` le vérifie dans les deux
sens (`154 + fichiers maison déjà déplacés`), donc il reste juste si le déplacement est fait plus tard.

**Les quatre fichiers ne sont pas déplacés, et ce n'est pas un oubli.** Le chemin demandé,
`data/minecolonies/horizon/recipe/`, est **refusé par la clôture de contenu** :
`crates/horizon-mod-package/src/content.rs:1148-1166` n'accepte sous `data/<ns>/horizon/` que
`block/`, `item/`, `mob_effect/`, `creative_tab/`, `fluid/`, `entity_type/` et `menu/`, et refuse le
reste par une erreur nommée — un `recipe/` là-dedans empêcherait le paquet de se charger. Le vrai
dossier du moteur est `data/<namespace>/recipe/` (`host/recipes.rs:10-11`), mais un autre module du
port l'interdit par test : `src/recipes_content/mod.rs:116-159` compte exactement 154 fichiers et
refuse la présence de ces deux types dans `data/minecolonies/recipe/`. Déplacer les quatre fichiers
casserait donc ce test-là, qui n'appartient pas à mon dossier.

Les deux fichiers ont été vérifiés par `python3 -m json.tool` (les quatre : `ok`) — ils sont intacts.

## 6. Les tests écrits (et ce qu'ils prouvent)

- `every_file_names_a_declared_type` — les quatre fichiers sont trouvés (dans `recettes-custom/`
  ou déjà dans `data/`), nomment exactement les deux types, et **chaque type a une entrée de
  `REGISTRATIONS`** : retirer un enregistrement fait échouer ce test ;
- `every_file_decodes_through_its_declared_kind` — les quatre passent leur sérialiseur et ressortent
  **verbatim** (`decode` rend le texte reçu, à l'octet) ;
- `an_undeclared_type_is_a_named_refusal` — un type non déclaré rend
  `crafting.refusal.unknown_kind: …`, jamais un silence ;
- `the_engine_table_is_the_same_before_and_after_this_module` — le compte 154 / 154 ci-dessus ;
- `composting::the_three_files_carry_the_strengths_the_java_scale_needs` — 4/2/8 et 16/32/8 items par
  opération, résultat `minecolonies:compost × 6` hors fichier ;
- `composting::a_strength_of_zero_is_refused_at_load_instead_of_dividing_by_zero` et
  `a_missing_input_is_a_named_refusal` — les deux refus nommés du Java ;
- `zero_waste::the_grid_keeps_nothing_which_is_the_whole_point_of_the_type` — `remainders()` rend
  une case vide par ingrédient, aucun item, comme `ZeroWasteRecipe.java:49-53` ;
- `zero_waste::a_shapeless_grid_of_the_two_items_matches_and_a_longer_one_does_not` — la règle
  `ShapelessRecipe.matches` sur les deux items du fichier (ordre indifférent, taille exacte).

## 7. Vérification — ce qui a été lancé, et ce qui ne l'a pas été

**Aucune compilation n'a été lancée** : la session a été coupée par un redémarrage du serveur
OpenCode à 17:36 UTC, et la reprise m'a explicitement demandé de ne lancer aucune compilation
(l'orchestrateur s'en charge). Je ne peux donc **pas** écrire `VERT` ici — la commande à passer est :

```sh
ssh deb '/home/zaccou/bin/port-check recipes_custom'
```

Le filtre ne couvre que ce dossier ; la suite complète (`cargo test` sans filtre) doit rester verte
aussi, et le code livré ne touche aucun autre module.

Deux risques de compilation que j'ai réduits au minimum, mais que je signale plutôt que de les
cacher :

1. **`mod_api::RecipeSerializer` / `CraftingRecipeCodec` / `CraftingGrid`** : les trois noms sont
   bien réexportés à la racine du crate (`horizon-mod-vocab/generated/mod_api_exports_root.rs`), et
   `codec()` exige un `Value: Wire` — d'où `Value = String` (`wire/mod.rs:770` implémente `Wire for
   String`), pour ne dépendre d'aucun `#[derive]`.
2. **`register_read_only_recipe_serializer`** est une méthode inhérente à `impl dyn Registrar`
   (`parts/recipe_serializers.rs:53`), appelable sur `&mut dyn Registrar` sans import
   supplémentaire — c'est déjà ce que fait `src/crafting/register.rs:59-61` pour `register_recipe_type`.

## 8. Ce qui reste, et à qui

1. **`src/lib.rs`** (orchestrateur) : appeler `recipes_custom::register(registrar)` dans
   `Hooks::register`. Il n'y a aujourd'hui **aucun** appel — ni `recipes_custom::register`, ni
   `crafting::register` (`grep -n "register(registrar)" src/lib.rs` ne rend rien, et
   `src/crafting/MANQUANT.md` §1 le dit de son côté). Il ne faut en ajouter **qu'un** : brancher les
   deux fait refuser le démarrage par nom (« registered recipe type … twice »,
   `horizon-mod-api/src/parts/crafting_recipes.rs:12-17`), puisque `src/crafting/register.rs:56-62`
   déclare les deux mêmes noms en brut. Détail : `src/recipes_custom/MANQUANT.md` §3.
2. **La fabrication de `zero_waste`** demande un `Host` dans `decode`/`matches`/`assemble` : signature
   proposée, raison et contre-propositions écartées dans `MANQUANT.md` §1 — c'est la matière d'une
   issue côté Horizon.
3. **Le déplacement des quatre fichiers** est une décision d'orchestration (deux lignes dans
   `src/recipes_content/mod.rs` + `MANQUANTS.md` régénéré) ; une fois faite, la table passe de 154 à
   158 et les tests de ce dossier restent verts sans retouche. Détail : `MANQUANT.md` §2.
