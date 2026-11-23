# AUDIT_BUTIN — les 146 tables de butin contre le dump datagen Java

Tranche : `data/minecolonies/loot_table/**` (146 fichiers) contre
`minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/loot_tables/**` (146 fichiers).
Mesures faites le 18/11/2026 sur l'état **commité** du contenu. **Lecture seule** de ma part : aucun
`cargo`, aucun build, aucun `git add`/`commit`, aucun fichier de contenu écrit. Outils exécutés :
`find`, `sha256sum`, `python3` (lecture + rejeu du convertisseur du moteur, en mémoire).

Pendant l'audit, **une autre session a appliqué le correctif du §4** — `data/…/blocks/composted_dirt.json`
et `src/generation/loot.rs` portent tous deux l'horodatage 12:03:19. Ce n'est pas moi : le dépôt a donc
aujourd'hui **un** fichier de contenu différent de `HEAD`, et c'est celui-là. La mesure est donc donnée
dans les deux états : **146/146** sémantiquement égaux sur l'état commité (ce qui juge la conversion),
**145/146** sur l'arbre courant, le seul écart restant étant précisément le correctif voulu du §4 — le
script de l'annexe B le nomme et sort `1`, c'est son comportement normal.

**Réponse en une phrase : 0 fichier manquant, 0 surnuméraire, 48 identiques octet pour octet, et les 98
autres ne diffèrent que par les 5 transformations de forme que le moteur exige — après rejeu du
convertisseur du moteur sur le dump, les 146 sont sémantiquement égaux, valeur par valeur et type de
nombre par type de nombre. Un seul fichier a un vrai défaut : `blocks/composted_dirt.json`, dont la
condition « silk touch » est dans la forme 1.20 que le moteur ne lit pas.**

---

## 0. Trois prémisses du brief qui sont fausses sur ce dépôt

### 0.1 Le dossier du port ne s'appelle pas `loot_tables`

```
$ find data/minecolonies/loot_tables -name "*.json" | wc -l
find: data/minecolonies/loot_tables: No such file or directory
```

Le compte demandé au point 1 est donc **0 d'un côté et 146 de l'autre**, ce qui ne veut pas dire qu'il
manque 146 fichiers : le dossier du port est `data/minecolonies/loot_table/` (**singulier**), et c'est le
bon nom — 26.3 ne lit que celui-là. Le renommage est écrit dans le moteur lui-même :

- `crates/horizon-port-pack/src/carry.rs:23` : `("loot_tables", "loot_table")`, dans la table des dossiers
  que 26.3 ne lit plus, renommés à l'import ;
- `horizon-world/src/loot.rs:736` charge `load_kind(&root.join("data"), "loot_table", …)` ;
- `docs/modpacks.md:966-972` : « a mod made for 1.20 or older (its `recipes/` and `loot_tables/` folders
  named as before 1.21, which 26.3 does not read) is carried with its data files moved to 1.21's folder
  names (`recipe/`, `loot_table/`…) ».

Les deux comptes sont donc **146 et 146**, comparés sous `loot_table` ↔ `loot_tables`.

### 0.2 « Octet pour octet comme les damage_type » est impossible ici, et le faire casserait le butin

Les `damage_type` sont lus tels quels par le moteur : recopier le dump à l'octet est la bonne règle. Une
table de butin, non. Le chargeur ne convertit **rien** au chargement, et il ne lit pas les clés du dump :

| Ce que lit le moteur | Où |
| --- | --- |
| `condition` (**objet**, singulier) sur un pool | `horizon-world/src/loot.rs:2031`, `horizon-items/src/items.rs:2174` |
| `condition` sur une entrée | `loot.rs:2084` |
| `modifier` (liste) sur un pool, une entrée, la table | `loot.rs:2042`, `:2136`, `:2029` ; `items.rs:1904`, `:2204` |
| la sorte dans `type` (condition et fonction) | `loot.rs:1357`, `:1477` ; `items.rs:2054`, `:2362` |
| `value` pour l'entrée `minecraft:loot_table` | `loot.rs:2154`, `items.rs:2318` |

Le dump, lui, écrit `conditions` (liste), `functions` (liste), `"condition": "<sorte>"`,
`"function": "<sorte>"` et `"name"` pour une table imbriquée — c'est du 1.20.1. La conversion n'existe
qu'à **l'import d'un modpack Java**, dans `carry.rs` (`upgrade_loot`, `:459-491`), appelée depuis
`carry.rs:1217-1234` ; elle n'est jamais appelée au chargement du paquet.

Conséquence mesurée si l'on obéissait au brief et qu'on recopiait le dump : les lecteurs tombent sur des
clés absentes et **ne disent rien** (`is_null()` → pas de condition ; `modifier` absent → pas de
fonction). Ce qui disparaîtrait, sur les 146 tables :

| Perdu | Occurrences | Effet en jeu |
| --- | --- | --- |
| `functions` → `modifier` | **452 listes dans 81 fichiers** | plus aucun `set_count` (74), `set_nbt` (310), `copy_name` (53), `apply_bonus` (15) : tout tombe à 1 objet nu |
| `conditions` → `condition` | **87 listes dans 84 fichiers** | `survives_explosion` (66) et `block_state_property` (15) ignorés |
| `name` → `value` | **6 entrées dans 4 fichiers** | les tables de pêche imbriquées ne roulent plus |

C'est exactement l'inverse du résultat voulu : la forme du dump est celle qu'on venait de quitter.

### 0.3 Le dump n'est pas la référence des octets, il est la référence du **sens**

Le dump est empaqueté par le mod Java pour **Minecraft 1.20.1** ; le paquet livré ici est lu par **26.3**.
Les deux références ne peuvent donc pas être les mêmes :

- **sens** (items, poids, quantités, conditions, fonctions, ordre des pools et des entrées) → le dump,
  et il gagne : c'est lui qui porte la décision du datagen ;
- **octets** (orthographe des clés, ordre des clés) → la forme que le moteur lit, c'est-à-dire celle des
  fichiers du port. `src/generation/json.rs:14-15` le dit d'ailleurs : « Key order is *not* reproduced:
  `saveStable` sorts keys, and the comparison the tests do is on parsed values ».

Un écart de forme qui ne change pas le sens n'est donc pas un écart. Un écart de **valeur** en serait un.

---

## 1. Comptes

```
$ find data/minecolonies/loot_table -name '*.json' | wc -l
146
$ find minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/loot_tables -name '*.json' | wc -l
146
```

Répartition identique des deux côtés (`blocks/` 83, `entities/` 18, `recipes/` 29, `chests/` 2,
`fisherman/` 5, `miner/` 5, `fisherman.json` 1 à la racine, `recipes/netherworker/` 5 dans les 29).

| Mesure | Résultat |
| --- | --- |
| fichiers seulement dans le port | **0** |
| fichiers seulement dans le datagen | **0** |
| SHA-256 identiques | **48** |
| SHA-256 différents | **98** |
| dont un écart de **sens** après rejeu du convertisseur | **0** |
| dont un écart de **forme non conforme au moteur** | **1** (`blocks/composted_dirt.json`, §4) |
| fichiers de contenu différents de `HEAD` en fin d'audit | **1** — le correctif du §4, écrit en parallèle (§0) |

---

## 2. Méthode de comparaison

Trois passes, la troisième est celle qui tranche.

1. **SHA-256 fichier à fichier**, après appariement des chemins relatifs. Elle donne les 48 / 98.
2. **Classement de chaque écart** : je cherche dans le fichier du dump laquelle des 5 transformations du
   moteur s'applique (`conditions`, `functions`, `"condition":`, `"function":`, `name` d'une table
   imbriquée). Résultat : la réunion des fichiers concernés fait **exactement 98** — c'est-à-dire que
   *tous* les écarts d'octets sont expliqués par une transformation connue, et qu'aucun fichier n'a été
   transformé sans raison.
3. **Rejeu du convertisseur du moteur sur le dump**, puis comparaison structurelle avec le fichier du
   port. Le rejeu est une transcription de `carry.rs:459-491` (`upgrade_loot`), `:502-541`
   (`type_number`), `:545-591` (`type_function_numbers`), `:594-602` (`rename_kind`) et du renommage
   `name` → `value` de l'entrée `minecraft:loot_table` (`loot.rs:2154`). La comparaison est sensible :
   - clés en trop ou en moins → écart ;
   - ordre des tableaux (pools, entries, children) → positionnel, un décalage est un écart ;
   - **type de nombre** (`1` vs `1.0`) → un entier et un flottant sont deux valeurs différentes ;
   - ordre des clés d'un objet → ignoré (JSON ne le définit pas, `json.rs:14-15`).

**Résultat de la passe 3 : 146 fichiers sur 146 sémantiquement égaux, 0 écart.** Aucune valeur, aucun
`weight`, aucun `quality`, aucun `rolls`/`bonus_rolls`, aucun `count`, aucun `name` d'objet, aucun
`random_sequence` ne diffère — ni en valeur, ni en type.

---

## 3. Ce qui change dans les 98 fichiers, et pourquoi c'est juste

Mesure indépendante sur le dump (pas recopiée du rapport de la tranche précédente) :

| # | Transformation | Objets | Fichiers |
| --- | --- | --- | --- |
| 1 | `"conditions": [c]` → `"condition": c` | 87 listes, **toutes d'un seul élément** (donc aucune `all_of` à créer) | 84 |
| 2 | `"condition": "<sorte>"` → `"type": "<sorte>"` | 87 | 84 |
| 3 | `"functions": […]` → `"modifier": […]` | 452 | 81 |
| 4 | `"function": "<sorte>"` → `"type": "<sorte>"` | 456 | 81 |
| 5 | entrée `minecraft:loot_table` : `"name"` → `"value"` | 6 | 4 |

Réunion des fichiers touchés par 1-5 : **98**, exactement les 98 différents. Les 48 autres n'ont ni
condition, ni fonction, ni table imbriquée : rien à convertir, et ils sont identiques à l'octet (preuve
que la convention d'écriture — 2 espaces, pas de saut de ligne final, `type` en tête — est la même que
celle du dump quand il n'y a rien à convertir).

Les 4 fichiers à table imbriquée sont `fisherman.json`, `fisherman/fish.json`, `fisherman/junk.json`,
`fisherman/treasure.json` ; ils pointent vers des tables qui existent toutes dans les 146
(`minecolonies:fisherman/{fish,junk,treasure}`) ou dans les données vanilla
(`minecraft:gameplay/fishing/{fish,junk,treasure}`).

---

## 4. Le seul écart réel : `blocks/composted_dirt.json` (silk touch)

```
port     e073a245e8e07dd806e7a5b346a2f55d163f9a475fe48b2a351a6db19756782e
datagen  9a48c3f634a0ae8084379bc956efe3269dcf86ad128531bef6b5255ca150ae22
```

### 4.1 Ce que le Java demande

`DefaultBlockLootTableProvider.java:67-72` :

```java
saveBlock(ModBlocks.blockCompostedDirt, registrar,
  lootPool -> lootPool.add(AlternativesEntry.alternatives()
        .otherwise(LootItem.lootTableItem(ModBlocks.blockCompostedDirt)
                     .when(ModLootConditions.HAS_SILK_TOUCH))
        .otherwise(LootItem.lootTableItem(Blocks.DIRT)
                     .when(ExplosionCondition.survivesExplosion()))));
```

et `api/loot/ModLootConditions.java:33` :

```java
public static final LootItemCondition.Builder HAS_SILK_TOUCH = MatchTool.toolMatches(
        ItemPredicate.Builder.item().hasEnchantment(
                new EnchantmentPredicate(Enchantments.SILK_TOUCH, MinMaxBounds.Ints.atLeast(1))));
```

Le datagen en sort, et le port le recopie fidèlement :

```json
"condition": { "type": "minecraft:match_tool",
               "predicate": { "enchantments": [ { "enchantment": "minecraft:silk_touch",
                                                  "levels": { "min": 1 } } ] } }
```

### 4.2 Ce que le moteur lit

`horizon-items/src/items.rs:2090-2115` — c'est `items.rs` qui rend le butin d'un bloc
(`items.rs:1081` charge les mêmes fichiers via `horizon_world::loot::shared_tables`, `:1481`
`block_loot_table`) :

```rust
"minecraft:match_tool" => {
    let items = &c["predicate"]["items"];                       // :2091
    let items_ok = match (self.held, items) {
        (_, Value::Null) => self.held.is_some(),                // :2093
        …
    };
    let enchants_ok = c["predicate"]["predicates"]["minecraft:enchantments"]   // :2105
```

En 26.3 l'enchantement d'un `ItemPredicate` vit sous `predicate.predicates["minecraft:enchantments"]`,
pas sous `predicate.enchantments`. Sur notre fichier :

- `predicate["items"]` est absent → `items_ok = self.held.is_some()` (**vrai dès qu'on tient n'importe
  quel objet**, y compris un bâton) ;
- `predicate["predicates"]` est absent → `enchants_ok` porte sur une liste vide → **vrai**.

La condition ne dit donc plus « silk touch » mais « une main non vide ». Le premier enfant de
`alternatives` gagne toujours : le bloc lâche **son propre item** au lieu de la terre, sauf main vide
(où il retombe sur la terre). La lecture du code est nette ; je n'ai **pas** lancé le jeu (mission en
lecture seule), donc c'est une lecture, pas une observation.

La forme que le moteur attend pour exactement ce cas existe et est déjà la sienne : il convertit
lui-même ce `match_tool` silk-touch en capacité nommée —

- `crates/horizon-port-pack/src/carry.rs:730-736` : `silk.then_some("minecraft:tool/can_silk_touch")` ;
- `horizon-items/src/items.rs:2062` : `"minecraft:tool/can_silk_touch" => self.enchantment_level("minecraft:silk_touch") > 0`
  — c'est-à-dire, mot pour mot, `levels.min >= 1` du Java ;
- test du moteur qui s'en sert comme fixture : `items.rs:4133`.

Note honnête : le convertisseur du moteur ne rattraperait pas ce fichier non plus. Son
`named_tool_condition` (`carry.rs:724-745`) ne reconnaît que la forme déjà 26.3
(`{"predicates": {"minecraft:enchantments": …}}`), or le datagen 1.20.1 écrit `{"enchantments": …}`.
C'est donc un trou du convertisseur autant qu'un oubli du port ; la correction côté contenu est la même.

### 4.3 Les 15 conditions `block_state_property` sont, elles, bonnes

Vérifié, parce que c'est le même genre de piège : `items.rs:2085` renvoie à `matches_block_state`
(`items.rs:1502-1517`), qui lit `c["blocks"].or(c["block"])` et `c["state"]` **ou** `c["properties"]`.
Notre forme `{"type": "minecraft:block_state_property", "block": …, "properties": {"age": "6"}}` est
lue correctement (`:1508`, `:1517`). Rien à faire sur les 15 cultures.

---

## 5. Ce que le moteur ne lit pas du tout (hors contenu, pour être complet)

Le contenu est fidèle, mais trois fonctions du datagen n'ont aucune implémentation dans le moteur — donc
elles ne produiront rien, quoi qu'on écrive dans le JSON :

| Fonction | Occurrences dans les 146 | Constat mesuré |
| --- | --- | --- |
| `minecraft:set_nbt` | **310** dans 12 tables (`recipes/enchanter1-5`, `recipes/netherworker/trip1-5`, `chests/supply{camp,ship}`) | aucune occurrence du kind dans `crates/` ; `docs/modpacks.md:974` : « NBT in loot functions … is not upgraded yet (#10262) … `set_nbt` and `copy_nbt` drop their item without the NBT » |
| `minecraft:copy_name` | **53** (les 53 blocs de hutte) | aucune occurrence ; l'item tombe sans le nom du block entity |
| `minecraft:looting_enchant` | **2** (`entities/pharao`) | aucune occurrence ; les flèches ne montent pas avec Looting |

Ce ne sont pas des écarts de contenu (le dump et le port disent la même chose) et il n'y a rien à
corriger dans `data/` : ce sont des manques du moteur, suivis en amont. Concrètement, en jeu aujourd'hui :
les livres enchantés de l'enchantement sortent **sans enchantement**, les huttes cassées perdent leur
nom, le pharaon donne toujours 1–16 flèches quelle que soit l'épée.

---

## 6. Verdict par écart

| Écart | Nombre | Verdict |
| --- | --- | --- |
| Fichiers manquants dans le port | 0 | rien à faire |
| Fichiers surnuméraires dans le port | 0 | rien à faire |
| Dossier `loot_table` vs `loot_tables` | 1 (les deux arbres) | **le port a raison** : `carry.rs:23`, `docs/modpacks.md:966` |
| 48 fichiers identiques à l'octet | 48 | conformes, ne pas y toucher |
| 98 différentes par `conditions`/`functions`/`condition`/`function`/`name` | 98 | **le port a raison** : sans ces 5 transformations le moteur ignore 452 listes de fonctions et 87 conditions |
| Valeurs, poids, quantités, ordre des entrées | 0 écart | conformes après rejeu (§2 passe 3) |
| `blocks/composted_dirt.json` — condition silk touch en forme 1.20 | 1 | **défaut réel** : `items.rs:2105` ne lit pas `predicate.enchantments` → silk touch ignoré ; corrigé en parallèle pendant l'audit (§4, §7.2) |
| `set_nbt` / `copy_name` / `looting_enchant` inertes | 365 objets | hors contenu : manque du moteur, suivi en amont (§5) |

---

## 7. La commande exacte qui corrigerait

### 7.1 Rien à faire sur les 98 — et surtout pas les « remettre » au dump

La commande qui corrigerait est une commande de **vérification** : elle doit rendre `0`, et elle le
rend. Elle rejoue le convertisseur du moteur sur le dump et compare les 146 fichiers deux à deux
(annexe B). Ce qu'il ne faut **pas** lancer, c'est un `cp` du dump vers `data/` : il remettrait
`conditions`/`functions` et le butin perdrait ses quantités et ses conditions (§0.2).

```sh
cd /home/zaccou/opencode-server/workspace/port-minecolonies && python3 -   # script de l'annexe B
```

### 7.2 Le seul fichier qui était à corriger : `blocks/composted_dirt.json`

Une seule ligne change : la condition de l'enfant silk-touch devient la capacité nommée que le moteur
lit (`items.rs:2062`), ce que `carry.rs:736` produit déjà pour cette condition exacte.

```sh
cd /home/zaccou/opencode-server/workspace/port-minecolonies && python3 - <<'PY'
import hashlib, json
p = "data/minecolonies/loot_table/blocks/composted_dirt.json"
want = "e073a245e8e07dd806e7a5b346a2f55d163f9a475fe48b2a351a6db19756782e"
raw = open(p, "rb").read()
assert hashlib.sha256(raw).hexdigest() == want, "le fichier a bouge depuis l'audit : relire avant d'ecrire"
t = json.loads(raw)
child = t["pools"][0]["entries"][0]["children"][0]
assert child["condition"]["type"] == "minecraft:match_tool"
child["condition"] = {"type": "minecraft:tool/can_silk_touch"}   # items.rs:2062
open(p, "w").write(json.dumps(t, indent=2, ensure_ascii=False))   # 2 espaces, pas de saut de ligne final
print(hashlib.sha256(open(p, "rb").read()).hexdigest())
PY
```

`json.dumps` conserve l'ordre d'insertion, donc l'ordre des clés du fichier existant (`type` en tête)
est préservé et rien d'autre ne bouge ; aucun saut de ligne final n'est ajouté, comme ailleurs dans les
146. Les 145 autres fichiers ne sont pas touchés.

**Déjà appliquée dans l'arbre de travail** (par la session parallèle du §0, à 12:03:19, en même temps que
`src/generation/loot.rs`). Conséquence directe : le garde-fou `want` du script **refuse** aujourd'hui
(`AssertionError`), puisque le fichier porte
`20ea314155538655af07070a50fb668edb7223f1c33ed7fc225b39d5011e18e5`. C'est le comportement voulu : c'est
ainsi qu'on voit que le correctif est déjà là et qu'il ne faut pas le repasser. La commande a été
exécutée une fois avant ce correctif et rend bien `20ea31…`, en ne changeant que la condition ; le reste
du fichier est identique à l'octet. Pour rejouer la vérification, lancer l'annexe B, ou lire le fichier :
la condition doit dire `minecraft:tool/can_silk_touch` et non `minecraft:match_tool`.

**Et la ligne du générateur, sans quoi la prochaine génération annule la correction** — puisque ces
fichiers sont produits par `src/generation/loot.rs`, pas écrits à la main. `silk_touch()`
(`src/generation/loot.rs:319-333`) n'a **qu'un seul appelant** (`:500`, pour `composted_dirt`), donc le
changement est local :

```rust
/// `ModLootConditions.HAS_SILK_TOUCH` — la capacité que 26.3 nomme ainsi
/// (`horizon-items/src/items.rs:2062`, `carry.rs:730-736`), pas le `match_tool` 1.21.1
/// dont le moteur ne lit pas `predicate.enchantments` (`items.rs:2105`).
pub fn silk_touch() -> Json {
    obj(vec![("type", s("minecraft:tool/can_silk_touch"))])
}
```

C'est déjà fait dans l'arbre de travail : `src/generation/loot.rs:328` porte
`obj(vec![("type", s("minecraft:tool/can_silk_touch"))])` (écrit par la session parallèle du §0, avec le
commentaire qui cite `items.rs:2091-2123`). Ce correctif-là, je ne l'ai pas posé — je constate qu'il est
posé et qu'il correspond exactement à ce que la mesure demandait.

---

## Annexe A — les 98 fichiers différents, avec leurs deux SHA-256

Colonne `change` : `cond` = transformation 1+2, `fonct` = 3+4, `value` = 5.
| # | fichier | SHA-256 port | SHA-256 datagen | change |
| --- | --- | --- | --- | --- |
| 1 | `blocks/barrel_block.json` | `fbad3d8252caa43aa2e6374e0c976cc60d21ee2b495c2b5254f910d7e2c1105c` | `8aad19b98267c53daf7065342922834174c7420747576da22d3183eaad6c8422` | cond |
| 2 | `blocks/bell_pepper.json` | `decc3aff18bd8b4bdbbc56fbc561d93fa9acf8351fcaa5fa651795c6a2cbd937` | `eca37c97e6bc46493f707f498e1072ef8ebd009fae6958bf589cbf52e9df130d` | cond+fonct |
| 3 | `blocks/blockconstructiontape.json` | `e6793051740aea5e7b13bc4dca09fd308c70d80c5994de171969fdb89d6c3302` | `86753ea97ae2f0e529313b75a1a16d7dc083b89b9a997cee8ac4326eaa9722e9` | cond |
| 4 | `blocks/blockhutalchemist.json` | `e755036a4db356801971222d30c6c2147bd0add7c6b4b3e849264b69e7a4559c` | `71370064ea04ba9f7a17a43054d8baa200b1dc686135da8355ff8a824c732f30` | cond+fonct |
| 5 | `blocks/blockhutarchery.json` | `933aebb4b9e76598c3104130e14e1a80a0493d9d5e867612628aa51d47fdddc6` | `641d029580f317b0fb03153a3a58e21df8bc85072094e20f7ccad592840dcc03` | cond+fonct |
| 6 | `blocks/blockhutbaker.json` | `a0830a3aea015a1617f5f0242848da84a9eb090cbcf87587c1c8909f4dca5c5e` | `565df4b554bd59e18ca1a083fdaa29092404c49197682951d8a96d4a733ee98f` | cond+fonct |
| 7 | `blocks/blockhutbarracks.json` | `3037ed494327c227d2fd7a163d3de2c88da4a7bd29723707ab70d0e95a372954` | `7d6b9d85746caea2ad2b15e7d70f527a15d7869269a58c34f8a18742bb8e2959` | cond+fonct |
| 8 | `blocks/blockhutbarrackstower.json` | `5df066096b3cb164fb0dbee3dc640c654c25444063c22e79613dbf4393384436` | `ba8b5cd35bf5281a5dc62218c943bc2b95b41d7bddbea1d606e6480eb10bd57d` | cond+fonct |
| 9 | `blocks/blockhutbeekeeper.json` | `a81a027b0a6473b142b801528a5b9deb7290b44ed61f131f19dd93a4037cfbd4` | `55019017b17c6601c8ccf2fbe022c8fadb32e12cc94460dda6a67e6e25f58d96` | cond+fonct |
| 10 | `blocks/blockhutblacksmith.json` | `b213e8f4247fd1359e098216e3ccb938b68c24776b1ea119835ddb727df93153` | `de8d1e5ff51c57c31ba7af74c878966aa979d4164abe05d5f2d6d81de1b8b4e6` | cond+fonct |
| 11 | `blocks/blockhutbuilder.json` | `107a4df264f9632087f859a672a174f88f2c682af379ec8e5c1f4a4b0acee735` | `df1422830babfdac1d0331fd0e47296ee7d5d68c42d49894f85ae8d18251fb54` | cond+fonct |
| 12 | `blocks/blockhutchickenherder.json` | `10f81176565249fa189f514d2bab9e7198551d7e21304ce6d74343a5ee2bde95` | `cbf4e7fb798951e2602f9d0da0d3b4a7bac30bc4dcbb89797fb36eb638eadfd4` | cond+fonct |
| 13 | `blocks/blockhutcitizen.json` | `ef2b87e7657de1c52a61ff4670a26501a38eb1ab724152afb9bc740b1d35f164` | `216b7f99de328eab00f0afe8cf3140ec726a987dac016cb82aefab0c9b52975f` | cond+fonct |
| 14 | `blocks/blockhutcombatacademy.json` | `8cdcbd24702d63831de2c87ea9d2cb379d862463778f8815ba002f671df5a6d5` | `8c92f55cd3e0555066bf9a9a7f54fe57658013ee83c5a1c66c9c0346bf827d44` | cond+fonct |
| 15 | `blocks/blockhutcomposter.json` | `6777405b09ddb09bc12d5edeeb0b96e45bca9be02375f4fb92283bc424191437` | `8c5505c8c8814723fbaaea8b4182607648d131ac4665ba86883392f23eeeb736` | cond+fonct |
| 16 | `blocks/blockhutconcretemixer.json` | `c00a12de2a388cc7242149d32463c519c92b819d0f9e499f5e2bdfd6de80d493` | `f2e5cf6b20fa8b78dc3f85904fa9757bb27f3fbea1f781994a29af3ffe7b3cc3` | cond+fonct |
| 17 | `blocks/blockhutcook.json` | `bbb2622c26f7f1c59b4fabb3aad4eb20d5a2d1199690825b501873ae472d6c03` | `aebdf656302b6c1ec6bfce0eccb10eb8fbfdd362a48059659f486dc0e413f2da` | cond+fonct |
| 18 | `blocks/blockhutcowboy.json` | `1eff4f5b373ff6a9102b6d20cb680f774a5555ed2910563166582b503d6d85a1` | `bff944333126baed0dda00fdcd2df6bcfb462591ece556fb97d09b55fc2fab3f` | cond+fonct |
| 19 | `blocks/blockhutcrusher.json` | `3fb5402168966740fb35dcb80c91bca2e5284cb3733a67bf28335025bc6bb82a` | `19a0c0fba5d4eb6a91ce061e7795d59d7d15c282249ab637d4688d91a29408e2` | cond+fonct |
| 20 | `blocks/blockhutdeliveryman.json` | `fa3e66ac10b112fba1778ed8bebcdf56b4ef120a493d51dc2bf85acac2583d14` | `76961cd3761c40648a4f42aa4e57f87b5fcbd70302f0ff5ea643e0f5deca869d` | cond+fonct |
| 21 | `blocks/blockhutdyer.json` | `ff90fba9c605fdc240be8240f8f728a44e71f27e930b8731f6097d659242ca7b` | `751ad9052a0d5d231f2e40228dc5cbfc0b30f6260c37d718fbca0f312ce1c345` | cond+fonct |
| 22 | `blocks/blockhutenchanter.json` | `8667a0608a92cda8bbf78d13aa9f17055f2bfeb9f65e368d4a98aff874e955f4` | `bd9c36986b7f91d6bb674ea9bd74c9dff4972da824ad6834781162a3c02e1b07` | cond+fonct |
| 23 | `blocks/blockhutfarmer.json` | `58747c5f1e3b76e0dfd0aad89379b72bb000c7143d14fa198acc40ab72d02144` | `2ecc8affa3faea47d726df492799917b5e5e06eb367d3cc89d15aafea4a6743a` | cond+fonct |
| 24 | `blocks/blockhutfield.json` | `fa17f6231e0c56835971e4a01f3ea196b0f9cbc5ede0b71408de2bcce299c9a7` | `dd0d77dd175952144ceae674c96d98f304b8165e68d320c9ce4e89bc577fc761` | cond |
| 25 | `blocks/blockhutfisherman.json` | `193c191fe07af35c9f426e21e6487cef5d0fcda0d94dc201f3c5e29c44afcdf4` | `46907f991af1fea50ea48e630037cb49a7b626f8ca2628e98eb42862f57014ee` | cond+fonct |
| 26 | `blocks/blockhutfletcher.json` | `2c63586384d20d92fb98aa833073219851ea04c526ef7c3f5e684e2ac3d1350f` | `938b075d3fd342c3e8f2a86030e0783a1bf4dc96fe40ba24be6cb9b9db4c7861` | cond+fonct |
| 27 | `blocks/blockhutflorist.json` | `5b8c672f33043d2928fdc3dbcfc91292021d59a29f0529e2812f3e324fb22f74` | `79a4b1c5aeaa0e83cf3394e995db9b439f469e3f91c21b9825ceb28ad186f245` | cond+fonct |
| 28 | `blocks/blockhutgatehouse.json` | `44e98360cb63f6f0d6ae59950ec66f153c8b585a1a89bfc84faa490e4ae12ee2` | `1fd4e940982ed663f500290488e016b1391aabdb6430bba250a612ee626ec70e` | cond+fonct |
| 29 | `blocks/blockhutglassblower.json` | `ba22ed29448512ffc63a7925a6c264688a03ea7305b01cf59cd7d039d280d54e` | `f0f3a08eb9be0ae8f0196fdce03ea91a2d2c8baf18041ba7511184568264c771` | cond+fonct |
| 30 | `blocks/blockhutgraveyard.json` | `d965654be52a31f4dec33f37522f5432a87df2b05f6c3e184e7e9cc9a2cf5c84` | `6319f57e374f594136ec2abf24c3651179894ebb3a7abab326f091717d2e9af0` | cond+fonct |
| 31 | `blocks/blockhutguardtower.json` | `36dbc3df6cc90e4cf02770b4c08a3addde8be2b57e466e425e8f5cfda594a39c` | `e137aa275882946b74cf0cd418c7453032e7ffeb94575ea8819bdb8daf3ae607` | cond+fonct |
| 32 | `blocks/blockhuthospital.json` | `902d9b52b9fb307d374f635bfca00e87a73935f008a0885b8290888a721dac5b` | `32f6e487afa8aaa0c03040a17dab9e49dd927e9725e3ae3e82fce87bed12670c` | cond+fonct |
| 33 | `blocks/blockhutkitchen.json` | `f6b53d440ce91c2624bd2fd82940dbea89b1b92e749295ef0258872420f6dda6` | `af4ed29b83c8ff9bc4e1d6a2b86ad85bfd599c5a42d221413202608a96f13703` | cond+fonct |
| 34 | `blocks/blockhutlibrary.json` | `4918ab9e509afca728fcf19790729a4c996e5aeafb9f7c1c3f8c0f60fc64a085` | `e5905147f794791f1112c8e861207d1877a62e377eff9e69e61143864a57ddd7` | cond+fonct |
| 35 | `blocks/blockhutlumberjack.json` | `406535142978c076d0259922666d61e946242c5db6816ed9958e3ce7ce884819` | `c7fc1b8332e3cdd53e5026a806fd3cb523c4508d06f5cb006ef81ea6d7ff01a3` | cond+fonct |
| 36 | `blocks/blockhutmechanic.json` | `ecfa806cebf27a5202b6e62c875eb072edb8d2e389689bdbf0601f1f69af4ad9` | `cf358bde943f04ee3a792d638b3fb3cf2d22f491214e7b91f623fae712535a54` | cond+fonct |
| 37 | `blocks/blockhutminer.json` | `d72a22f05265b166459b248b75933b3cadb3b13b0daf73d8c90f30e6300cd766` | `ba56042bb5c8d0f86cdab3c642330b86215b89f494c41ff4c357c4100b866eb4` | cond+fonct |
| 38 | `blocks/blockhutmysticalsite.json` | `df3f57c590d6e10c4b15a336e58310a652a2371e72918434e40d77cca829c8d5` | `b0acc68c83ca1c925f8928bef89d1414ff4685fdb0f592413c3fa56571cb9272` | cond+fonct |
| 39 | `blocks/blockhutnetherworker.json` | `809d74f77e7540f8d57baf07857f088375846fe59b27ea3c9590c270af964a91` | `b808a4f8e801d92661ba47cf8495ebd3d69b5f5c190bde63853a24b0ec1d1b5c` | cond+fonct |
| 40 | `blocks/blockhutplantation.json` | `9bcfcad83005d0b72af8457d430c7bc9bcd9938148bc01ad033c7aa513f28a17` | `5a2e7856aa84249c0fa492442b731985a1dd75d42293f0bb68b829df2dc22000` | cond+fonct |
| 41 | `blocks/blockhutplantationfield.json` | `27dd2986e015178dfa203589c65331da122e1b8c13079af9f3a3c13651e34395` | `eef07c7c7128f4267d41a84faa48e3cda26e50cb48e6c80282f77e381efff478` | cond |
| 42 | `blocks/blockhutrabbithutch.json` | `ccec673a098fe232e1f7a0b1a5a6d598257eadb5b93eb823d1f8e8d7abd122ca` | `10f6e8d13f87b9a01c380b1a22b4adab4c1825d5de31dd2d072be933809297cc` | cond+fonct |
| 43 | `blocks/blockhutsawmill.json` | `7c2db020f63492c41c1f1c6e53c6ca3573e390dc0668f604349511324335012a` | `b4be3d7e087fd355b85308393d44e955880d13fcf8218d848e9e093ce34a6155` | cond+fonct |
| 44 | `blocks/blockhutschool.json` | `d0ca1b04eaa79d4f46d5dfa8e98b15c8f69d8fdad5da1bb435f0ab16b383a5a4` | `85733c24664339e72ff56d995a7a50e958ec58747a226b91505b912e831c0152` | cond+fonct |
| 45 | `blocks/blockhutshepherd.json` | `80536f9ba1d9e1c114798f4b0223cb73160282ea1d8d736674229b3c8fcb9b3e` | `be289a5bb13014201c552bee477541ead9d852d05407f970c7bc36042e51b96f` | cond+fonct |
| 46 | `blocks/blockhutsifter.json` | `c1e19e2650086f537c45483f1f29198e969e4a75b57bf646795e851d9995471a` | `d1d04ba172edd386b1cca41a6058c9a8ba6c70b17b2ebbc802a33159487db709` | cond+fonct |
| 47 | `blocks/blockhutsmeltery.json` | `2e5eb8b80e6dd1551cea3f425dfe9ddd8c211e6644e019403c7652e2c6b001c8` | `b150cd21b9f75c42776fd2bffca018457bb13c9815dc9e56a73cdfc9b5ad8785` | cond+fonct |
| 48 | `blocks/blockhutstable.json` | `b6b587a1e6f4bce418f4b55f2080b76927b7928c51a92db33c81e6a841a873ed` | `cb4fb20ec8416def91b35e61256ff8a751e70b7e3ff2750bd515a7c49c070323` | cond+fonct |
| 49 | `blocks/blockhutstonemason.json` | `2c0f204cbf165135e7262ae363d8f0c34a81dbbdd2233c91e9f03a405c484cd6` | `c381b2e5ee3b335d0f8f984ae46e2f8d8a41182c18985df918c799b763cc122a` | cond+fonct |
| 50 | `blocks/blockhutstonesmeltery.json` | `f70f833ee2f45e305c0d0865cdfba38e0b1c80b7d96fa062ffd5b40d2ba610c9` | `11ca8dcc5bc24a29e81847935cd5bff80dd735f29c7f607a511fbdf2a791a08b` | cond+fonct |
| 51 | `blocks/blockhutswineherder.json` | `da361b9ac79ad4f166b075897e7144915fdd3e83ae9ff3e572f067ddf00119e3` | `06bfe7a3fa61473df72a37e8ed08d4ec0cedf0fe53decd0dc45a73f91de6b76a` | cond+fonct |
| 52 | `blocks/blockhuttavern.json` | `b994bb83d3a2bae8f0a96c9c695ba5b002e35b69197108fa0217afaa6c6f4c91` | `c693c9f6a4450d5aaa3a3efc32c92802d1616bae1302cc872c76c8fa32728b09` | cond+fonct |
| 53 | `blocks/blockhuttownhall.json` | `21490e1a28d928175e9fb282ce773e7a02e6edca5d729408a1bf0c2db8e5afc3` | `94654c4b50cf0fbe5c87663c89ebd1e33d7f27000134604d0bf50af5681c8e1e` | cond+fonct |
| 54 | `blocks/blockhutuniversity.json` | `782bc4a090dde5ac4c3f5ebe2e880581036aa72ae3c19013316550d5aa1b43c7` | `2296618144bf19b7d0ffdc5d8129ba029aa522ae771614a741a56aa35cb68cca` | cond+fonct |
| 55 | `blocks/blockhutwarehouse.json` | `448e879dbacda87247c7b27d15025f6ce4c6bb7ab702ade605f286e0113bfaa5` | `19af1574f655908337381cb11ae9c4d6a25c9458f2482d6266bfb8bf8261ba59` | cond+fonct |
| 56 | `blocks/blockminecoloniesrack.json` | `08173232eabceb84a4e783e0c1be68d53cca545f5993a12d8613a175d67cecb3` | `3b75993671752828163803c9b2cd77c5d6f92dd7c3bebe9f935d2644f7d0b74b` | cond+fonct |
| 57 | `blocks/blockpostbox.json` | `207c9a3f53986d6f9d562978fd1c3658b5830573892e9318ec32a88c923c8bf3` | `a2b4414dc09617c91e06464c2d64c4680e214112a137688ec552029d9675bc7f` | cond |
| 58 | `blocks/blockstash.json` | `6153976597c45a2e4df5a4021e6cb2ed5d89d28c7905317873b2df49f2a0fa4d` | `ae9c97a80b54b6f9437b072b554aee0302c7bac3367df6794558bb7698733d51` | cond |
| 59 | `blocks/blockwaypoint.json` | `a83f200583f2df09188904861df0bc0685d88fd8a934d5b40cdf4be7a39bbc18` | `0cddcbdc4a837e47d01fb307e67759eeffa58fbaf30e14ddfb4c28eb668648b4` | cond |
| 60 | `blocks/butternut_squash.json` | `f43187b77f09171dd38fe6c47b74c4a9cec98edb9f6222c10533b03d4dd846b9` | `01048f464b529d79f5735efe8d13cf9dcb5cadcf0b1b6600df4259191e5b7100` | cond+fonct |
| 61 | `blocks/cabbage.json` | `9321e0dadd8b57fc4af79cfe513f96476aadf3e564104890af5a1a68babf4a84` | `a88d97dad7445ccb08622b6abb1806296c7507ec6db26f0bbc9a4ba0d5a3c0ce` | cond+fonct |
| 62 | `blocks/chickpea.json` | `437e4e8cb77cc51087352816e42abe1b0ad59f8cf31fd033b7952f7bcebc3282` | `f650fda2f623f2c66aeecee74918177639b43ef65488735c784a13b0ae9e2c64` | cond+fonct |
| 63 | `blocks/colony_banner.json` | `c0279624fbcf25fc34545f53507747dfeea853cc9b01e572ee1031d40661ef5a` | `2e11cc1e724d0c1e7da4b8155543d831537f70fc589aa1083e4d9ce8ed2a7b2b` | cond |
| 64 | `blocks/colony_wall_banner.json` | `7785cbc382658f40f067d3c2684ef9cecb13fc97a7971b4bd29a326f472526b4` | `d59c3c29d306400fb76bb656844e8d12ca20fd76e70a2189c7fd5d228ef47c12` | cond |
| 65 | `blocks/colonysign.json` | `f502511836d8dbfe737faae82d4f4f65579a5c0019b9d0cbec0fa06e35ddbc9d` | `93d40ed16aa9ed7be0035a3de4f1121635244d844be872ec89ed5074b0be11c3` | cond |
| 66 | `blocks/composted_dirt.json` (SHA du port = état **avant** le correctif du §4 ; il porte maintenant `20ea3141…`) | `e073a245e8e07dd806e7a5b346a2f55d163f9a475fe48b2a351a6db19756782e` | `9a48c3f634a0ae8084379bc956efe3269dcf86ad128531bef6b5255ca150ae22` | cond |
| 67 | `blocks/corn.json` | `143507d7d6f62fecb598a2ff6c07e57ce9ccb75e71d5e107989dcfd80109da12` | `0c1e9c088c99ae31e312fbbdf6f9c06e3ff16e86f748823673f74328049cea88` | cond+fonct |
| 68 | `blocks/durum.json` | `c4a16c3496985be9d2b2f6c6c541a8de34d0998d6a4d0f246da504bab09f7b12` | `dd9472879e56b8d1ea944f1e8c92aea054a49f03ce30c191a80b340cd67b108f` | cond+fonct |
| 69 | `blocks/eggplant.json` | `b53cc05b075b9d92b7e96f0ba5c04b2630f02e3466b71039f863b9d5d2182c94` | `a4359b1cf38cc9d6bc928ac78a70f6e9c10e17a409497a0c9ace96bd1577e4fe` | cond+fonct |
| 70 | `blocks/garlic.json` | `d944ad45915c0263470a8964f1b41ff97d81cebdaabdea37ec380abff681838c` | `829fc9ea0d95c335cecfed7ca492225ae275bd929ffe50182fdba2f6265a98f9` | cond+fonct |
| 71 | `blocks/gate_iron.json` | `3173cff61a0ca041a940b9eda959d8a878c367339b4b25ed4da5a88d107d1697` | `c4ed196e42d871d992fd9bbb8ac975143eb6d6b62ed44ea61c067efe5794f051` | cond |
| 72 | `blocks/gate_wood.json` | `7da1ae174e46435dd3a3d490eac8ec7beb786c2f54a542723276b029ce271773` | `123646b149ec0e15cb6ca2f43a2cdf09a55fc4f3e97b85c4dc04f7a381f2ee1c` | cond |
| 73 | `blocks/mediumquarry.json` | `21e9dba82279a61c12523bd532955fefe58c9180c772b2bd8d56517cc40a839e` | `dca4e77e9117b543c9ac955dfa626b445c755c004b09e7fc1d74991066a5b90e` | cond+fonct |
| 74 | `blocks/mint.json` | `ed3b7ce52d4d9982881e2cc83ec6e3a94ab5ad8eeb9f53691515af887411b1bc` | `fb8d4957a2de0a41911d463d9c047418a8b8b6e26feab1191394cbc0d84c7034` | cond+fonct |
| 75 | `blocks/nether_pepper.json` | `6c42106eaaba4ebd26384cafcc006e24b88f7b907119be2ab7f82a24870d5c1c` | `fb6be88515ccd27226fbf2b01e36931f82327dac4da73920b3443c7575e78bbb` | cond+fonct |
| 76 | `blocks/onion.json` | `a9034dc59b4cf9d646470e68f2a371e0674d4d7fcd5d7d2c1cb3961c7ee8c019` | `c8bffd36c975f1aa851db6205e775dcb83439f392c5894ef8eff3e875ec2d9a7` | cond+fonct |
| 77 | `blocks/peas.json` | `c766c51550524947622d11870af90d5ce6aa433f07e4d34ff03adf0450558e51` | `33ca02bd0bcbc42db991ee34a5b387f55c75d159e8e3217bb46e77c50f0c626d` | cond+fonct |
| 78 | `blocks/rice.json` | `8853d3c5401fb5de29ed4cc11f971e1b49dd449130ee0caf8d6d820d04aaa052` | `19c2536dc959a1ab450a12b735cc26b633459d459b7626e06712a8ac8ae727bc` | cond+fonct |
| 79 | `blocks/simplequarry.json` | `a5dd5a3ea314db8a25a99ed21bbbb99365b6fe97b623b86afd946500b13bdad0` | `cb8741668c661b88e3f5835cdd8840decdf2dc9511723a4a299d6fca6eb75c6e` | cond+fonct |
| 80 | `blocks/soybean.json` | `5b8ba66659c6e2abeca59314875db6319c0127c773cd844188946d5e04518c1e` | `91bc2589d4f50abaebc2b970b67491da11e33c58dddba7952c40b1ec43302207` | cond+fonct |
| 81 | `blocks/tomato.json` | `aea83d6e69d6591acd4796d03fadf4c9dfa3a2ec8879a84c0695c44ffd390d42` | `0dec1185370aaccf91e4d5d15ead55968a55a7aa469d75c5841cb02cc23af864` | cond+fonct |
| 82 | `chests/supplycamp.json` | `ac94420b8ca934aaa7d180c4ce380cd354cddbd747960aec4282a3af9e5a367f` | `90bad367b1c704ed208dee0b03d5fd6c0f2b6a57be372cb1330100193ba61606` | cond+fonct |
| 83 | `chests/supplyship.json` | `c92eb10558005fa5a1bfd355a205db2468bc1c06c7521627cccd5349e1ddc6a3` | `965b7181a5631f9220f33652255255f1ee12d48bd142e64bf4a651ca31038c1b` | cond+fonct |
| 84 | `entities/pharao.json` | `1375ea3aee19c2cf0d4426f703d90bee85c07a0445501f1e2dfe34d9e0936bc4` | `f2f5cdffd714e02d53853859a910256b1a39ea62f4efd7f202a393100c8e3d20` | fonct |
| 85 | `fisherman.json` | `e60975b9b2a854f80e67465c4d743532c12b72c2ae25b82d2a738ce7b2e0a5e0` | `279822fe0d39201c689bd4aca44146c52c426a7ddef3ea8092ed2e038d7c2467` | cond+value |
| 86 | `fisherman/fish.json` | `e30e44e56e97dcacdd94c7e14d0ded3cd2af47a148d57a05796bc144330fe73d` | `a97ae5746f5dbbb6db1b9100fd6321ff71bcbc7cb0c39a9fd33ddaca426ab7fc` | value |
| 87 | `fisherman/junk.json` | `15a8a139ba73aa13e51cc99b435652aa04ae8f5d2a6dd72f28c83a2a03b3a441` | `8aa8c80593d758449191eb4ad8efb37ff99d826e55e6f9f6fca3342e0dda5076` | value |
| 88 | `fisherman/treasure.json` | `44a19b01b01b7d4d7ea551144c22989eaeaa183251cc8b4d60b3b755aca7ca62` | `17b31d1d6cbc5c77249c03ea3f3f96db457836ef31535bb8fb25ee6f2397e026` | value |
| 89 | `recipes/enchanter1.json` | `d812dbad5ed8452c732aaba8582cf8f79e82eb44bdb809a140f8201548fba639` | `d54a0e91354a81c614737cf9bbbb2e99b03ea378df9166c01c55a693357b4ece` | fonct |
| 90 | `recipes/enchanter2.json` | `74f56e5f6fafbc6dabc420d7db89f186af6892908864d260954b5dbcb8609e03` | `864a7f3186937efbabea885f9d684230d4e8da02072b240d632ad8a5decb60b0` | fonct |
| 91 | `recipes/enchanter3.json` | `9cdf50f4d9bbf04c4d3480f76d2bbb284f4fbe9d7eafdea4407b9825455c3df9` | `1a3d10c8c89ad34a0482257e5e8b29dd7485250c60e1a26ab10c7266d92e53a6` | fonct |
| 92 | `recipes/enchanter4.json` | `60b22eaba3674177b9a13a58473a96d1c25ee831389c1654fd028c7657ddd1be` | `776ecde2b96f1fe0a0ad9862d6beb9fe460cbf42a34c3faa28fabc3f25865dc1` | fonct |
| 93 | `recipes/enchanter5.json` | `2b8bfdf3017f4372ca27747d5b2a2a8ea1f35cf774cc4965f505db033800130a` | `b8c8c8a556f6f59ff5e6ca9a70705b48a53403da2609fc343797c679e8b342a5` | fonct |
| 94 | `recipes/netherworker/trip1.json` | `09b4843e830bb350ff9e04b30b6c13f23862567f4e159ba1d7c39535ec7544d7` | `35684c9ccfaed20863f764a15fab7045aa017a37afb873bbeb512cc5aa247a10` | fonct |
| 95 | `recipes/netherworker/trip2.json` | `3ca7f92aa71ab51dd7ef9c098d3788d9a6cb0360f5d2410f83cc356c9d2cf6a8` | `803782e34be46ea5e4db88fd16cd2f959014b10debe2dbeeaffe4275aa83efab` | fonct |
| 96 | `recipes/netherworker/trip3.json` | `eb378babe0aeb7199074a7b9bd9738c02bf50ed050c32d73ce36855710aaede4` | `f9a30323560d08a3c6d8701d80d7a497177f19ed78c34fe9da5224c523225adf` | fonct |
| 97 | `recipes/netherworker/trip4.json` | `0f0915ce65ca12b91aee57727defaf294c3fbcb2d6e996cb3069434e1de0b0cb` | `47453a57b07dcafb01423a25ac1ab38814861a63c747567877929497fe033d4e` | fonct |
| 98 | `recipes/netherworker/trip5.json` | `72fc2bed8997aea8702cb68753f4493f37936997625ee7af6d45511900fdb94e` | `fb0202ebf7a5947eedc8484ea703ebf86fa8f7a424e2cf459245b788cebe62da` | fonct |


---

## Annexe B — le script de rejeu (lecture seule, c'est la commande du §7.1)

À lancer depuis la racine du port. Il n'écrit rien : il lit, rejoue `upgrade_loot` sur le dump, compare,
et sort `0` si les 146 sont sémantiquement égaux. Sort `1` en nommant le fichier et le chemin JSON du
premier écart.

```sh
cd /home/zaccou/opencode-server/workspace/port-minecolonies && python3 - <<'PY'
import json, os, sys

PORT = "data/minecolonies/loot_table"
DG   = "../minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/loot_tables"
for d in (PORT, DG):
    if not os.path.isdir(d):
        sys.exit("dossier absent : %s (lancer depuis la racine du port)" % d)

# --- rejeu de crates/horizon-port-pack/src/carry.rs:459-602 (upgrade_loot et ses aides) ---
def rename_kind(v, key):
    if isinstance(v, dict) and "type" not in v and key in v:
        v["type"] = v.pop(key)

def type_number(v):
    if not isinstance(v, dict):
        return
    if "type" not in v and "min" in v and "max" in v:
        v["type"] = "minecraft:uniform"
    k = (v.get("type") or "").removeprefix("minecraft:")
    for key in {"uniform": ("min", "max"), "binomial": ("n", "p")}.get(k, ()):
        if key in v:
            type_number(v[key])

def type_function_numbers(f):
    k = (f.get("type") or "").removeprefix("minecraft:")
    def each(lst, key):
        for x in f.get(lst) or []:
            if isinstance(x, dict) and key in x:
                type_number(x[key])
    if k == "set_stew_effect":   each("effects", "duration")
    elif k == "set_attributes":  each("modifiers", "amount")
    elif k == "set_enchantments":
        for lvl in (f.get("enchantments") or {}).values(): type_number(lvl)
    elif k == "limit_count":
        lim = f.get("limit")
        if isinstance(lim, dict):
            for key in ("min", "max"):
                if key in lim: type_number(lim[key])
    else:
        key = {"set_count": "count", "enchanted_count_increase": "count", "set_damage": "damage",
               "enchant_with_levels": "levels", "set_ominous_bottle_amplifier": "amplifier"}.get(k)
        if key and key in f: type_number(f[key])

def upgrade_condition(c):
    rename_kind(c, "condition")
    if isinstance(c.get("term"), dict):  upgrade_condition(c["term"])
    if isinstance(c.get("terms"), list):
        for t in c["terms"]: upgrade_condition(t)

def upgrade_loot(v):
    if isinstance(v, list):
        for x in v: upgrade_loot(x)
        return
    if not isinstance(v, dict):
        return
    for pool in v.get("pools") or []:
        for key in ("rolls", "bonus_rolls"):
            if isinstance(pool, dict) and key in pool: type_number(pool[key])
    if isinstance(v.get("conditions"), list):
        lst = v.pop("conditions")
        for c in lst: upgrade_condition(c)
        v["condition"] = lst[0] if len(lst) == 1 else {"type": "minecraft:all_of", "terms": lst}
    if isinstance(v.get("functions"), list):
        lst = v.pop("functions")
        for f in lst:
            rename_kind(f, "function"); type_function_numbers(f); upgrade_loot(f)
        v["modifier"] = lst
    if v.get("type") == "minecraft:loot_table" and "name" in v and "value" not in v:
        v["value"] = v.pop("name")          # horizon-world/src/loot.rs:2154
    for k in list(v):
        if k not in ("condition", "modifier"):
            upgrade_loot(v[k])

# --- comparaison : cles, longueur des listes, ordre positionnel, type de nombre strict ---
def walk(a, b, path, out):
    if type(a) is not type(b):
        out.append((path, a, b)); return
    if isinstance(a, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a:   out.append((path + "/" + k, "<absent>", b[k]))
            elif k not in b: out.append((path + "/" + k, a[k], "<absent>"))
            else: walk(a[k], b[k], path + "/" + k, out)
    elif isinstance(a, list):
        if len(a) != len(b): out.append((path + " (longueur)", len(a), len(b)))
        for i in range(min(len(a), len(b))): walk(a[i], b[i], path + "/" + str(i), out)
    elif a != b:
        out.append((path, a, b))

def rels(root):
    out = set()
    for base, _, files in os.walk(root):
        for f in files:
            if f.endswith(".json"):
                out.add(os.path.relpath(os.path.join(base, f), root))
    return out

port, dg = rels(PORT), rels(DG)
missing, extra = sorted(dg - port), sorted(port - dg)
bad, same = [], 0
for rel in sorted(port & dg):
    dump = json.load(open(os.path.join(DG, rel)))
    upgrade_loot(dump)
    ours = json.load(open(os.path.join(PORT, rel)))
    diffs = []
    walk(dump, ours, "", diffs)
    if diffs: bad.append((rel, diffs))
    else:     same += 1

print("fichiers   port=%d datagen=%d" % (len(port), len(dg)))
print("manquants  %d %s" % (len(missing), missing))
print("surnumeraires %d %s" % (len(extra), extra))
print("semantiquement egaux  %d" % same)
print("ecarts reels  %d" % len(bad))
for rel, diffs in bad:
    print("\n== %s : %d ecart(s)" % (rel, len(diffs)))
    for p, a, b in diffs[:10]:
        print("   %s\n     datagen: %r\n     port   : %r" % (p, a, b))
sys.exit(0 if not (missing or extra or bad) else 1)
PY
```

Sortie mesurée le 18/11/2026 sur l'état **commité** (celui qui juge la conversion) :

```
fichiers   port=146 datagen=146
manquants  0 []
surnumeraires 0 []
semantiquement egaux  146
ecarts reels  0
```

et sur l'arbre courant, où le correctif du §4 est déjà appliqué :

```
fichiers   port=146 datagen=146
manquants  0 []
surnumeraires 0 []
semantiquement egaux  145
ecarts reels  1

== blocks/composted_dirt.json : 2 ecart(s)
   /pools/0/entries/0/children/0/condition/predicate
     datagen: {'enchantments': [{'enchantment': 'minecraft:silk_touch', 'levels': {'min': 1}}]}
     port   : '<absent>'
   /pools/0/entries/0/children/0/condition/type
     datagen: 'minecraft:match_tool'
     port   : 'minecraft:tool/can_silk_touch'
```

Ce second écart est **le but** : c'est le seul endroit où le port doit s'écarter du dump pour être lu
par le moteur. Le script sort `1` dans cet état, et c'est normal — un `0` sur l'arbre courant voudrait
dire que le correctif a été annulé.

---

## Annexe C — les 48 fichiers identiques à l'octet

Aucun d'eux ne porte de condition, de fonction, ni de table imbriquée : rien à convertir, et la
convention d'écriture du port reproduit le dump exactement. Ils sont la preuve directe que l'écart des
98 vient de la forme et non du writer.

```
blocks/farmland.json              blocks/floodedfarmland.json
entities/amazon.json              entities/amazonspearman.json
entities/amazonchief.json         entities/archerbarbarian.json
entities/archermummy.json         entities/archerpirate.json
entities/barbarian.json           entities/chiefbarbarian.json
entities/chiefpirate.json         entities/drownedarcherpirate.json
entities/drownedchiefpirate.json  entities/drownedpirate.json
entities/mummy.json               entities/norsemenarcher.json
entities/norsemenchief.json       entities/pirate.json
entities/shieldmaiden.json
fisherman/bonus1.json             fisherman/bonus2.json
fisherman/bonus3.json             fisherman/bonus4.json
fisherman/bonus5.json
miner/lucky_ore1.json             miner/lucky_ore2.json
miner/lucky_ore3.json             miner/lucky_ore4.json
miner/lucky_ore5.json
recipes/gravel.json               recipes/glass_bottle.json
recipes/large_bottle.json         recipes/string/dirt.json
recipes/string/gravel.json        recipes/string/sand.json
recipes/string/soul_sand.json     recipes/iron/dirt.json
recipes/iron/gravel.json          recipes/iron/sand.json
recipes/iron/soul_sand.json       recipes/diamond/dirt.json
recipes/diamond/gravel.json       recipes/diamond/sand.json
recipes/diamond/soul_sand.json    recipes/flint/dirt.json
recipes/flint/gravel.json         recipes/flint/sand.json
recipes/flint/soul_sand.json
```

---

## Annexe D — ce sur quoi j'ai mesuré

- Port : `data/minecolonies/loot_table/**` tel qu'il est dans l'arbre de travail le 18/11/2026.
- Dump : `minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/loot_tables/**`,
  sources Java de référence dans `minecolonies-src/src/main/java/com/minecolonies/core/generation/`.
- Moteur : `/workspace/horizon` (clone `arismoko/horizon`, `git log -1` =
  `3540b64b6ec1204164bb051862c4f2f22eb2608c`, 15/11/2026 02:03). Le mod épingle `db7638b30c…` dans
  `horizon-mod.toml:18`, qui est l'empreinte de l'asset SDK, pas un commit de ce clone : les lignes citées
  sont celles de `3540b64`. Si le pin changeait, `carry.rs:459-602` et `items.rs:2046-2125` sont les deux
  endroits à re-vérifier en premier.
