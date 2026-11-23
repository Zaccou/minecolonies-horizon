# LOOT_CONVERSION — les 146 tables de butin et `src/generation/loot.rs` à la forme 26.3

Brief : `LOOT_FORMAT.md` (même dossier, 17:51). Ce rapport ne mesure que ce que **cette session** a fait :
la réécriture des 146 fichiers de `data/minecolonies/loot_table/**` et du générateur
`src/generation/loot.rs`.

> **Forme de référence, recopiée de `LOOT_FORMAT.md` §1 (conclusion)** : la forme attendue par le moteur
> est `condition` (**singulier**), `type` (sorte de condition), `modifier` (fonctions), `type` (sorte de
> fonction), `value` (cible d'une table imbriquée). Preuves : `crates/horizon-port-pack/src/carry.rs:472-487`
> et `:580-591` (le convertisseur du moteur lui-même) et le gabarit
> `crates/cargo-horizon-mod/template/content/loot.json:5`.

Racine des citations : `/workspace/port-minecolonies` (conteneur) pour le port, `/workspace/horizon`
pour le moteur (le fork que `horizon-mod.toml` épingle : `db7638b30c…`).

**État : terminé côté contenu et côté générateur.** Aucune compilation n'a été lancée (voir §6).

---

## 1. Ce qui a été changé — et rien d'autre

Cinq transformations, celles du brief :

| # | Transformation | Objets | Fichiers |
| --- | --- | --- | --- |
| 1 | `"conditions": [c]` → `"condition": c` | **87** listes | **84** |
| 2 | `"condition": "<sorte>"` → `"type": "<sorte>"` | **89** | **84** |
| 3 | `"functions": […]` → `"modifier": […]` | **452** listes | **81** |
| 4 | `"function": "<sorte>"` → `"type": "<sorte>"` | **456** | **81** |
| 5 | entrée `minecraft:loot_table` : `"name"` → `"value"` | **6** | **4** |

- **98 fichiers réécrits, 48 laissés identiques octet pour octet** (SHA-256 comparé, §2.4).
- Les 87 listes de conditions tiennent **toutes en un élément** (mesuré : `len == 1` 87 fois), donc aucune
  `minecraft:all_of` n'a été créée : les 87 objets sont l'élément lui-même, remonté d'un cran. Le chemin
  `all_of` existe quand même dans le générateur (`loot.rs:170`, `:411`) pour le cas futur.
- Rien d'autre n'a bougé : aucune valeur, aucun `weight`, aucun `quality`, aucun `rolls` / `bonus_rolls`,
  aucun `count`, aucun `name` d'objet, et l'ordre des pools et des entrées est conservé. Preuve
  indépendante en §2.5 (comparaison canonique avant/après sur les 146 fichiers, 0 écart).

Le script de conversion (exécuté, reproductible) est en annexe A. Il écrit le style exact des fichiers
existants (indentation 2, clés triées avec `type` en tête, pas de saut de ligne final), d'où les 48 fichiers
intacts.

## 2. Preuves demandées par le brief

### 2.1 Les deux greps à zéro

```
$ grep -ro '"conditions"' data/minecolonies/loot_table | wc -l
0
$ grep -ro '"functions"'  data/minecolonies/loot_table | wc -l
0
```

Contrôles supplémentaires du même ordre : `"function":` → **0** ; `"condition": "` (sorte sous la clé
singulière) → **0** ; `"modifier"` → **452** ; `"condition": {` (objet) → **87** ; `"value":` → **6**.

### 2.2 Conditions typées : 87 — fonctions typées : 456

Compte avant / après, mesuré par parcours JSON (pas par grep) :

| Mesure | Avant | Après |
| --- | --- | --- |
| listes `conditions` (et leurs éléments) | 87 | **0** |
| objets de condition sous la clé singulière `condition` | 0 | **87** |
| objets de condition portant `type` | **0** | **87** (89 sorts une fois comptés les 2 termes de l'`any_of`, qui portent `type` eux aussi) |
| objets `"condition": "<sorte>"` | 89 | **0** |
| listes `functions` | 452 | **0** |
| objets de fonction portant `type` | **0** | **456** |
| entrées `minecraft:loot_table` avec `name` | 6 | **0** |
| entrées `minecraft:loot_table` avec `value` | 0 | **6** |

Les 87 conditions se répartissent exactement comme `LOOT_FORMAT.md` §2 l'avait compté : 65 sur une **pool**,
22 sur une **entrée**, 0 sur une fonction. Les 456 fonctions : `set_nbt` 310, `set_count` 74, `copy_name` 53,
`apply_bonus` 15, `set_name` 2, `looting_enchant` 2. Les 2 conditions de mod (`minecolonies:entity_in_biome_tag`,
`minecolonies:research_unlocked`) sont les deux termes de l'`any_of` de `fisherman.json`, et portent `type`
comme les autres.

### 2.3 Les 146 fichiers se relisent

```
$ python3 -c "import json,glob;[json.load(open(f)) for f in glob.glob('data/minecolonies/loot_table/**/*.json',recursive=True)]"
$ echo $?
0
```

146 fichiers lus, 0 illisible. Contrôle de forme complémentaire : toutes les clés présentes dans l'arbre
sont celles qu'un fichier 26.3 peut porter (aucune `conditions`, `functions`, `function`, et aucun `name`
à côté d'un `value`).

### 2.4 Les 48 fichiers hors sujet n'ont pas bougé d'un octet

SHA-256 avant (capturé avant la conversion) contre SHA-256 après, sur les 146 fichiers :

```
identical bytes: 48   rewritten: 98
```

### 2.5 Équivalence sémantique des 146 (0 écart)

Une comparaison qui ramène les deux écritures à une forme canonique (mêmes kinds de condition et de
fonction, mêmes payloads, mêmes pools dans le même ordre, mêmes entrées dans le même ordre, `name`/`value`
ramenés au même champ) donne **0 écart sur 146 fichiers**. C'est la preuve que les cinq renommages ne
touchent à rien d'autre :

```
files compared: 146  semantic mismatches: 0
```

### 2.6 Contrôle indépendant : `verifier.py` sur l'ancien arbre et sur le nouveau

`verifier.py --root <arbre>` vérifie une arborescence ; je l'ai pointé sur une copie reconstituée à
l'ancienne forme (146 tables réécrites depuis les octets d'avant, registres et tags actuels) puis sur le
port réel. Il ne teste pas la même chose que `matches_delivered`, mais il compte les formes fautives :

| Erreur signalée | Ancien arbre | Port actuel |
| --- | --- | --- |
| « la fonction porte la clé `function` » | **456** | **0** |
| « la condition porte la clé `condition` » | **87** | **0** |
| « entrée `minecraft:loot_table` sans `value` » | **6** | **0** |

Soit **549 erreurs de forme disparues**, et 0 nouvelle. Le reste des erreurs de `verifier.py` sur le port
(26 lignes de butin : 23 objets non déclarés + 3 tables de tombe/contrôleur) est antérieur et sans rapport
avec la forme ; les 98 erreurs de tags appartiennent à une autre session (`data/minecolonies/tags/**`).

## 3. Trois tables tirées au hasard, avant/après
Tirage reproductible : `random.Random(20261117).sample(fichiers, 3)` sur les 146 chemins triés. Les trois
sont des tables de blocs (le hasard fait ça) ; j'ajoute en §3.5 deux tables qui portent les cas les plus
riches, clairement hors tirage.

### 3.1 `data/minecolonies/loot_table/blocks/blockhutmysticalsite.json`

SHA-256 : avant `b0acc68c83ca1c925f8928bef89d1414ff4685fdb0f592413c3fa56571cb9272`,
après `df3f57c590d6e10c4b15a336e58310a652a2371e72918434e40d77cca829c8d5`.

```diff
@@ -4,15 +4,13 @@
     {
       "bonus_rolls": 0.0,
-      "conditions": [
-        {
-          "condition": "minecraft:survives_explosion"
-        }
-      ],
+      "condition": {
+        "type": "minecraft:survives_explosion"
+      },
       "entries": [
         {
           "type": "minecraft:item",
-          "functions": [
+          "modifier": [
             {
-              "function": "minecraft:copy_name",
+              "type": "minecraft:copy_name",
               "source": "block_entity"
             }
```

### 3.2 `data/minecolonies/loot_table/blocks/blockhutbarracks.json`

SHA-256 : avant `7d6b9d85746caea2ad2b15e7d70f527a15d7869269a58c34f8a18742bb8e2959`,
après `3037ed494327c227d2fd7a163d3de2c88da4a7bd29723707ab70d0e95a372954`.

Diff **identique** à celui de §3.1 (même hutte, même `copy_name`) : les deux tables sont la même règle de
`saveBlock` sur deux blocs différents.

### 3.3 `data/minecolonies/loot_table/blocks/butternut_squash.json`

SHA-256 : avant `01048f464b529d79f5735efe8d13cf9dcb5cadcf0b1b6600df4259191e5b7100`,
après `f43187b77f09171dd38fe6c47b74c4a9cec98edb9f6222c10533b03d4dd846b9`.

```diff
@@ -10,18 +10,16 @@
             {
               "type": "minecraft:item",
-              "conditions": [
+              "condition": {
+                "type": "minecraft:block_state_property",
+                "block": "minecolonies:butternut_squash",
+                "properties": {
+                  "age": "6"
+                }
+              },
+              "modifier": [
                 {
-                  "block": "minecolonies:butternut_squash",
-                  "condition": "minecraft:block_state_property",
-                  "properties": {
-                    "age": "6"
-                  }
-                }
-              ],
-              "functions": [
-                {
+                  "type": "minecraft:apply_bonus",
                   "enchantment": "minecraft:fortune",
                   "formula": "minecraft:binomial_with_bonus_count",
-                  "function": "minecraft:apply_bonus",
                   "parameters": {
                     "extra": 3,
```

Les valeurs (`age: "6"`, `extra: 3`, `probability`) sont inchangées ; seule la place des clés bouge.

### 3.4 Pools, entrées et comptes : identiques (les trois tables)

Relevé structurel calculé sur l'ancien et sur le nouveau contenu — mêmes lignes des deux côtés :

```
blockhutmysticalsite : pool0 rolls=1.0 bonus=0.0 | entry minecraft:item name=minecolonies:blockhutmysticalsite
blockhutbarracks     : pool0 rolls=1.0 bonus=0.0 | entry minecraft:item name=minecolonies:blockhutbarracks
butternut_squash     : pool0 rolls=1.0 bonus=0.0 | child item minecolonies:butternut_squash | child item minecolonies:butternut_squash
```

### 3.5 Hors tirage — les deux cas que le hasard n'a pas donnés

`chests/supplycamp.json` (SHA-256 avant
`90bad367b1c704ed208dee0b03d5fd6c0f2b6a57be372cb1330100193ba61606`, après
`ac94420b8ca934aaa7d180c4ce380cd354cddbd747960aec4282a3af9e5a367f`) : les deux entrées gardent
`random_chance 0.01` et `0.1`, `set_count` garde `count: 4.0`, et `set_nbt` / `set_name` suivent.
Seules les clés changent (`conditions`→`condition`, `condition`→`type`, `functions`→`modifier`,
`function`→`type`).

`fisherman.json` (SHA-256 avant `279822fe0d39201c689bd4aca44146c52c426a7ddef3ea8092ed2e038d7c2467`,
après `e60975b9b2a854f80e67465c4d743532c12b72c2ae25b82d2a738ce7b2e0a5e0`) : les trois entrées
`minecraft:loot_table` passent de `"name": "minecolonies:fisherman/junk"` à
`"value": "minecolonies:fisherman/junk"`, et l'`any_of` de l'entrée `treasure` devient
`"condition": {"type": "minecraft:any_of", "terms": [{"type": "minecolonies:entity_in_biome_tag", …},
{"type": "minecolonies:research_unlocked", …}]}` — les deux termes portent `type`, plus `condition`.

## 4. `src/generation/loot.rs`

### 4.1 Ce que le générateur écrit maintenant

| Ancre (ancienne) | Avant | Après | Nouvelle ligne |
| --- | --- | --- | --- |
| `Pool::json` | `("conditions", arr(…))` | `("condition", one_condition(…))` | `:157-159` |
| `Pool::json` | `("functions", arr(…))` | `("modifier", arr(…))` | `:161-163` |
| `table_ref` | `("name", s(name))` | `("value", s(name))` | `:233` |
| `when` (entrée) | `push(entry, "conditions", c)` | `set(entry, "condition", c)` + `all_of` si une deuxième | `:260-267` |
| `apply` (entrée) | `push(entry, "functions", f)` | `push(entry, "modifier", f)` | `:271` |
| `counted` / `set_count` | `("function", …)` | `("type", …)` | `:281` |
| `counted` / `looting_enchant` | `("function", …)` | `("type", …)` | `:297` |
| `survives_explosion` | `("condition", …)` | `("type", …)` | `:315` |
| `silk_touch` (`match_tool`) | `("condition", …)` | `("type", …)` | `:321` |
| `age_six` | `("condition", …)` | `("type", …)` | `:338` |
| `fortune_binomial` | `("function", …)` | `("type", …)` | `:347` |
| `random_chance` | `("condition", …)` | `("type", …)` | `:360` |
| `copy_name` | `("function", …)` | `("type", …)` | `:372` |
| `set_nbt` | `("function", …)` | `("type", …)` | `:382` |
| `set_name` | `("function", …)` | `("type", …)` | `:390` |
| `fisherman_tables` / `any_of` | `("condition", …)` ×3 | `("type", …)` ×3 | `:622`, `:628`, `:632` |
| `vanilla_banner_tables` / `copy_nbt` | `("function", …)` | `("type", …)` | `:1199` |

Deux ajouts, tous les deux nécessaires à la forme et absents avant :

- `fn one_condition(list: &[Json]) -> Option<Json>` (`:170`) : rien si la liste est vide, l'élément s'il y
  en a un, `minecraft:all_of` au-delà — le comportement de `carry.rs:472-479` ;
- `pub fn all_of(terms: Vec<Json>) -> Json` (`:411`) : `{"type": "minecraft:all_of", "terms": […]}`.

`Pool` garde ses champs Rust `conditions` / `functions` (aucun appelant ne change) ; seuls les noms JSON
changent, et les deux champs sont maintenant documentés comme tels (`:89-92`). Un paragraphe de la doc de
module décrit l'écriture 26.3 et renvoie aux preuves du moteur.

### 4.2 Assertions de tests réécrites

Elles codaient la forme 1.20.1 ; les voici réalignées, sur des données qui ont changé de forme (le test
n'est pas assoupli, il vise les mêmes valeurs sous les nouvelles clés) :

| Ligne avant | Ligne après | Avant | Après |
| --- | --- | --- | --- |
| `:1212` | `:1267` | `…["children"][0]["functions"][0]` | `…["children"][0]["modifier"][0]` |
| `:1250` | `:1305` | `…["functions"][0]["count"]` | `…["modifier"][0]["count"]` |
| `:1418` | `:1473` | `…["functions"][0]["tag"]` | `…["modifier"][0]["tag"]` |
| `:1449` | `:1504` | `pool["conditions"][0]["condition"]` | `pool["condition"]["type"]` |
| `:1450` | `:1505` | `pool["functions"][1]["function"]` | `pool["modifier"][1]["type"]` |
| `:1452` | `:1507` | `pool["functions"][1]["ops"][0]["target"]` | `pool["modifier"][1]["ops"][0]["target"]` |

Aucun autre test ne dépend de la forme : les autres `matches_delivered` comparent l'arbre JSON, et
`matches_delivered` lui-même n'a pas bougé (`src/generation/mod.rs:244-254`) — il compare des valeurs
`Json`, donc l'ordre des clés lui est indifférent (c'est pour ça que les fichiers livrés, triés, et le
générateur, non trié, se comparaient déjà).

Le helper `collect_unknown` (test « chaque objet nommé est un objet que le port déclare ») a son
commentaire réaligné : une table imbriquée porte sa cible dans `value`, donc elle n'entre plus dans le
filtre `name` de toute façon ; la garde `type == minecraft:loot_table` reste pour une table écrite à
l'ancienne.

### 4.3 `src/generation/mod.rs` : aucun changement nécessaire

Mesuré : `mod.rs` ne cite ni `conditions` ni `functions` (grep : 0 occurrence). Ses comptes
(`pack.under("minecolonies/loot_table/")` = 141, `minecraft/loot_table/` = 32) portent sur des **chemins**,
pas sur la forme. Le désaccord 141 générées / 146 livrées est antérieur à cette session et ne change pas :
les 5 manquantes sont les tables d'enchanter, refusées par nom (`loot.rs:1150-1156`,
`Refusal::HandWritten { files: 5 }`).

## 5. Ce que cette conversion ne répare pas (mesuré, hors périmètre)

Le brief le demande explicitement : ces fonctions restent des **no-ops**, et ce n'est pas un oubli de ma
part. Vérifié par grep dans le moteur du fork (`/workspace/horizon`) :

| Fonction | Tables | Sorte | Pourquoi elle ne fait rien |
| --- | --- | --- | --- |
| `minecraft:set_nbt` | 310 fonctions, 12 fichiers | `set_nbt` | **aucun bras** dans `items.rs` (le `match` commence `:2362`) ni dans `horizon-world/src/loot.rs` (`:1477`) ; `grep set_nbt` → 0 occurrence dans les deux fichiers |
| `minecraft:copy_name` | 53 fonctions, 53 fichiers | `copy_name` | idem : 0 occurrence. Le nom de la hutte n'est pas recopié au ramassage |
| `minecraft:looting_enchant` | 2 fonctions, `entities/pharao.json` | `looting_enchant` | idem : 0 occurrence. Le moteur ne connaît que `minecraft:enchanted_count_increase` (`items.rs:2436`, `loot.rs:1685`) |

Le `match` des fonctions se termine par `_ => {}` : une sorte inconnue est traversée **sans effet et sans
message**, donc la conversion ne casse rien, elle rend juste la sorte lisible.

Deux autres défauts mesurés, laissés tels quels parce qu'ils changeraient une **valeur** — ce que le brief
interdit :

1. **`minecraft:match_tool` de `blocks/composted_dirt.json`** (1 condition) : le moteur lit
   `predicate.items` et `predicate.predicates.minecraft:enchantments` (`items.rs:2090-2124`), le port écrit
   `predicate.enchantments` (une liste). Avec `items` et `predicates` absents, `items_ok` vaut
   `self.held.is_some()`, `enchants_ok` et `custom_ok` valent vrai : la condition est « je tiens un objet »,
   pas « j'ai Toucher de soie ». `LOOT_FORMAT.md` §4 règle 6 propose de la remplacer par
   `minecraft:tool/can_silk_touch` (`items.rs:2062`) : **non appliqué ici**, c'est une réécriture de valeur
   et le brief n'en liste que cinq. À décider avec le générateur dans le même mouvement.
2. **Les 2 conditions de mod** (`minecolonies:entity_in_biome_tag`, `minecolonies:research_unlocked`,
   `fisherman.json`) : aucun écouteur `LootCondition` dans le port, donc elles vaudront faux
   (`items.rs:2162-2169`). Il faut un hook natif, pas du contenu.

Enfin, **`verifier.py` a un angle mort mesuré** : il ne contrôle que les clés `conditions` / `functions`
(`verifier.py:255-269`, `:329-330`, `:403-404`) et n'inspecte **jamais** `modifier`. Avant la conversion il
signalait les 456 fonctions (« la fonction porte la clé `function` ») ; après, il n'en contrôle plus
**aucune** : il ne râle pas et ne valide pas faux, il ne regarde plus (mesure en §2.6). Il est déjà bon sur
`condition` singulier (`:320-321`, `:394-395`) et sur `value` (`:309-319`). `verifier.py` n'est pas dans mes
fichiers : à réaligner sur `modifier`.

## 6. Ce que je n'ai pas pu vérifier

- **Aucune compilation, aucun test lancé.** Le brief l'interdit et le conteneur n'a pas de toolchain Rust.
  Donc : `matches_delivered` **n'a pas été exécuté** par moi. Ce que j'ai fait à la place : (a) prouver que
  les données livrées sont sémantiquement identiques avant/après (§2.5), (b) réaligner le générateur sur
  exactement les cinq mêmes renommages, aux mêmes endroits, (c) vérifier que chaque objet écrit par le
  générateur porte **le même jeu de clés** que son homologue livré (`one_condition` produit l'élément
  unique, `modifier` remplace `functions` partout, `value` remplace `name` dans `table_ref`). Si le
  générateur était vert avant, il doit l'être après ; c'est l'orchestrateur qui tranche.
- **Rien de prouvé en jeu.** Les dégâts décrits dans `LOOT_FORMAT.md` §3 ne sont pas des observations de
  casse de bloc : je les ai relus dans le code (`items.rs:2054`, `:2170`, `:2173-2184`, `:2318`,
  `loot.rs:2031`, `:2084`, `:2154`) sans exécuter le jeu.
- **Le build exact chargé par le `.hmod`** : `horizon-mod.toml` épingle `db7638b30c…` ; je n'ai pas
  vérifié que le binaire de test du port embarque ce commit. La logique est la même dans `horizon-se`.
- **Le sort de `copy_nbt`** (32 tables de bannière générées, non livrées) : même famille que `copy_name`,
  aucun bras dans le moteur (`items.rs:2362` +), et hors des 146 fichiers : `data/minecraft/` ne contient que
  `tags/` (7 fichiers), aucune table. Non traité.

## 7. Annexe A — le script exécuté

Lancé depuis la racine du port. `--write` a été utilisé une fois, après un passage à blanc
(`files: 98 unchanged: 48 dry-run`, chiffres identiques à l'écriture). Il n'est **pas** dans le dépôt
(mes fichiers autorisés sont `data/minecolonies/loot_table/**`, `src/generation/loot.rs` et ce rapport) :
il est reproduit ici pour que la conversion reste rejouable.

```python
#!/usr/bin/env python3
"""Réécrit les tables de butin du port dans la forme que lit Horizon 26.3.

    python3 loot_convert.py           # compte seulement
    python3 loot_convert.py --write   # applique

Cinq transformations seulement (le brief en fixe la liste) :
  1. "conditions": [c]      -> "condition": c     (all_of si plusieurs)
  2. "condition": "<sorte>" -> "type": "<sorte>"
  3. "functions": [...]     -> "modifier": [...]
  4. "function": "<sorte>"  -> "type": "<sorte>"
  5. entrée loot_table : "name" -> "value"

Rien d'autre : aucune valeur, aucun compte, aucun ordre de pool.
"""
import glob
import json
import sys

stats = {
    "condition_lists": 0,
    "condition_kind": 0,
    "function_lists": 0,
    "function_kind": 0,
    "nested_value": 0,
}


def key_order(d):
    keys = sorted(d)
    if "type" in d:  # le style des fichiers : `type` en tête
        keys.remove("type")
        keys.insert(0, "type")
    return keys


def dump(v, depth=0):
    pad = "  " * depth
    if isinstance(v, dict):
        if not v:
            return "{}"
        body = ",\n".join(
            f'{pad}  {json.dumps(k)}: {dump(v[k], depth + 1)}' for k in key_order(v)
        )
        return "{\n" + body + "\n" + pad + "}"
    if isinstance(v, list):
        if not v:
            return "[]"
        return (
            "[\n"
            + ",\n".join(f"{pad}  {dump(x, depth + 1)}" for x in v)
            + "\n"
            + pad
            + "]"
        )
    return json.dumps(v, ensure_ascii=False)


def rewrite(v):
    if isinstance(v, list):
        return [rewrite(x) for x in v]
    if not isinstance(v, dict):
        return v

    # 5. d'abord la table imbriquée : elle porte `type` et `name` ensemble.
    if v.get("type") == "minecraft:loot_table" and "name" in v:
        v["value"] = v.pop("name")
        stats["nested_value"] += 1

    # 1. la liste `conditions` (toutes à un élément) devient l'objet `condition`.
    if isinstance(v.get("conditions"), list):
        conds = v.pop("conditions")
        v["condition"] = (
            conds[0]
            if len(conds) == 1
            else {"type": "minecraft:all_of", "terms": conds}
        )
        stats["condition_lists"] += 1

    # 2. sorte de condition : "condition": id -> "type": id
    if isinstance(v.get("condition"), str) and "type" not in v:
        v["type"] = v.pop("condition")
        stats["condition_kind"] += 1

    # 3. la liste `functions` devient `modifier`.
    if isinstance(v.get("functions"), list):
        v["modifier"] = v.pop("functions")
        stats["function_lists"] += 1

    # 4. sorte de fonction : "function": id -> "type": id
    if isinstance(v.get("function"), str) and "type" not in v:
        v["type"] = v.pop("function")
        stats["function_kind"] += 1

    return {k: rewrite(x) for k, x in v.items()}


write = "--write" in sys.argv
changed = 0
unchanged = 0
for path in sorted(glob.glob("data/minecolonies/loot_table/**/*.json", recursive=True)):
    raw = open(path, encoding="utf-8").read()
    text = dump(rewrite(json.loads(raw)))
    if text != raw:
        changed += 1
        if write:
            open(path, "w", encoding="utf-8").write(text)
    else:
        unchanged += 1
print(stats, "files:", changed, "unchanged:", unchanged, "written" if write else "dry-run")
```

Sortie obtenue :

```
{'condition_lists': 87, 'condition_kind': 89, 'function_lists': 452, 'function_kind': 456,
 'nested_value': 6} files: 98 unchanged: 48 written
```

À comparer au script de `LOOT_FORMAT.md` §4 : le mien omet volontairement sa **règle 6**
(`match_tool` → `minecraft:tool/can_silk_touch`), qui est un changement de valeur — voir §5.1. C'est la
seule différence, et c'est pour ça que sa sortie annonce `silk_touch: 1` et pas la mienne.

## 8. Annexe B — la vérification de non-régression sémantique

Exécutée avant/après sur les 146 fichiers, elle ramène les deux écritures à une forme neutre puis compare.
`0` écart. Critères comparés : kinds et payloads de condition (y compris les `terms` d'un `any_of`),
kinds et payloads de fonction, ordre des pools, ordre des entrées, `rolls`, `bonus_rolls`, `weights`,
`quality`, `count`, `name` d'objet, et `name`/`value` d'une entrée `loot_table`.

```python
def split_cond(o):   # (kind, payload), les deux écritures ramenées au même kind
    d = dict(o)
    kind = d.pop("type", None)
    if kind is None: kind = d.pop("condition", None)
    if "terms" in d:
        d["terms"] = [split_cond(t) for t in d.pop("terms")]
    else:
        d = {k: canon(v) for k, v in d.items()}
    return [kind, d]

def split_fn(f):
    d = dict(f)
    kind = d.pop("type", None)
    if kind is None: kind = d.pop("function", None)
    return [kind, {k: canon(v) for k, v in d.items()}]

def canon(v):
    if isinstance(v, list): return [canon(x) for x in v]
    if not isinstance(v, dict): return v
    conds = []
    if isinstance(v.get("conditions"), list):
        conds = [split_cond(c) for c in v["conditions"]]
    elif isinstance(v.get("condition"), dict):
        conds = [split_cond(v["condition"])]
    funcs = None
    if isinstance(v.get("functions"), list): funcs = [split_fn(f) for f in v["functions"]]
    elif isinstance(v.get("modifier"), list): funcs = [split_fn(f) for f in v["modifier"]]
    out = {}
    for k, x in v.items():
        if k in ("conditions", "condition", "functions", "modifier"): continue
        if k == "name" and v.get("type") == "minecraft:loot_table":
            out["value"] = canon(x); continue
        out[k] = canon(x)
    if conds: out["[...conditions]"] = conds
    if funcs is not None: out["[...functions]"] = funcs
    return out
```
