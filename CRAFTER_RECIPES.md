# Les recettes des colons artisan : format, emplacement, chargeur

`data/minecolonies/crafterrecipes/` — **163 fichiers portés verbatim**, un chargeur Rust dans
`src/crafter_recipes/` (2 385 lignes, 34 tests), et zéro fichier écrit hors de ce dossier et de
`src/crafter_recipes/`.

Ce ne sont pas des recettes vanilla : c'est un système propre à MineColonies, lu par un écouteur
qui lui appartient (`CrafterRecipeListener`), et il ne se charge pas par le chargeur de recettes du
moteur.

| | |
| --- | --- |
| fichiers source | **163** — 161 dans `src/datagen/generated/…/crafterrecipes/`, 2 dans `src/main/resources/…/crafterrecipes/` |
| fichiers portés | **163**, `cmp` identique sur les 163, `diff` vide sur les 6 cités plus bas |
| JSON valides | **163 / 163** (`python3 -m json.tool`) |
| type `recipe` | 161 |
| type `recipe-template` | 2 |
| artisan `lumberjack_custom` | 1 recette + 2 gabarits |
| lignes de Rust | `format.rs` 913 · `manager.rs` 617 · `template.rs` 717 · `mod.rs` 138 |
| tests | **34** (15 format, 12 template, 7 manager) |
| `port-check crafter_recipes` | pas lancé par moi cette fois (voir §9) |

---

## 1. Le format, champ par champ

### 1.1 Qui décide du dossier, et de ce qu'un `type` déclenche

`CrafterRecipeListener` est un `SimpleJsonResourceReloadListener` sur le dossier `crafterrecipes` :

- `core/datalistener/CrafterRecipeListener.java:21-22` — la classe, avec son `Gson` ;
- `:27-32` — `super(GSON, "crafterrecipes")` : « Directory is: (namespace)/crafterrecipes/(path) » ;
- `:43-69` — `apply` : un seul passage sur `Map<ResourceLocation, JsonElement>` ;
- `:50-63` — le `switch` sur `type`, **sans `default`** :

| `type` | branche | effet | défini à |
| --- | --- | --- | --- |
| `recipe` | `:52-54` | `CustomRecipe.parse` puis `addRecipe` | `CustomRecipe.java:52` |
| `recipe-multi-out` | `:53-55` | **la même** — `parse` ne relit jamais `type` | `:57` |
| `recipe-template` | `:56-58` | `addRecipeTemplate`, développement différé | `:67` |
| `remove` | `:59-62` | `removeRecipe(new ResourceLocation(getAsString(json, "recipe-id-to-remove", "")))` | `:72` |
| `recipe-multi-in` | **aucune** | la constante existe (`:62`) et personne ne la lit | — |
| autre | aucune | ignoré en silence | — |

- `:65-68` — `catch (JsonParseException)` : un fichier illisible est **sauté**, le reste du dossier
  tient. C'est la seule erreur que Java attrape ici.
- `:71-72` — le compte final : `totalRecipes` par artisan.
- `:48` — `entry.getValue().getAsJsonObject()` : une racine qui n'est pas un objet lève
  `IllegalStateException`, **hors** du `catch`.

L'écouteur est posé par `core/event/FMLEventHandler.java:48`, et les gabarits sont développés plus
tard, côté serveur, une fois les tags chargés : `core/event/DataPackSyncEventHandler.java:56` →
`CustomRecipeManager.resolveTemplates()`.

### 1.2 Une recette (`type: recipe`)

`CustomRecipe.java:253-391`. Chaque ligne est reportée telle quelle dans
`src/crafter_recipes/format.rs::parse`, avec le numéro en commentaire.

| propriété | type JSON | défaut | Java | devient (port) |
| --- | --- | --- | --- | --- |
| `crafter` | chaîne | `"unknown"` | `:258-261`, champ `:162` | `Recipe::crafter` |
| `inputs` | tableau d'objets | vide | `:262-276` | `Recipe::inputs` |
| `inputs[].item` | chaîne `id{snbt}` | — | `ItemStorage.java:154-156` | `Input::stack` |
| `inputs[].count` | entier | `1` | `ItemStorage.java:157` | `Stack::count` |
| `inputs[].matchType` | chaîne | `"exact"` | `ItemStorage.java:158` | `Input::ignore_nbt` |
| `result` | chaîne `id{snbt}` | absent → pile vide | `:278-285` | `Recipe::result` (`None`) |
| `count` | entier | `1` | `:341-344` | `Stack::count` du résultat |
| `loot-table` | id | absent | `:287-290` | `Recipe::loot_table` |
| `tool` | id | `none` | `:292-296`, champ `:232` | `Recipe::tool` |
| `additional-output` | tableau d'objets | vide | `:298-317` | `Recipe::secondary` |
| `alternate-output` | tableau d'objets | vide | `:320-339` | `Recipe::alt_outputs` |
| `intermediate` | id de bloc | `minecraft:air` | `:345-352` | `Recipe::intermediate` (`None`) |
| `research-id` | id **ou** tableau | vide | `:353-362` | `Recipe::research_ids` |
| `not-research-id` | id **ou** tableau | vide | `:363-372` | `Recipe::excluded_research_ids` |
| `min-building-level` | entier | `0` | `:373-376`, champ `:207` | `Recipe::min_building_level` |
| `max-building-level` | entier | `5` | `:377-380`, champ `:212` | `Recipe::max_building_level` |
| `must-exist` | booléen | `false` | `:381-384`, champ `:217` | `Recipe::must_exist` |
| `show-tooltip` | booléen | `false` | `:385-388`, champ `:222` | `Recipe::show_tooltip` |

Points de détail qui viennent des lignes, pas de l'intuition :

- **le `count` du résultat n'est posé que sur une pile non vide** (`:341-344`, test
  `ItemStackUtils.isEmpty`) : un `result` que le registre ne connaît pas garde le compte `1` ;
- **un ingrédient qui ne nomme rien est retiré, pas refusé** (`:270-273` teste
  `ItemStorage.isEmpty`, `ItemStorage.java:316-319` : pile vide **ou** `amount <= 0`) ;
- **une entrée de sortie sans `item` est sautée** (`:305`, `:327`) ;
- **`matchType: "ignore"`** est la seule valeur qui change quelque chose ; le type de dégât, lui,
  est **toujours** ignoré (`ItemStorage.java:159`), donc il n'y a pas de champ pour lui ;
- **`tool` passe par un registre** (`ModEquipmentTypes.getRegistry().getValue`, `:295`) : une id
  inconnue retombe sur la valeur par défaut `none`, ce n'est pas un refus ;
- **les noms de propriété** sont des constantes recopiées (`:47-157`) plus `count`/`item`/`matchType`
  (`NbtTagConstants.java:725-728`) ;
- **une id sans deux-points prend `minecraft:`** (`ItemStackUtils.idToItemStack`, `:797-809`), et le
  texte après le premier `{` est le tag (`:794-796`), gardé tel quel par le port ;
- **une propriété inconnue est ignorée** : Java lit par `has(...)`, le port aussi — un futur champ
  de MineColonies ne cassera pas une recette portée.

### 1.3 Un gabarit (`type: recipe-template`)

`CustomRecipe.parseTemplate` (`:402-439`) plus `populateTemplate` (`:462-558`) et la substitution
`ItemStackUtils.parseIdTemplate` (`:845-868`).

| propriété | rôle | Java |
| --- | --- | --- |
| `tag` | le tag dont chaque item devient une recette | `:407` |
| `recipe` | le corps de recette, recopié et substitué pour chaque item | `:408` |
| `filter` | `{include, exclude}` ou une règle d'inclusion seule | `:411-421` |

Substitution (`ItemStackUtils.java:845-868`, motif `:66-68`) :

```text
[NS]        → le namespace de l'item du tag          (:856)
[PATH]      → son chemin                             (:863)
[PATH:a=b]  → son chemin, « a » remplacé par « b »   (:861)  ← String.replace, toutes occurrences
```

Filtre (`:441-460`) : chaque règle est une chaîne ou un tableau de chaînes, testées par `contains`
sur l'id **entière** (`:451-459`) ; une règle absente vaut « tout » pour `include` et « rien » pour
`exclude` (`:443-448`, `defaultResult` passé en `:414`/`:415`). L'id d'une recette produite est
`namespace-du-gabarit:chemin-du-gabarit/namespace/item` (`:430`).

Ce qui arrive à un candidat (`:470-551`) :

| échec de substitution | conséquence | Java |
| --- | --- | --- |
| `inputs[].item` | le candidat entier est rejeté | `:470-488` |
| `result` | idem | `:490-499` |
| `additional-output[].item` | idem | `:501-519` |
| `alternate-output[].item` | **seule cette alternative** est retirée | `:521-541` |
| ni `result`, ni `loot-table`, ni alternative restante | candidat rejeté | `:543-551` |

### 1.4 Un retrait (`type: remove`)

`CrafterRecipeListener.java:59-62` : `new ResourceLocation(getAsString(json, "recipe-id-to-remove", ""))`
— la chaîne vide par défaut n'est pas une id valide, donc un `remove` sans cible **lève**.
Le retrait est **différé** : `CustomRecipeManager.removeRecipe` (`:115-121`) ne fait qu'empiler,
et `removeRecipes` (`:249-275`) applique au premier accès à la table (`:154`) — un `remove` peut
viser une recette d'un pack lu plus tard. Il retire la recette du **premier** artisan qui la
connaît (`:255-258`) et sort sa sortie principale et ses alternatives de l'index (`:262-268`).

### 1.5 La table

`CustomRecipeManager` : `recipeMap` artisan → id → recette (`:46`, `:87-109`), `recipeOutputMap`
item → recettes (`:51`, `:96-108`), `removedRecipes` (`:57`), `recipeTemplates` (`:67`),
`getRecipes` (`:152-157`), `getAllRecipes` (`:162-165`), `getRecipeByOutput` (`:172-233`,
comparaison `ItemStack.matches` en `:192`), `reset` (`:138-145`).

---

## 2. Où vivent les fichiers, et pourquoi

**`data/minecolonies/crafterrecipes/<artisan>/<nom>.json`**, exactement la disposition Java. Pas
hors des dossiers lus, pas renommé, pas aplati.

Trois mesures font cette réponse.

### 2.1 Le moteur ne lit que les dossiers qu'un écouteur réclame

- `crates/horizon-client/src/game/world/packs/mod.rs:887-928` — `reload_files` construit sa liste
  par `pack.list_under(top, &[converter.directory()])` : **un seul nom de dossier** par écouteur.
- `crates/horizon-client/src/game/world/server_reload/mod.rs:47` — l'appel, avec `"data"` en haut.
- `crates/horizon-assets/src/resource_source.rs:558-597` — `list_under` ne visite que les `kinds`
  demandés, et filtre les archives sur les noms déjà indexés.

`crafterrecipes` n'est le `directory()` d'aucun convertisseur : le dossier est **inerte**. Rien
n'essaie de lire `strip_logs.json`, donc son `"type": "recipe-template"` ne peut pas casser quoi
que ce soit.

### 2.2 Le contrôle de contenu d'un `.hmod` ne regarde pas là

- `crates/horizon-mod-package/src/content.rs:1117-1155` — `Content::check` parcourt bien tous les
  fichiers `data/…`, mais ne classe que `data/<namespace>/horizon/…` (`:1130-1138`) ; **tout autre
  chemin est sauté** (`continue`).
- `:1148-1152` — c'est **sous `horizon/`** qu'un dossier inconnu est refusé (« holds block/, item/,
  mob_effect/, creative_tab/, fluid/, entity_type/ and menu/*.json only »). `crafterrecipes/` n'est
  pas sous `horizon/`.
- `:52-90` — `check_namespace` autorise tout chemin dans un namespace que le manifeste possède ;
  `minecolonies` y est (`horizon-mod.toml:14`).

### 2.3 Le contre-exemple qui a coûté quatre fichiers

`data/minecolonies/recipe/` est lu par le chargeur de recettes, et **un seul** fichier nommant un
sérialiseur non enregistré fait refuser **toute la table** (`crates/horizon-client/src/crafting.rs:1622-1632`,
`crafting/mod_kinds.rs:24-43`). C'est pourquoi `compostables*.json` et `soy_milk.json` sont dans
`recettes-custom/` (`MANQUANTS.md`).

Les recettes d'artisan n'ont pas ce problème **parce que le dossier n'est pas lu**, pas parce que
leur format serait toléré. Les y verser (`recipe/`) serait une faute : `recipe-template` n'est pas
un sérialiseur de recette, et les 161 autres fichiers portent des propriétés (`crafter`,
`min-building-level`, `additional-output`) que la recette vanilla ne connaît pas.

### 2.4 Et le jour où un écouteur les lira

L'API le permet sans rien déplacer : `add_server_reload_listeners`
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/add_server_reload_listeners.rs:11-17`), puis
`ServerReloadListeners::add_listener(id, FileToIdConverter::json("crafterrecipes"), …)`
(`…/world/server_reload.rs:99-107`), et la lecture par `ServerReloadContext::list`/`read`
(`:57-65`). C'est exactement le nom de dossier que Java passe à son écouteur
(`CrafterRecipeListener.java:31`).

---

## 3. Comptes source contre comptés portés

La source Java a **deux** emplacements, et les deux comptent : les fichiers écrits à la main et le
datagen généré (c'est de là que viennent les 154 recettes vanilla déjà portées, voir
`convertir_recettes.py:4`).

| source | fichiers |
| --- | ---: |
| `minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/crafterrecipes/` | **161** |
| `minecolonies-src/src/main/resources/data/minecolonies/crafterrecipes/` | **2** |
| **total** | **163** |

| porté | fichiers |
| --- | ---: |
| `port-minecolonies/data/minecolonies/crafterrecipes/` | **163** |

Aucun chemin n'est présent dans les deux sources (`comm -12` vide), donc 161 + 2 = 163 sans
collision ni écrasement.

Vérifications faites, sortie brute :

```text
$ for f in $(cd data/minecolonies/crafterrecipes && find . -name '*.json' | sort); do cmp -s ... ; done
différences: 0
$ for f in $(find data/minecolonies/crafterrecipes -name '*.json'); do python3 -m json.tool "$f" > /dev/null; done
json invalides: 0
```

`diff -u` sur six fichiers, un par famille (les deux gabarits, une recette simple, une recette à
sorties multiples, une recette à butin, une recette à `matchType`) :

```text
--- diff lumberjack/strip_logs.json            identique (0 ligne)
--- diff lumberjack/strip_stems.json           identique (0 ligne)
--- diff lumberjack/strip_bamboo_block.json    identique (0 ligne)
--- diff baker/bread.json                      identique (0 ligne)
--- diff sifter/diamond/dirt.json              identique (0 ligne)
--- diff enchanter/tome1.json                  identique (0 ligne)
```

Disposition portée : 14 dossiers d'artisan, plus les quatre sous-dossiers du sifter
(`diamond/`, `flint/`, `iron/`, `string/`).

### 3.1 Ce que les 163 fichiers utilisent réellement

Mesuré, pas supposé :

| propriété | fichiers |
| --- | ---: |
| `type` | 163 (161 `recipe`, 2 `recipe-template`) |
| `crafter` | 163 (161 à la racine, 2 dans le corps du gabarit) |
| `inputs` | 163 · 393 ingrédients, dont 105 avec `count` et **5** avec `matchType` |
| `intermediate` | 163 |
| `result` | 135 |
| `loot-table` | 37 |
| `count` | 37 |
| `additional-output` | 35 · 237 entrées |
| `min-building-level` | 77 |
| `max-building-level` | 11 |
| `show-tooltip` | 49 |
| `research-id` | 23 (**21 en chaîne, 2 en tableau**) |
| `not-research-id` | 6 |
| `tool` | 10 (8 à la racine, 2 dans les gabarits) |

Aucun fichier livré n'utilise `remove`, `recipe-multi-out` ni `recipe-multi-in` : le chargeur les
traite quand même, parce que ce sont des branches du format (et deux d'entre elles ont un test).

Par artisan (fichiers de type `recipe`) : `concretemixer_custom` 32, `baker_crafting` 19,
`blacksmith_crafting` 16, `sifter_custom` 16, `chef_crafting` 15, `crusher_custom` 14,
`mechanic_crafting` 12, `enchanter_custom` 9, `baker_smelting` 6, `netherworker_custom` 6,
`stonemason_crafting` 6, `dyer_crafting` 3, `fletcher_crafting` 3, `farmer_crafting` 2,
`alchemist_crafting` 1, `lumberjack_custom` 1 — plus les 2 gabarits, qui déclarent
`lumberjack_custom` dans leur corps.

---

## 4. Le chargeur (`src/crafter_recipes/`)

| fichier | rôle | Java |
| --- | --- | --- |
| `format.rs` | un objet JSON → `Recipe`, champ par champ | `CustomRecipe.parse` (`:253-391`) |
| `template.rs` | substitution `[NS]`/`[PATH]`, filtre, développement d'un gabarit | `parseTemplate` + `parseIdTemplate` |
| `manager.rs` | la table, les retraits et les gabarits différés, un passage sur un dossier | `CustomRecipeManager`, `CrafterRecipeListener.apply` |
| `mod.rs` | la doc du dossier, le trait `ItemFacts`, les fixtures de test | — |

### 4.1 Le contrat

```rust
pub struct DataFile<'a> { pub id: &'a str, pub text: &'a str }   // id = "minecolonies:lumberjack/strip_logs"
pub fn load(files: &[DataFile<'_>], items: &dyn ItemFacts) -> (CrafterRecipes, LoadReport);
pub fn CrafterRecipes::resolve_templates(&mut self, items: &dyn ItemFacts) -> Resolution;
```

Deux temps, comme Java : `load` est `CrafterRecipeListener.apply` et **ne développe pas** les
gabarits (`DataPackSyncEventHandler.java:56` le fait après les tags) ; `resolve_templates` est
`CustomRecipeManager.resolveTemplates` (`:282-297`).

`ItemFacts` est exactement les deux questions que Java pose au registre d'items — `is_item`
(`ItemStackUtils.java:866`) et `tag_items` (`CustomRecipe.java:425`) — et rien de plus. Le port ne
peut pas les poser lui-même (l'écouteur reçoit des octets, pas un registre), et `TagsHost` n'a pas
de « items de ce tag » (`src/crafter_recipes/MANQUANT.md` §2).

### 4.2 Aucun `unwrap()` sur une donnée venue d'un fichier

Chaque lecture passe par un helper qui rend `Result<_, Refusal>` : `text_field`, `text_of`,
`array_of`, `int_or`, `bool_or`, `id_of`, `id_field`, `id_list`, `stacks_of`, `input_of`,
`stack_of_text`. `Refusal` a **14 variantes**, chacune disant quelle ligne Java aurait levé :
`NotJson`, `NotAnObject`, `UnknownType`, `TypeNotHandled`, `NotAString`, `NotAnIdentifier`,
`NotAnArray`, `NotAnInt`, `NotABoolean`, `TemplateWithoutTag`, `TemplateWithoutRecipe`,
`NotAnItem`, `NoOutputs`, `RemoveWithoutId`. `Refusal::reason()` rend une phrase qui **cite le
fichier, la propriété et le texte fautif**.

### 4.3 La seule divergence de comportement, et elle est voulue

Java **lève** sur une id malformée (`new ResourceLocation`), un `count` qui n'est pas un nombre
(`getAsInt`), un tableau attendu qui n'en est pas un (`getAsJsonArray`). `CrafterRecipeListener`
n'attrape que `JsonParseException` (`:65-68`), donc l'exception sort de `apply` et **toute la
rechargée de données tombe** — pas seulement la recette fautive.

Le port refuse **le fichier**, le nomme, et continue. C'est la règle du projet (« un `Result` avec
un refus nommé ») appliquée à un cas où Java n'a pas de `Result` du tout, et c'est écrit dans
`mod.rs` §« Deux règles du port » plutôt que découvert par surprise.

Deux autres écarts, tous deux documentés en tête de `manager.rs` :

1. **l'index par sortie** est tenu par id d'item écrit, là où Java indexe par item **résolu** —
   donc Java met toutes les sorties inconnues sous `minecraft:air` et deux recettes différentes
   peuvent s'y confondre ; le port garde l'id écrit (l'index reste lisible, et la différence ne
   porte que sur des sorties qui ne produisent rien de plaçable) ;
2. **`recipes(crafter)`** rend les recettes en ordre d'id, là où Java rend un `HashSet` sans ordre ;
   le résultat est le même ensemble, mais comparable.

Et une fidélité recopiée exprès : Java **ne dédoublonne pas** `recipeOutputMap` (`:96-108`), donc
une recette dont deux alternatives partagent un item y figure deux fois. Le port fait pareil.

---

## 5. Les tests (34)

`ssh deb '/home/zaccou/bin/port-check crafter_recipes'` exécute les tests dont le chemin contient
`crafter_recipes`, c'est-à-dire tous ceux-ci.

### 5.1 `format.rs` — 15 tests

| test | ce qu'il fixe |
| --- | --- |
| `une_racine_qui_n_est_pas_un_objet_est_refusee` | `NotAnObject` (`CrafterRecipeListener.java:48`) |
| `une_propriete_de_texte_en_objet_est_refusee` | `NotAString` (`GsonHelper` lève) |
| `une_id_malformee_est_refusee_avec_son_texte` | `NotAnIdentifier`, le texte fautif dans la phrase |
| `un_tableau_attendu_qui_n_en_est_pas_un_est_refuse` | `NotAnArray` ; un tableau **absent** n'est pas une erreur |
| `un_entier_attendu_qui_n_en_est_pas_un_est_refuse` | `NotAnInt` |
| `un_booleen_attendu_qui_n_en_est_pas_un_est_refuse` | `NotABoolean` + `"true"`/`"1"` comme `Boolean.parseBoolean` |
| `les_defauts_sont_ceux_de_java` | `crafter` `unknown`, `min` 0, `max` 5, `result` absent, `intermediate` absent |
| `le_compte_ne_s_applique_qu_a_une_sortie_connue` | `:341-344` |
| `un_ingredient_sans_item_inconnu_ou_vide_est_retire` | `:270-273`, `ItemStorage.java:316-319` |
| `match_type_ignore_se_lit_et_le_defaut_compare_le_nbt` | `ItemStorage.java:158` |
| `une_sortie_en_plus_porte_son_compte_et_une_entree_sans_item_est_sautee` | `:305`, `:308-311` |
| `une_recherche_se_lit_en_texte_comme_en_tableau` | `:353-372` |
| `une_id_sans_namespace_prend_minecraft_et_le_tag_reste_attache` | `:797-809`, `:794-796` |
| `le_type_absent_vaut_la_chaine_vide` | `CrafterRecipeListener.java:50` |
| `chaque_refus_nomme_son_fichier` | les 14 variantes citent leur fichier |

### 5.2 `template.rs` — 12 tests

Substitution (`[NS]`, `[PATH]`, `[PATH:a=b]`, toutes occurrences, `[PATH` incomplet laissé tel
quel, tag SNBT rattaché), filtre (absent = tout, les deux gabarits livrés, une chaîne comme règle),
`TemplateWithoutTag`, `TemplateWithoutRecipe`, `NoOutputs`, `NotAnItem` sur un ingrédient, et deux
tests sur les fichiers **livrés** lus par `include_str!` :

- `un_gabarit_livre_se_developpe_avec_son_id_complet` → `minecolonies:lumberjack/strip_logs/minecraft/oak_log`,
  trois alternatives, aucune retirée ;
- `une_alternative_sans_item_est_retiree_et_le_candidat_reste` → `crimson_stem` donne trois
  alternatives, `crimson_wood` et `stripped_crimson_wood` tombent (`:533-537`).

### 5.3 `manager.rs` — 7 tests

| test | ce qu'il fixe |
| --- | --- |
| `un_type_inconnu_est_nomme` | `UnknownType` — Java ne dit rien, le port nomme |
| `un_type_declare_mais_jamais_lu_est_nomme` | `recipe-multi-in` : `CustomRecipe.java:62` contre `CrafterRecipeListener.java:50-63` |
| `un_fichier_qui_n_est_pas_du_json_est_nomme` | `NotJson`, avec l'erreur de l'analyseur |
| `un_remove_sans_cible_est_nomme` | `RemoveWithoutId` (`:60`, `new ResourceLocation("")` lève) |
| `un_remove_retire_la_recette_et_ses_sorties_au_premier_acces` | `:115-121` + `:249-275` : rien avant l'accès, tout après |
| `la_table_range_par_artisan_et_indexe_les_alternatives` | `:87-109` : `by_output("minecraft:bread")` rend 2 (sortie principale + alternative) |
| `le_dossier_reel_se_charge_et_se_compte` | **le vrai dossier** |

Le dernier est celui qui demandait le brief : il lit `data/minecolonies/crafterrecipes/` **du
disque** (`env!("CARGO_MANIFEST_DIR")`, donc le dossier qui part dans le paquet), reconstruit l'id
de datapack de chaque fichier comme `SimpleJsonResourceReloadListener` le ferait, et vérifie :

- 163 fichiers, 161 recettes, 2 gabarits, 0 retrait, **0 fichier refusé** ;
- `minecolonies:baker/bread` : sortie `minecraft:bread`, intermédiaire `minecraft:furnace`,
  ingrédient `minecolonies:bread_dough` ;
- après `resolve_templates` : **2** recettes de plus (163 en table), **2** alternatives retirées,
  0 candidat refusé, et les deux ids dérivés présents.

Le registre d'items y est un double de test : `AnyItem` (tout existe) pour compter les 161 fichiers
sans qu'un item manquant du port fausse le compte, et huit items de `minecraft:logs` pour les
gabarits. Le test dit lequel il prête — le chargeur, lui, ne devine rien.

---

## 6. Ce qui reste impossible, ou pas encore fait

Écrit en détail dans `src/crafter_recipes/MANQUANT.md`, avec `fichier:ligne` et signature
proposée :

1. **un item avec son tag SNBT** — `ItemsHost::item_from_snbt` prend un compound complet, pas un
   couple `(id, tag)` ; le port garde le texte (`Stack::nbt`) et ne le lit pas. Aucun des 163
   fichiers n'en porte, donc rien n'est perdu aujourd'hui ;
2. **la liste des items d'un tag d'items** — `TagsHost` n'a que `block_in_tag` et `fluid_in_tag` ;
   conséquence mesurable : les 2 gabarits se développent en **zéro** recette tant que la liste
   n'est pas fournie ;
3. **l'écouteur n'est pas branché** — `lib.rs` est hors de mon périmètre ; les quatre lignes à
   écrire sont dans `MANQUANT.md` §3.

Lu, gardé dans `Recipe`, mais sans consommateur : `tool` (registre `ModEquipmentTypes`), `loot-table`
(drops par `CustomRecipeManager.buildLootData`), `research-id`/`not-research-id`
(`isValidForBuilding`), `must-exist` (`isPrecursorRecipeMissing`).

Non porté, volontairement : `serialize`/`deserialize` (`:886-968`) et l'envoi au client — c'est du
paquet, pas de la lecture de fichier ; à refaire le jour où le port aura un client à qui envoyer
les recettes.

---

## 7. `MANQUANTS.md` à la racine

Sa section « Ce qui n'est pas dans cette tranche » cite encore `crafterrecipes/` comme non porté.
Elle est **générée** par `convertir_recettes.py` (« ne pas éditer à la main : relancer le
script »), donc je ne l'ai pas touchée : elle se corrigera au prochain passage du script, qui lit
maintenant les 163 fichiers dans `data/minecolonies/crafterrecipes/` alors qu'il n'en connaît que
`recipe/`.

---

## 8. Fichiers écrits

| chemin | nature |
| --- | --- |
| `data/minecolonies/crafterrecipes/**` (163 fichiers) | copie verbatim, `diff` vide |
| `src/crafter_recipes/mod.rs` | réécrit (doc + `ItemFacts` + fixtures) |
| `src/crafter_recipes/format.rs` | nouveau |
| `src/crafter_recipes/template.rs` | nouveau |
| `src/crafter_recipes/manager.rs` | nouveau |
| `src/crafter_recipes/MANQUANT.md` | nouveau |
| `CRAFTER_RECIPES.md` | ce rapport |

Rien d'autre : `lib.rs`, `Cargo.toml`, `horizon-mod.toml`, `assets/`, `MANQUANTS.md` et le dossier
d'un autre agent sont intacts (`git status` ne montre que les lignes ci-dessus).

---

## 9. État de vérification, honnêtement

La compilation a été mesurée par l'orchestrateur à **18:09 UTC** : trois erreurs, toutes dans
`src/crafter_recipes/`.

1. `mod.rs:52` déclarait `pub mod manager` avant l'écriture de `manager.rs` — le fichier existe
   depuis (617 lignes) ;
2. et 3. `template.rs` appelait `format::split_nbt`, privé — passé en `pub(crate)` (comme
   `format::id_field`, que `manager.rs` appelle).

Je n'ai **pas** lancé `port-check` moi-même après ces corrections, sur consigne. Ce qui est
vérifiable de mon côté l'est : les 163 fichiers sont identiques à la source (`cmp`, `diff`), les
163 JSON sont valides (`python3 -m json.tool`), les 34 tests sont écrits avec leur ligne Java, et
la visibilité qui manquait est corrigée. La prochaine compilation tranchera le reste — et si elle
est rouge, la sortie nommera le fichier et la ligne, pas une intuition.
