# Générateur de recettes — passage à la forme 26.3

Fichiers écrits par cette session : `src/generation/recipes.rs`, `src/recipes_content/renames.rs`,
`src/recipes_content/mod.rs` (paragraphe de doc seulement), `src/recipes_content/MANQUANT.md` (§6),
et ce rapport. Aucun fichier de `data/` n'a été touché.

**État final mesuré** (wrapper de l'hôte, verrou pris, 17/11/2026) :

```
ssh deb '/home/zaccou/bin/port-check recipes'                  → test result: ok. 134 passed; 0 failed
ssh deb '/home/zaccou/bin/port-check recipes_content::renames' → test result: ok.   9 passed; 0 failed
ssh deb '/home/zaccou/bin/port-check generation::recipes::tests' → test result: ok. 12 passed; 0 failed
                                                               → port-check: VERT
```

Les six tests rouges de la mission sont dans ces deux paquets de tests et passent.

Note d'exécution : `hz-clone recipes` n'existe pas sur l'hôte — `ls` des clones rend
`horizon-{b,c,d,e,f,g,h,i,se}`, pas `horizon-recipes`, et `hz-clone` sort en code 2 (« clone inconnu »).
Le wrapper de **ce** dépôt est `port-check` (`/home/zaccou/bin/port-check`, `cd` dans
`~/opencode-server/workspace/port-minecolonies`, verrou `/home/zaccou/.port-build.lock`) : c'est lui qui a
été utilisé, il sérialise les compilations comme les autres.

Chronologie du point d'erreur signalé (`renames.rs:383:45`, `Option<&str>: Pattern`) : il venait d'un
instantané antérieur à ma correction. Le fichier courant ne fait plus `sites.contains(proof.to_26_3)` ;
il n'y a **qu'une** occurrence de `to_26_3` dans le fichier, ligne 369, et c'est la comparaison
`Option`/`Option` qui existait déjà. La preuve que le paquet de tests compile est le run ci-dessus.

---

## 1. La forme, avant et après

### Ce que le moteur lit

| Emplacement | 1.20.1 (ce que le module écrivait) | 26.3 (ce que le moteur lit) | Preuve |
| --- | --- | --- | --- |
| clé d'une façonnée | `{"item": "minecraft:x"}` | `"minecraft:x"` | `crates/horizon-port-pack/src/carry.rs:285-313`, `crates/horizon-mod-vocab/src/__private/ingredient_parser.rs:144-150` |
| clé, par tag | `{"tag": "minecraft:planks"}` | `"#minecraft:planks"` | idem |
| choix de deux | `[{"item": a}, {"item": b}]` | `["a", "b"]` | idem |
| `result` d'une façonnée | `{"item": "x"}` | `{"id": "x"}` | `crates/horizon-world/src/loot.rs:440-448` (`recipe_result_id`) |
| `count` | `{"count": 2, "item": …}` | `{"count": 2, "id": …}` | `crates/horizon-client/src/crafting.rs:81-84`, `loot.rs:440-448` |
| `ingredient` d'une cuisson | `{"item": "x"}` | `"x"` | `carry.rs:285-313` |
| `result` d'une cuisson | `"x"` | `"x"` (inchangé : une chaîne nue est une pile de 1) | `loot.rs:442-445` |

`recipe_result_id` le dit en une phrase : une chaîne, ou l'`id` d'un objet, et « None for … the `item` key
of older versions » (`loot.rs:443-444`).

### Exemple réel, recopié des deux côtés — `blockhutalchemist`

Généré **avant** (`src/generation/recipes.rs` d'alors, `input_json` et `shaped`) :

```json
"key": {"B": {"item": "minecraft:brewing_stand"}, "X": {"tag": "minecraft:planks"}}
"result": {"item": "minecolonies:blockhutalchemist"}
```

Livré — `data/minecolonies/recipe/blockhutalchemist.json`
(SHA-256 `d799ebe8e6b9fb50809705ea188a81ec05a0e55348b594fbeb2dd3b2d8098168`) :

```json
{
  "type": "minecraft:crafting_shaped",
  "category": "misc",
  "key": {
    "B": "minecraft:brewing_stand",
    "T": "structurize:sceptergold",
    "X": "#minecraft:planks"
  },
  "pattern": ["XTX", "XBX", "XXX"],
  "result": { "id": "minecolonies:blockhutalchemist" },
  "show_notification": true
}
```

Généré **maintenant** : identique à ce fichier, champ par champ (c'est ce que vérifie
`matches_delivered`, `src/generation/mod.rs:244-254`).

Autres formes confirmées sur le paquet, une par cas :

- `count` 2 et `id` : `blockhutminerstone.json` → `{"count": 2, "id": "minecolonies:blockhutminer"}`
  (`data/…/blockhutminerstone.json`, SHA-256 `123e89b4…9d1d9d`) ;
- le choix de deux, en tableau de chaînes : `blockhutfield.json` `"H": ["minecraft:hay_block", "minecraft:pumpkin"]`
  (SHA-256 `ffb22080…5498a2`) ;
- une clé de tag : `blockhutwarehouse.json` `"B": "#forge:chests"` (SHA-256 `0dbd1608…7f7d5d0`) ;
- une cuisson, ingrédient et résultat nus : `baked_bread.json`
  `"ingredient": "minecolonies:bread_dough", "result": "minecraft:bread"` (SHA-256 `2dc8707b…d207cdb`).

J'ai lu cinq fichiers de chaque type avant d'écrire : façonnées (`blockhutalchemist`,
`blockhutminerstone`, `blockhutfield`, `blockhutwarehouse`, `colonysign`), sans forme (`cheese_pizza`,
`cabochis`, `apple_pie`, `cheese_ravioli`, `baked_salmon`, `doublegrass`), `smelting` (`baked_bread`,
`baked_cake`, `baked_cookies`, `baked_manchet_bread`, `baked_muffin`, `baked_pumpkin_pie`,
`iron_nugget_from_iron_scimitar_smelting`), `smoking` (six), `campfire_cooking` (six), `blasting`
(`iron_nugget_from_iron_scimitar_blasting`). Répartition mesurée du paquet : 88 façonnées, 46 sans forme,
7 `smelting`, 6 `smoking`, 6 `campfire_cooking`, 1 `blasting` — 154 au total.

## 2. Ce qui a changé, avec les lignes

### `src/generation/recipes.rs`

| Ligne | Avant | Après |
| --- | --- | --- |
| `:184-188` (`shaped`) | `("item", s(&own(id)))` | `("id", s(&own(id)))`, et `("count", …)` avant `("id", …)` |
| `:214-220` (`input_json`) | `obj([("item", …)])` / `obj([("tag", …)])` / tableau d'objets | `s(id)` / `s("#tag")` / tableau de chaînes |
| `:395-414` (`cooking_recipes`) | `("ingredient", obj([("item", s(dough))]))` | `("ingredient", s(dough))` |
| doc `:15-34` | — | nouvelle section « The shape written here is 26.3's », avec le tableau ci-dessus et les deux `fichier:ligne` du moteur |

Le reste du module (tables `HUTS`, `VARIANTS`, les onze grilles spéciales, `DOUGHS`, `METHODS`,
`dough_base`, les identifiants) est inchangé : la forme était le seul défaut.

### `src/recipes_content/renames.rs`

| Ligne | Ce qui change |
| --- | --- |
| `:174-181` | nouveau `enum Use { Pending, Applied }` — une ligne dit si le paquet nomme encore l'ancien id |
| `:183-198` | `RecipeUse` gagne `pub state: Use` |
| `:200-228` | `RECIPE_USES` : `minecraft:grass` en `Pending` (2 références, 1 fichier), `minecraft:chain` en `Applied` (0 référence, 0 fichier, `sites` nomme `minecraft:iron_chain`) |
| `:251-260` | `MEASURED_RECIPES` : 623 références (au lieu de 603), 238 distincts (233), 82 `minecraft` (78), 145 `minecolonies` (144), 2 `structurize`, 9 tags, digest `0x8483_a9c4_98e6_295e` (au lieu de `0x4e95_79ee_aa55_4b84`) |
| `:289-328` | `collect_refs` réécrit : il lit les quatre emplacements 26.3 (`key.*`, `ingredients[]`, `ingredient`, `result` → `id` ou chaîne nue) et **pas** la forme 1.20.1 |
| doc `:29-53` | le paragraphe de mesure est réécrit avec les nouveaux nombres et explique les deux états |

### `src/recipes_content/mod.rs` et `MANQUANT.md`

`mod.rs:25-29` : « of the 233 distinct ids … **two** are 26.3-absent, in **six references over five
files** » devient « of the 238 distinct ids … **one** is 26.3-absent … and the other is already rewritten
by the converter ». `MANQUANT.md` §6 gagne la règle d'état (`Pending` / `Applied`) qui empêche de
supprimer un renommage pour faire passer la mesure.

## 3. Les tests

### Les six rouges de la mission

| Test | Ce qui le rendait rouge | Ce qui l'a corrigé |
| --- | --- | --- |
| `generation::recipes::tests::the_43_pattern_huts_and_their_four_variants_are_the_47_the_pack_delivers` | comparaison au livré | le générateur (`matches_delivered`) ; corps du test inchangé |
| `generation::recipes::tests::the_cooking_matrix_is_six_doughs_three_ways` | idem | idem ; corps inchangé |
| `generation::recipes::tests::the_delivered_baked_cake_is_the_one_file_that_says_blocks` | idem | idem ; corps inchangé |
| `generation::recipes::tests::the_eleven_specials_are_the_eleven_grids_of_their_own` | idem | idem ; corps inchangé |
| `recipes_content::renames::tests::only_the_two_tabulated_ids_are_missing_from_26_3_on_the_item_side` | `collect_refs` ne trouvait plus aucune référence (`item`/`tag` ont disparu des fichiers) → `absent = {}` | `collect_refs` réécrit ; attente re-dérivée (voir §4) ; **test renommé** `only_the_pending_row_is_missing_from_26_3_on_the_item_side` (`:521`) |
| `recipes_content::renames::tests::the_recipe_pack_re_derives_its_own_measurement` | constantes mesurées sur l'ancienne forme (`references left 0, right 603`) | constantes re-dérivées sur la forme livrée (`:251-260`), corps enrichi (`:467`) |

### Tests modifiés dans `recipes.rs` — aucun affaibli

| Test | Changement | Pourquoi ce n'est pas un affaiblissement |
| --- | --- | --- |
| `the_cheap_pattern_gives_two_and_the_others_give_one` (`:458`) | `stone["result"]["item"]` → `stone["result"]["id"]` | et une assertion **de plus** : `result.get("item").is_none()`, la clé que le moteur n'a jamais lue |
| `the_two_quarries_differ_in_exactly_one_key` (`:516`) | `key.D["item"]` → `key.D` | compare la valeur entière au lieu d'un champ : plus strict |
| `the_warehouse_is_the_one_hut_that_costs_a_tag` (`:666`) | `key.B["tag"] == "forge:chests"` → `key.B == "#forge:chests"` | compare la valeur entière, `#` compris — un tag écrit sans `#` ne résout rien |
| `the_scarecrow_is_the_one_grid_without_a_build_tool` (`:497`) | garde le compte de 2 et **ajoute** l'égalité exacte `["minecraft:hay_block", "minecraft:pumpkin"]` | une liste d'objets `{"item": …}` échoue désormais au lieu de passer |

Les huit autres tests de `generation::recipes` sont intacts, y compris ceux qui n'ont pas bougé et
comparent au livré (`every_hut_a_recipe_names_is_a_block_of_this_port_…`, `a_suffix_only_exists_when_java_gives_one`,
`the_cookie_is_the_one_row_divided_by_eight`, `a_furnace_smokes_in_a_third_of_the_time_and_a_campfire_twice_as_long`).

### Tests modifiés dans `renames.rs`

| Test | Changement |
| --- | --- |
| `the_table_here_is_the_compat_table_and_adds_no_row` (`:357`) | les deux anciennes assertions (`references >= files`, `files > 0`) deviennent un `match` sur l'état : `Pending` garde les deux, `Applied` exige `references == 0` **et** `files == 0` **et** que `sites` nomme le nom 26.3 de la ligne |
| `the_recipe_pack_re_derives_its_own_measurement` (`:467`) | nouveaux nombres ; la boucle sur `RECIPE_USES` vérifie en plus que le nom 26.3 d'une ligne appliquée est réellement dans le paquet (sinon « la ligne est périmée ») |
| `only_the_pending_row_is_missing_from_26_3_on_the_item_side` (`:521`, ancien nom `only_the_two_tabulated_ids_…`) | `absent` (ids `minecraft:` du paquet absents du registre 26.3) doit être **exactement** l'ensemble des lignes `Pending` ; et pour chaque ligne `Applied` : l'ancien id n'est pas revenu, le nom 26.3 est un item du registre |
| `no_file_of_the_pack_is_still_written_in_the_1_20_1_shape` (`:560`) | **test ajouté** : `result` = chaîne ou objet à `id`, jamais à `item` ; `key.*`, `ingredients[]` et `ingredient` = chaîne ou tableau de chaînes, jamais `{"item": …}` |

**Aucun test supprimé.** Les cinq autres tests de `renames.rs` (`a_block_and_an_item_share_the_rename…`,
`a_26_3_name_is_never_renamed_back…`, `an_exact_lookup_never_catches_a_neighbour`,
`a_mod_id_is_foreign_and_not_a_rename`, `the_item_export_of_the_pinned_client_confirms_both_targets`) et
les tests de `recipes_content::{plan, excluded, mod}` sont intacts.

## 4. Les deux ids, et pourquoi l'ancienne attente n'a plus de sens

L'ancien test comparait `absent` à **toutes** les lignes de `RECIPE_USES`, donc à
`{minecraft:chain, minecraft:grass}`. Mesure du 17/11/2026 sur le paquet, dans l'arbre de travail :

| id | état mesuré | preuve |
| --- | --- | --- |
| `minecraft:chain` | **renommé par le convertisseur** : il n'apparaît plus nulle part, les quatre fichiers de cotte de mailles nomment `minecraft:iron_chain` | `grep -rn minecraft:chain data/minecolonies/recipe/` → 0 ligne ; `data/…/chainmailhelmet.json` (SHA-256 `7b5b0e3c…5ce6aeb`) `"C": "minecraft:iron_chain"` ; `convertir_recettes.py:62` (`IDS_RENOMMES`) |
| `minecraft:grass` | **toujours là** : `doublegrass.json` l'écrit deux fois, et `minecraft:short_grass` n'apparaît dans aucun fichier | `grep -rn minecraft:grass` → `doublegrass.json:5` et `:6` ; `grep -rln short_grass` → 0 fichier ; `data/…/doublegrass.json`, SHA-256 `23b87ceda5a51c28b66bb1d123dd82f337e0a42d2b38d24d973b60e498fd9471` |

Donc **un seul** des deux ids a disparu du paquet, et c'est `minecraft:chain`. La ligne `grass` n'est pas
périmée : c'est un vrai défaut du paquet livré, pas une attente de test. Le registre d'items du client
épinglé le confirme (`registries.json`, SHA-256
`51f62d56f8bd0e9134ee88dd9226b64e9e56cf6a32377540d44291bf47ecdac6`, `["minecraft:item"]["entries"]`,
1 658 clés, digest `0x2f63516e0e392bd8`) : `minecraft:short_grass` et `minecraft:iron_chain` y sont,
`minecraft:grass` et `minecraft:chain` n'y sont pas. Conséquence concrète : `doublegrass.json` nomme un
item que 26.3 n'a pas, donc cette recette ne produit rien.

L'attente est donc re-dérivée ainsi, et elle mord encore dans les deux sens :

- `absent == {lignes Pending}` — un **nouvel** id 26.3-absent fait échouer le test, et un id `Pending`
  qui disparaîtrait du paquet sans passer `Applied` le fait échouer aussi ;
- pour chaque ligne `Applied`, l'ancien id ne doit pas revenir dans le paquet **et** son nom 26.3 doit
  être un item du registre — un renommage « nettoyé » de la table casse le test de mesure, pas l'inverse ;
- `no_file_of_the_pack_is_still_written_in_the_1_20_1_shape` interdit le retour de la forme 1.20.1, ce
  que l'ancienne attente ne voyait pas du tout.

## 5. La mesure re-dérivée colle-t-elle au paquet ?

Oui, deux fois, indépendamment :

1. **Côté Rust** — `the_recipe_pack_re_derives_its_own_measurement` (`renames.rs:467`) relit les 154
   fichiers et compare aux constantes : passé (VERT). Il vérifie `files`, `references`, `distinct`,
   le digest FNV-1a 64 et les quatre comptes de namespace, plus la somme des quatre = `distinct`.
2. **Côté Python, hors du crate** — même marche sur les mêmes fichiers :

```
files 154  refs 623  distinct 238
digest 0x8483a9c498e6295e          (attendu 0x8483a9c498e6295e)
minecraft 82  minecolonies 145  structurize 2  tags 9   (somme 238)
absent du registre 26.3 = {'minecraft:grass'}   ← exactement les lignes Pending
minecraft:iron_chain présent, 4 références
```

Et `python3 verifier_recettes.py` rend « 154 recettes lues, 0 problème(s) ».

## 6. Ce qui resterait en 1.20.1 s'il en reste

- **Forme** : rien. Les 154 fichiers livrés sont en 26.3 (test ajouté `:560`), et les 76 fichiers générés
  le sont aussi (comparaison au livré sur 75 fichiers + `baked_cake`, cf. ci-dessous).
- **Un identifiant**, pas une forme : `minecraft:grass` dans `data/minecolonies/recipe/doublegrass.json:5-6`.
  Le corriger est un travail de **convertisseur**, pas de ce module : `convertir_recettes.py:62`
  (`IDS_RENOMMES`) ne contient que `minecraft:chain`. Il faudrait y ajouter
  `"minecraft:grass": "minecraft:short_grass"` puis relancer la conversion (les deux entrées
  `ingredients[]` deviennent `"minecraft:short_grass"`). Je ne l'ai pas fait : `data/` est en lecture
  seule pour cette session, et le fichier appartient à la session qui a lancé la conversion.
  Question de contenu que je ne tranche pas : deux brins d'herbe courte donnent-ils toujours
  `minecraft:tall_grass` en 26.3 ? C'est au convertisseur (ou à la source Java) de le dire.
- **Quatre fichiers hors paquet** : `recettes-custom/{compostables,compostables_poor,compostables_rich,soy_milk}.json`
  utilisent les sérialiseurs maison `minecolonies:composting` / `minecolonies:zero_waste` et le schéma
  d'`input` de ces types (`{"tag": …}`, `{"type": …}`). Ce n'est pas la forme 1.20.1 d'un ingrédient
  vanilla : ce sont des fixtures parquées par conception (`recettes-custom/README.md`), hors des 154.
  Je ne les ai pas touchées.
- **L'exception connue, inchangée** : `baked_cake.json` dit `"category": "blocks"` là où Java passe
  `RecipeCategory.FOOD` aux trois recettes du gâteau. C'est le seul fichier sur 154 où le généré diffère
  du livré, et le test le nomme au lieu de le reproduire (`recipes.rs:546-583`). Le générateur écrit
  `food`, comme avant : rien à changer, mais c'est un écart réel entre le paquet livré et le code Java.

## 7. Une ligne à changer dans `src/generation/mod.rs` ?

**Aucune.** `matches_delivered` (`mod.rs:244-254`) compare deux valeurs JSON parsées ; il n'a aucune
connaissance de la forme et n'a donc pas eu à bouger. Les deux autres endroits de ce fichier qui parlent
de recettes restent exacts : `mod.rs:46` (`recipe/` — 76 émis, 154 livrés) et `mod.rs:389`
(`pack.under("minecolonies/recipe/").len() == 76`). Le test `the_build_writes_the_287_files_the_module_doc_counts`
passe toujours : le nombre de fichiers écrits n'a pas changé, seule leur forme.

## 8. Ce que je n'ai pas pu vérifier

- **Le chargement réel par le jeu.** Aucun lanceur ici : je n'ai pas fait tourner
  `Recipes::from_resolved` sur les 154 fichiers. Ce qui est prouvé, c'est la forme face aux lecteurs cités
  (`loot.rs:440-448`, `carry.rs:285-313`, `ingredient_parser.rs:144-150`) et l'égalité avec le paquet livré.
- **Les 78 recettes que ce module n'écrit pas** (contenu : `buildOtherBlocks` / `buildOtherItems`). Elles
  ne sont pas régénérées ; je ne les ai vérifiées que par `verifier_recettes.py` (forme 26.3, types connus),
  pas contre la source Java, ligne à ligne.
- **La présence des items de `structurize`** (`structurize:sceptergold`, 71 références dans le paquet) :
  ce sont des ids de mod, absents du registre vanilla par construction ; je n'ai pas vérifié qu'un mod les
  fournit à l'exécution.
- **Le `count` 1 explicite** : le paquet n'écrit jamais `"count": 1` (omis), et le générateur non plus ;
  je n'ai pas testé le cas d'un fichier qui l'écrirait, le moteur l'acceptant (`crafting.rs:81-84` :
  absent = 1, présent dans `1..=99`).
- **La plateforme de test des deux tests qui lisent le registre** : ils sautent sans l'export. Ici il est
  présent sur l'hôte (`/home/zaccou/horizon-modapi/.local/horizon-client/26.3/registries.json`, 536 272
  octets, SHA-256 `51f62d56…ecdac6`, identique à celui que j'ai mesuré), donc ils ont asserté — mais un
  run sur une autre machine rendrait un vert qui ne prouve rien.

## 9. Reproductibilité

```
sha256sum src/generation/recipes.rs                     3eca0c4f4f51663e715f92e382a94b258f7b0f222730a400aa89149f269f3fd5
sha256sum src/recipes_content/renames.rs                c042b5f67a53aef7b403c47ca8e85245b14fbacb1c8b4ff0cadd6c577f3dcc1c
sha256sum src/recipes_content/mod.rs                    70b3f117df26cf2eeb148be464f09380d3d87584c461d91b6ef0037c7d1cc260
sha256sum data/minecolonies/recipe/doublegrass.json     23b87ceda5a51c28b66bb1d123dd82f337e0a42d2b38d24d973b60e498fd9471
sha256sum .local/horizon-client/26.3/registries.json    51f62d56f8bd0e9134ee88dd9226b64e9e56cf6a32377540d44291bf47ecdac6
```

Le `registries.json` ci-dessus est celui de `/workspace/horizon` (= `/home/zaccou/horizon-modapi` sur
l'hôte), le même fichier des deux côtés.
