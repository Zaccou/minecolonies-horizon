# LOOT_FORMAT — ce que le moteur Horizon lit dans une table de butin

**Réponse en une phrase : le rapport `CONTENU_barrackstower.md` a raison sur le fond et se trompe sur
l'étendue — dans un élément de `conditions` le moteur lit bien `type`, jamais `condition`, et 66 des 83
tables de blocs ne lâchent donc rien ; mais ce n'est ni « les 146 tables » (84 en portent une, 62 n'en
portent aucune) ni le seul défaut de forme : `conditions` (pluriel), `functions` et `name`
des entrées `loot_table` ne sont pas lus non plus, et même réécrits `set_nbt` (310) / `copy_name` (53)
restent des no-ops parce que le moteur ne les implémente pas.**

Racine des citations : `/workspace` (conteneur). Côté hôte : `/home/zaccou/opencode-server/workspace/...`.
Le fork du moteur est `/workspace/horizon` (c'est lui que le port déclare : `horizon-mod.toml` →
`[native] horizon = "db7638b30c531c7f8004fdc5b6946de468db7aac"`) ; `horizon-se` est l'upstream et porte la
même logique, aux mêmes endroits à quelques lignes près (cité plus bas quand la ligne diffère).

---

## 1. Preuves : le code qui décide

### 1.1 Chemin « butin de bloc » — `horizon-items` (c'est celui de la casse d'un bloc)

`game/blocks/spill.rs:1118-1137` (`roll_block_loot`) → `Items::block_drops` (`items.rs:1538`) →
`block_drops_raw` (`loot_query.rs:83`) → `LootContext::evaluate` (`items.rs:1885`).

| Décision | Endroit |
| --- | --- |
| une **pool** dont les conditions sont fausses est sautée (aucun tirage) | `crates/horizon-items/src/items.rs:1889-1891` (`if !ctx.conditions(pool, random) { continue; }`) |
| l'évaluateur **lit** `condition` (objet) **et** `conditions` (liste) sur une pool / une entrée | `items.rs:2173-2184` |
| chaque entrée `conditions` est dispatchée sur **`o.get("type")`** | `items.rs:2054` |
| une sorte inconnue vaut **faux** | `items.rs:2170` (`_ => false,`) |
| `survives_explosion` est implémenté (donc la sorte attendue est bien un `type`) | `items.rs:2059-2061` |
| `match_tool` lit `predicate.items` et `predicate.predicates.minecraft:enchantments` | `items.rs:2090-2115` |
| une condition de mod passe par le hook, sans écouteur elle vaut faux | `items.rs:2162-2169` |
| les **fonctions** sont lues dans `modifier`, pas dans `functions` | `items.rs:1902-1903` (pool), `:2207` (entrée), `:2338` (table imbriquée) |
| dans une fonction, `type` **ou** `function` sont acceptés | `items.rs:2362` (`f["type"].as_str().or(f["function"].as_str())`) |
| une entrée `minecraft:loot_table` lit sa cible dans **`value`**, pas dans `name` | `items.rs:2318` (`match &entry["value"]`) |
| `minecraft:set_nbt`, `minecraft:copy_name`, `minecraft:looting_enchant` ne sont dans **aucun** bras | bras de `modifiers` à partir de `items.rs:2352` (à comparer aux 456 fonctions du port) |

Conséquence exacte sur le fichier cité par le rapport :
`{"condition": "minecraft:survives_explosion"}` → `o.get("type")` = `None` → `""` → `_ => false`
(`items.rs:2054` puis `:2170`) → `conditions()` rend faux (`:2183`) → `evaluate` fait `continue`
(`:1889`) → **la pool entière est sautée, même à la main, sans explosion**. Le rapport cite `:2102` :
c'est la mauvaise ligne (2102 est dans `match_tool`), la bonne est **`:2170`**.

Upstream (`horizon-se`) : mêmes décisions dans `crates/horizon-items/src/items/loot_conditions.rs:35-46`
(la liste `conditions` et la clé `condition` sont lues, commentaire « old pack data writes instead ») et
`crates/horizon-items/src/items.rs:2091` / `:2205`.

### 1.2 Chemin « coffre / pêche » — `horizon-world`

Les coffres (`game/world/container_loot.rs:321`, `loot.roll_container_with`) et la pêche
(`game/items/fishing.rs:31-51`, `loot.roll`) passent par `crates/horizon-world/src/loot.rs` :

| Décision | Endroit |
| --- | --- |
| une pool n'est conditionnée que par la clé **`condition`** (singulier) | `loot.rs:2031` |
| une entrée aussi : **`condition`** seulement | `loot.rs:2084` |
| une fonction aussi : **`condition`** seulement | `loot.rs:1467` |
| les fonctions sont lues dans **`modifier`** et dispatchées sur **`type`** | `loot.rs:2042` / `:1477` |
| une entrée `loot_table` lit **`value`** | `loot.rs:2154` |
| la sorte de condition se lit sur **`c["type"]`** | `loot.rs:1357` |

Donc sur ce chemin une liste `conditions` **n'est pas vue du tout** : la condition est ignorée (donc
toujours vraie), ce qui rend les tables de coffre **trop généreuses** au lieu de muettes.

### 1.3 Le chargeur ne normalise rien

`loot/load_resources.rs:56-70` : chaque fichier est `serde_json::from_slice` tel quel puis rangé sous
`<ns>:<chemin>`. Aucune réécriture de clé. Le contrôle de contenu du paquet ne regarde que le **chemin** :
`crates/horizon-mod-package/src/content.rs:3522-3524` (`check_path("data/ruby/loot_table/blocks/a.json")`).
Aucun validateur de schéma : une table mal formée se charge sans un mot.

### 1.4 Le convertisseur du moteur décrit lui-même la bonne forme

`crates/horizon-port-pack/src/carry.rs` (le convertisseur Java → 26.3 du moteur) :

| Règle | Endroit |
| --- | --- |
| `conditions` (liste) → `condition` (objet unique ; plusieurs → `minecraft:all_of`) | `:472-479` |
| `functions` (liste) → `modifier` | `:480-487` |
| `condition` (sorte) → `type` | `:580-587` (`rename_kind`) et `:590-591` (`upgrade_condition`) |
| `function` (sorte) → `type` | `:482` (`rename_kind(f, "function")`) |
| une table déjà en forme 26.3 n'est pas touchée | `:2226-2229` (test) |
| ce que le convertisseur **écrit** pour un bloc : `"condition": {"type": "minecraft:survives_explosion"}` | `:1368-1376` |

Et le gabarit de contenu du moteur :
`crates/cargo-horizon-mod/template/content/loot.json:5` → `"condition": { "type": "minecraft:survives_explosion" }`.

**Conclusion du §1 : la forme attendue est `condition` (singulier), `type` (sorte), `modifier` (fonctions),
`type` (sorte de fonction), `value` (cible d'une table imbriquée).**

---

## 2. Ce que portent réellement les 146 tables

Mesuré sur `data/minecolonies/loot_table/**` (146 fichiers JSON) :

| Mesure | Valeur |
| --- | --- |
| tables | **146** — 83 `blocks/`, 2 `chests/`, 18 `entities/`, 9 `fisherman*`, 5 `miner/`, 29 `recipes/` |
| fichiers portant une liste `"conditions"` | **84** (87 listes : 65 sur une pool, 22 sur une entrée, 0 sur une fonction) |
| listes `conditions` à plus d'un élément | **0** (toutes à exactement 1) |
| occurrences de `"condition":` | **89** = 87 éléments de liste + 2 termes d'un `any_of` |
| objets de condition portant **`"type"`** | **0** |
| `"condition": { … }` (clé singulière au niveau pool/entrée) | **0** |
| occurrences de `"type": "minecraft:survives_explosion"` | **0** |
| fichiers portant `"modifier"` | **0** |
| fichiers portant `"functions"` | **81** (452 listes, 456 objets fonction, tous clé `"function"`) |
| entrées `minecraft:loot_table` | **6**, toutes avec `"name"` (jamais `value`), dans 4 fichiers |

Sortes de conditions (87) : `survives_explosion` 66, `block_state_property` 15, `random_chance` 4,
`match_tool` 1, `any_of` 1 (+ dans cet `any_of` : `minecolonies:entity_in_biome_tag` et
`minecolonies:research_unlocked`, qui n'ont aucun écouteur dans le port).

Sortes de fonctions (456) : `set_nbt` 310 (12 fichiers), `set_count` 74, `copy_name` 53 (53 fichiers),
`apply_bonus` 15, `set_name` 2, `looting_enchant` 2 (1 fichier).

Un générateur Rust, `src/generation/loot.rs`, réécrit ces tables et les compare aux fichiers livrés
(`matches_delivered`, `src/generation/mod.rs:244-254`) ; il écrit exactement la forme 1.20.1 :
`("conditions", …)` `:139` et `:222`, `("functions", …)` `:142` et `:228`,
`("condition", s(…))` `:272`/`:278`/`:296`/`:321`/`:567-576`, `("function", s(…))`
`:238`/`:254`/`:308`/`:328`/`:336`/`:344`/`:1130`, et `("name", s(name))` dans `table_ref` `:200`.

---

## 3. Verdict et étendue exacte des dégâts

**Forme fausse** (les deux clés à la fois). Dégâts, par chemin d'évaluation (lecture du code, pas une
exécution — cf. §6) :

1. **66 des 83 tables de blocs ne lâchent rien du tout** — toutes celles dont la pool porte
   `survives_explosion` (53 huttes + 2 carrières + portes, bannières, panneau, postbox, stash, rack…).
   La liste mesurée est exactement celle des tables `blocks/*.json` à condition de pool.
   Les 17 survivantes : `farmland`, `floodedfarmland` et les 15 cultures.
2. **Les 15 cultures lâchent toujours la mauvaise branche** : `bell_pepper.json:8-38` (même schéma pour
   les 14 autres) est un `alternatives` dont la branche `age == 6` + `apply_bonus(fortune)` est
   conditionnée et la branche nue ne l'est pas. Le moteur saute la branche conditionnée → toujours
   1 item, **jamais le bonus de fortune**.
3. **`chests/supplycamp.json` et `chests/supplyship.json` seraient trop généreux** si elles sont roulées
   par le chemin coffre (celui de `container_loot.rs:321`) : il ignore `conditions` → `random_chance 0.01`
   / `0.1` ne filtrent plus rien (le deployer de camp sortirait à tous les coups) ; et `functions` non lu
   → `set_count: 4` deviendrait 1. **Latent aujourd'hui** : aucun code du port ne nomme encore ces deux
   tables (seul `src/generation/loot.rs:501-505` les cite).
4. **`fisherman/treasure` est inatteignable** : `fisherman.json:13-33` porte un `any_of` (lui lu par le
   chemin pêche, mais avec des conditions de mod sans écouteur, donc faux). Latent : aucun appel du port
   ne roule `minecolonies:fisherman` (le chemin de pêche du jeu roule `minecraft:gameplay/fishing`).
5. **Les 6 entrées `minecraft:loot_table` (4 fichiers : `fisherman.json`, `fisherman/{junk,treasure,fish}.json`)
   ne produiraient rien** : le moteur lit `value`, le port écrit `name` → `nested()` sort sans rien
   (`items.rs:2318`, `loot.rs:2154`). C'est toute la chaîne de pêche qui serait vide, quel que soit le
   reste.
6. **Les 81 fichiers à `functions` perdent leurs fonctions**, sur les deux chemins (`modifier` non lu).

Récapitulatif honnête du « 146 » : 66 tables muettes **en jeu dès qu'un joueur casse un bloc** (c'est le
seul dégât immédiat, parce que la casse passe par le moteur et non par du code du port) ; 2 tables de
coffre et 1 entrée de pêche fausses mais pas encore branchées ; 15 cultures qui perdent leur branche
fortune ; 62 tables sans aucune condition, hors sujet pour cette clé (mais 81 fichiers perdent leurs
fonctions, quelle que soit la clé).

Le rapport `CONTENU_barrackstower.md` doit donc être corrigé sur trois points :
- `items.rs:2102` → **`items.rs:2170`** ;
- « les fonctions … donc `copy_name` passerait » est **faux** : la liste est lue dans `modifier`
  (`items.rs:1902`, `:2207`, `:2338`), et `copy_name` n'est implémenté nulle part dans le moteur ;
- « vrai des 146 tables » → **84** en portent une, et **66** seulement sont muettes.

---

## 4. Correctif exact (fichiers de contenu)

Script unique, à lancer **depuis la racine du port**, sans `--write` d'abord (il ne fait que compter),
puis avec `--write`. Il reproduit exactement le style des fichiers actuels (indentation 2, clés
triées sauf `type` en tête, pas de saut de ligne final) : les 48 tables sans rien à réécrire restent
**octet pour octet identiques**.

```python
#!/usr/bin/env python3
"""Réécrit les tables de butin du port dans la forme que lit Horizon 26.3.

    python3 loot_fix.py           # compte seulement
    python3 loot_fix.py --write   # applique
"""
import glob, json, sys

stats = {"condition_lists": 0, "condition_kind": 0, "function_lists": 0,
         "function_kind": 0, "nested_value": 0, "silk_touch": 0}

def key_order(d):
    keys = sorted(d)
    if "type" in d:                    # le style des fichiers : `type` d'abord
        keys.remove("type"); keys.insert(0, "type")
    return keys

def dump(v, depth=0):
    pad = "  " * depth
    if isinstance(v, dict):
        if not v: return "{}"
        body = ",\n".join(f'{pad}  {json.dumps(k)}: {dump(v[k], depth + 1)}'
                          for k in key_order(v))
        return "{\n" + body + "\n" + pad + "}"
    if isinstance(v, list):
        if not v: return "[]"
        return "[\n" + ",\n".join(f"{pad}  {dump(x, depth + 1)}" for x in v) + "\n" + pad + "]"
    return json.dumps(v, ensure_ascii=False)

def rewrite(v):
    if isinstance(v, list):
        return [rewrite(x) for x in v]
    if not isinstance(v, dict):
        return v
    # 1. "conditions": [c] -> "condition": c   (les 87 listes tiennent en un élément)
    if isinstance(v.get("conditions"), list):
        conds = v.pop("conditions")
        v["condition"] = conds[0] if len(conds) == 1 else {"type": "minecraft:all_of", "terms": conds}
        stats["condition_lists"] += 1
    # 2. "functions": [...] -> "modifier": [...]
    if isinstance(v.get("functions"), list):
        v["modifier"] = v.pop("functions")
        stats["function_lists"] += 1
    # 3. entrée minecraft:loot_table : "name" -> "value"
    if v.get("type") == "minecraft:loot_table" and "name" in v:
        v["value"] = v.pop("name")
        stats["nested_value"] += 1
    # 4. sorte de condition : "condition": id -> "type": id
    if isinstance(v.get("condition"), str) and "type" not in v:
        v["type"] = v.pop("condition")
        stats["condition_kind"] += 1
    # 5. sorte de fonction : "function": id -> "type": id
    if isinstance(v.get("function"), str) and "type" not in v:
        v["type"] = v.pop("function")
        stats["function_kind"] += 1
    # 6. l'unique match_tool du port (composted_dirt) : prédicat 1.20.1 -> condition nommée 26.3
    if v.get("type") == "minecraft:match_tool" and list(v.get("predicate") or {}) == ["enchantments"]:
        e = v["predicate"]["enchantments"]
        if (len(e) == 1 and e[0].get("enchantment") == "minecraft:silk_touch"
                and e[0].get("levels") == {"min": 1}):
            v.clear(); v["type"] = "minecraft:tool/can_silk_touch"
            stats["silk_touch"] += 1
    return {k: rewrite(x) for k, x in v.items()}

write = "--write" in sys.argv
changed = 0
for path in sorted(glob.glob("data/minecolonies/loot_table/**/*.json", recursive=True)):
    raw = open(path, encoding="utf-8").read()
    text = dump(rewrite(json.loads(raw)))
    if text != raw:
        changed += 1
        if write:
            open(path, "w", encoding="utf-8").write(text)
print(stats, "files:", changed, "written" if write else "dry-run")
```

Sortie attendue (mesurée en dry-run sur les 146 fichiers) :

```
{'condition_lists': 87, 'condition_kind': 89, 'function_lists': 452,
 'function_kind': 456, 'nested_value': 6, 'silk_touch': 1} files: 98 dry-run
```

**98 fichiers touchés** sur 146 ; les 48 autres restent identiques. Effet par règle :

| Règle | Objets réécrits | Fichiers concernés |
| --- | --- | --- |
| 1. `conditions` → `condition` | 87 listes | 84 |
| 2. `functions` → `modifier` | 452 listes | 81 |
| 3. `name` → `value` (entrée `loot_table`) | 6 | 4 |
| 4. `condition` → `type` (sorte) | 89 | 84 |
| 5. `function` → `type` (sorte) | 456 | 81 |
| 6. `match_tool` → `minecraft:tool/can_silk_touch` | 1 | 1 (`blocks/composted_dirt.json`) |

Exemple de sortie, `blocks/blockhutbarrackstower.json` (identique au gabarit du moteur) :

```json
{
  "type": "minecraft:block",
  "pools": [
    {
      "bonus_rolls": 0.0,
      "condition": { "type": "minecraft:survives_explosion" },
      "entries": [
        {
          "type": "minecraft:item",
          "modifier": [ { "type": "minecraft:copy_name", "source": "block_entity" } ],
          "name": "minecolonies:blockhutbarrackstower"
        }
      ],
      "rolls": 1.0
    }
  ],
  "random_sequence": "minecolonies:blocks/blockhutbarrackstower"
}
```

> ⚠️ Un `sed 's/"condition": "/"type": "/g; s/"function": "/"type": "/g'` ne ferait que les règles 4
> et 5 (89 + 456 remplacements) : il laisserait `conditions` (donc les coffres), `functions` (donc
> toutes les fonctions) et les 6 `name` de tables imbriquées. **Insuffisant.**

### 4.1 Le générateur doit suivre, sinon les tests du port échouent

`src/generation/loot.rs` régénère ces tables et les compare aux fichiers livrés
(`matches_delivered`, `src/generation/mod.rs:244-254`) : après réécriture des données, il doit écrire la
même forme, sinon `cargo test` rougit. Ancres exactes :

| Ligne | Maintenant | À écrire |
| --- | --- | --- |
| `:139` | `pairs.push(("conditions", arr(self.conditions.clone())))` | `("condition", <l'élément unique>)` (ou `all_of` si plusieurs) |
| `:142` | `pairs.push(("functions", …))` | `pairs.push(("modifier", …))` |
| `:222` | `push(&mut entry, "conditions", condition)` | `set(&mut entry, "condition", condition)` |
| `:228` | `push(&mut entry, "functions", function)` | `set(&mut entry, "modifier", function)` |
| `:238` `:254` `:308` `:328` `:336` `:344` `:1130` | `("function", s(…))` | `("type", s(…))` |
| `:272` `:278` `:296` `:321` `:567` `:572` `:576` | `("condition", s(…))` | `("type", s(…))` |
| `:200` (`table_ref`) | `("name", s(name))` | `("value", s(name))` |

Aucune entrée ne reçoit deux `when()` (mesuré : 2 appels `when` d'entrée, sur des entrées distinctes),
donc `set("condition", …)` suffit ; garder `all_of` pour le cas futur.

Assertions de tests à réécrire en même temps (elles codent la forme 1.20.1) :
`src/generation/loot.rs:1212` (`["functions"]`), `:1250` (`["functions"][0]["count"]`),
`:1418` (`["functions"][0]["tag"]`), `:1449-1453` (`["conditions"][0]["condition"]` et
`["functions"][1]["function"]`).

### 4.2 `verifier.py` a le même angle mort

`verifier.py:255-269` et `:403-404` contrôlent la clé **`functions`**, alors que le moteur lit
**`modifier`** (`items.rs:1902`, `:2207`, `:2338`) ; `verifier.py` n'inspecte jamais `modifier`. Après le
correctif il ne contrôlera donc plus aucune fonction. À réaligner sur `modifier` (et sur `value` pour les
entrées `loot_table`), sinon il valide une forme que le moteur ignore — exactement le défaut qu'il était
censé attraper.

---

## 5. Ce que ce correctif ne répare pas (mesuré, pas deviné)

1. **`minecraft:set_nbt` — 310 fonctions, 12 fichiers** (`recipes/enchanter1-5.json`,
   `recipes/netherworker/trip1-5.json`, `chests/supplycamp.json`, `chests/supplyship.json`) : aucun bras
   dans le moteur (ni `items.rs:2352`, ni `loot.rs:1475-1955`). Les 278 `StoredEnchantments` des
   livres d'enchantement, les 30 NBT de trophées (`damage-done`, `entity-type`) et les 2 `Placement`
   resteront perdus. 26.3 a supprimé `set_nbt` (remplacé par `set_components`/`set_custom_data`) : la
   conversion fidèle est un travail de contenu à part, pas un renommage.
2. **`minecraft:copy_name` — 53 fonctions, 53 fichiers** : pas implémenté non plus. Les huttes
   perdraient leur nom au ramassage. Aucun équivalent mécanique dans le moteur.
3. **`minecraft:looting_enchant` — 2 fonctions, `entities/pharao.json`** : nom 1.20.1 ; le moteur ne
   connaît que `minecraft:enchanted_count_increase` (`items.rs:2436`). Renommage faisable, à valider
   fonction par fonction.
4. **Les 2 conditions de mod** (`minecolonies:entity_in_biome_tag`, `minecolonies:research_unlocked`,
   `fisherman.json:20-25`) : aucun écouteur `LootCondition` dans le port (`horizon-mod.toml` ne déclare
   que `[[native.loop]] hut-tick`) → elles vaudront faux même après réécriture. Il faut un hook natif
   (`items.rs:2162-2169` / `loot.rs:1444-1449`), donc du code, pas du contenu.
5. **`minecraft:tool/can_silk_touch` n'existe que sur le chemin bloc** (`items.rs:2062`), pas dans
   `loot.rs` : si `composted_dirt` était un jour roulée par le chemin coffre/pêche, la condition vaudrait
   faux. Sans effet aujourd'hui (table de bloc).
6. **`copy_nbt`** (32 tables de bannière générées mais **non livrées**, `src/generation/loot.rs:1130`) :
   même famille que `copy_name`, non implémenté ; hors des 146 fichiers puisque ces tables ne sont pas
   dans `data/` (`data/minecraft/loot_table/` est vide).

---

## 6. Ce que je n'ai pas pu établir

- **Rien n'est prouvé par exécution.** Les règles interdisent `cargo` et `git` : je n'ai compilé ni lancé
  le jeu. « 66 tables ne lâchent rien » est une **simulation fidèle des branches lues** dans
  `items.rs:1885-1911`, `:2046-2172`, `:2173-2184`, `:2283-2339`, pas un cassage de bloc observé. Le
  correctif lui-même n'a été exécuté qu'en **dry-run** (lecture seule) ; ses comptes sont reproductibles
  par le script du §4.
- **Quel évaluateur sert quelles tables en jeu** : bloc → `items.rs` (prouvé, `spill.rs:1130`) ; coffre et
  pêche → `loot.rs` (prouvé, `container_loot.rs:321`, `fishing.rs:41-49`). Mais **aucun code du port ne
  roule encore** les tables de coffre, de pêche, de mineur ou de recette (seul `src/generation/loot.rs` les
  nomme ; `src/crafting/crafter.rs:200` ne fait que lire un champ `loot-table` de recette). Le dégât
  immédiat se limite donc aux 66 tables de blocs ; le reste est faux mais latent. Pour `miner/*`,
  `recipes/*` et `fisherman/bonus*`, je n'ai pas trouvé d'appel runtime du tout.
- **La cohérence générateur ↔ livré** : `src/generation/mod.rs:267` compte **141** tables
  `minecolonies/loot_table/` alors que **146** fichiers existent sur disque. Je n'ai pas identifié les 5
  fichiers d'écart (le dry-run n'en dépend pas : il part des fichiers).
- **Le build exact que charge le `.hmod`** : `horizon-mod.toml` épingle `db7638b30c…`, mais je n'ai pas
  vérifié que le binaire de test du port embarque ce commit plutôt qu'un autre ; la logique de butin est
  identique dans `horizon` et `horizon-se`, donc la conclusion ne dépend pas de ce choix.
- **Le devenir de `set_nbt`** : je n'ai pas cherché si un hook natif (`LootFunction`) pourrait le couvrir
  dans ce fork ; je constate seulement qu'aucun chemin du moteur ne le lit aujourd'hui.
