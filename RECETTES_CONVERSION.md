# Conversion des recettes — mesure du 17/11/2026

Mission : lancer `convertir_recettes.py`, vérifier sa sortie au lieu de la croire, et mesurer si les
recettes obtenues sont réellement utilisables. **Aucune compilation** (c'est l'orchestrateur), aucun
`cargo`, aucune écriture hors des recettes et de ce rapport.

Une surprise mesurée dès la première commande, et elle change la lecture de tout le reste : **les
fichiers présents avant la mission n'étaient pas convertis.** Ils portaient les bons noms, mais le
format 1.20.1 mot pour mot. C'est donc bien la **première exécution** du script, pas une relance.

---

## 1. État avant / après

| mesure | avant | après |
|---|---:|---:|
| `data/minecolonies/recipe/*.json` | **154** | **154** |
| dont au format 26.3 (`"id"`, ingrédient chaîne) | **0** | **154** |
| dont encore au format 1.20.1 (`{"item": …}`, `result.item`) | **154** | **0** |
| `recettes-custom/*.json` | 4 | 4 |
| JSON lisibles (Python `json`) | 154 | **154 / 154** |
| fichiers identiques octet pour octet avant/après | — | **0** |

Avant, `data/minecolonies/recipe/apple_pie.json` contenait encore
`"ingredients": [{"item": "minecolonies:durum"}, …]` et `"result": {"item": "minecolonies:apple_pie"}`
(SHA `72a8e6ae…`), c'est-à-dire la **copie verbatim** livrée avec le lot « 86 blocs, items, recettes »
(horodatage 16/11 18:13), pas une conversion. Après : `"minecolonies:durum"` et `{"id": …}`
(SHA `34166a4f…`). Les 154 fichiers ont été réécrits — aucun n'est resté identique, ce qui prouve que
le script a bien retravaillé la totalité et qu'il ne s'est pas contenté de réécrire à l'identique.

Empreinte de l'ensemble produit (154 fichiers triés, SHA des SHA) :
`4e60deb4a43266712a2f2bc5320b146520ac5e15070881b2dcbb09614a4681b2` — 628 Ko.

## 2. Ce que le script lit, écrit et parque (relu avant de lancer)

| | chemin | lignes |
|---|---|---|
| lit | `minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes/*.json` | 43-45, 181 |
| écrit | `data/minecolonies/recipe/*.json` — **après avoir supprimé tous les `.json` présents** | 172-173, 195 |
| parque | `recettes-custom/*.json` — **après suppression aussi** | 174-175, 198 |
| écrit | `MANQUANTS.md` | 319 |

Le script ne touche à **rien d'autre** : ni `assets/`, ni `src/`, ni `lang`. Trois transformations
seulement (docstring lignes 9-22) : dossier `recipe` au singulier, `result.item` → `result.id`,
ingrédient `{"item"|"tag"}` → `"id"|"#tag"`, plus un renommage vanilla `minecraft:chain` →
`minecraft:iron_chain` (table `IDS_RENOMMES`, ligne 62).

## 3. Sortie complète du lancement

```
158 recettes lues dans la source
    88  minecraft:crafting_shaped
    46  minecraft:crafting_shapeless
     7  minecraft:smelting
     6  minecraft:campfire_cooking
     6  minecraft:smoking
     3  minecolonies:composting
     1  minecraft:blasting
     1  minecolonies:zero_waste
154 portées dans data/minecolonies/recipe/
4 mises de côté dans recettes-custom/ (serialiseur absent)
```

Code de sortie 0. Comptes vérifiés indépendamment du script :

- source : `ls …/minecolonies/recipes/*.json | wc -l` → **158** ;
- sortie : `ls data/minecolonies/recipe/*.json | wc -l` → **154** ;
- parquées : `ls recettes-custom/*.json | wc -l` → **4** ;
- 158 = 154 + 4, aucun fichier perdu ;
- types du dossier chargé : **6 distincts, tous dans `TYPES_VANILLE` (ligne 50), 0 inconnu** — 88 + 46 +
  7 + 6 + 6 + 1 = 154 ;
- `python3 verifier_recettes.py` (le vérificateur du port, qui relit les 154 et contrôle forme, `type`,
  `result`, ingrédients, renommages) : **154 recettes lues, 0 problème(s)**.

## 4. Les cinq recettes tirées au hasard, comparées à la source

Tirage reproductible : `random.seed(20261117)`, `random.sample` sur les 154 noms. Les cinq tombées :

| # | recette | type | verdict |
|---|---|---|---|
| 1 | `blockhutcowboy` | `crafting_shaped` | **concorde** |
| 2 | `baked_cake_campfire_cooking` | `campfire_cooking` | **concorde** |
| 3 | `blockhutminer` | `crafting_shaped` | **concorde** |
| 4 | `blockhutgraveyard` | `crafting_shaped` | **concorde** |
| 5 | `blockhutlibrary` | `crafting_shaped` | **concorde** |

### 4.1 `blockhutcowboy`
Source `…/recipes/blockhutcowboy.json` (datagen : `DefaultRecipeProvider.java:81`
`registerHutRecipe1(consumer, ModBlocks.blockHutCowboy, Items.BEEF)` → gabarit `XTX/XBX/XXX` lignes
284-297). Ingredient `B` = `minecraft:beef`, `T` = `structurize:sceptergold`, `X` =
**tag** `minecraft:planks` ; motif `XTX/XBX/XXX` ; résultat `minecolonies:blockhutcowboy`, count absent
donc 1 ; `show_notification: true` ; `category: misc`.
Sortie : `"B": "minecraft:beef"`, `"T": "structurize:sceptergold"`, `"X": "#minecraft:planks"`,
`"result": {"id": "minecolonies:blockhutcowboy"}`, motif et `show_notification` intacts. **Concorde** —
seul le tag a changé de forme (`{"tag": …}` → `"#…"`), aucun id déplacé.

### 4.2 `baked_cake_campfire_cooking`
Source `…/recipes/baked_cake_campfire_cooking.json` (`DefaultRecipeProvider.java:520-523` :
`campfireCooking(Ingredient.of(ModItems.cakeBatter), FOod, Items.CAKE, 0.35f, 600)`). Ingredient
`{"item": "minecolonies:cake_batter"}`, `result: "minecraft:cake"` (chaîne nue), `cookingtime: 600`,
`experience: 0.35`, `category: food`.
Sortie : `"ingredient": "minecolonies:cake_batter"`, `result` laissé en chaîne nue
`"minecraft:cake"`, `cookingtime: 600`, `experience: 0.35` inchangés. **Concorde** — et confirme les
trois valeurs de la ligne Java : 0,35 d'expérience, 600 ticks, gâteau en sortie.

### 4.3 `blockhutminer`
Source `…/recipes/blockhutminer.json` (`DefaultRecipeProvider.java:98`,
`Items.WOODEN_PICKAXE`). `B` = `minecraft:wooden_pickaxe`, `T` = `structurize:sceptergold`,
`X` = tag `minecraft:planks` ; motif `XTX/XBX/XXX` ; résultat `minecolonies:blockhutminer`.
Sortie : mêmes trois ingrédients en chaînes (`"#minecraft:planks"` pour X), `{"id": …}`, motif intact.
**Concorde**.

### 4.4 `blockhutgraveyard`
Source `…/recipes/blockhutgraveyard.json` (`DefaultRecipeProvider.java:128-136`, écrit à la main :
`X` = `Items.STONE`, `B` = `Items.BONE`, `T` = build tool). Ici `X` est un **item**, pas un tag — bon
cas de contrôle pour la branche `{"item": …}`. Sortie : `"X": "minecraft:stone"`,
`"B": "minecraft:bone"`, `"T": "structurize:sceptergold"`, `{"id": "minecolonies:blockhutgraveyard"}`,
`pattern` `XTX/XBX/XXX` intact. **Concorde**.

### 4.5 `blockhutlibrary`
Source `…/recipes/blockhutlibrary.json` (`DefaultRecipeProvider.java:94`, `Items.BOOK`).
`B` = `minecraft:book`, `T` = `structurize:sceptergold`, `X` = tag `minecraft:planks` ; résultat
`minecolonies:blockhutlibrary`. Sortie : `"minecraft:book"`, `"structurize:sceptergold"`,
`"#minecraft:planks"`, `{"id": …}`, motif identique. **Concorde**.

**Cinq sur cinq.** Le tirage a ramené quatre gabarits de hutte et une cuisson ; comme il ne couvrait
aucun `count > 1` ni résultat à plusieurs exemplaires, la vérification a été étendue à **toutes** les
recettes (§5) plutôt que de s'arrêter là.

## 5. Vérification des 154, pas seulement des 5

Script de contrôle écrit pour la mission (`/tmp/check_recettes.py`, hors du dépôt) : il canonise la
source 1.20.1 et la sortie 26.3 dans une forme unique, puis compare **tous** les champs, clé par clé.

- champs comparés : `type`, `category`, `group`, `show_notification`, `experience`, `cookingtime`,
  `pattern`, **l'ensemble des clés du fichier** (aucune clé ajoutée ni perdue) ;
- `key` (façonnées), `ingredients` (sans forme), `ingredient` (cuissons) : chaque ingrédient, dans
  l'ordre, tag et id compris ;
- `result` : id **et** `count` (absent = 1).

**154 / 154 conformes, 0 écart.** Les seules différences admises sont les trois du script ; aucune
autre n'a été trouvée.

Branches réellement exercées par ces données, pour savoir ce qui a été testé et ce qui ne l'a pas été :

| transformation | occurrences mesurées |
|---|---:|
| ingrédient `{"item": X}` → `"X"` | 398 |
| ingrédient `{"tag": T}` → `"#T"` | 73, réparties sur 69 recettes |
| ingrédient en liste `["id", …]` (alternatives) | **0** — branche du script jamais empruntée par ce jeu de données |
| `result.item` → `result.id` | 154 |
| renommage `minecraft:chain` → `minecraft:iron_chain` | 4 recettes (`chainmailboots`, `chainmailchestplate`, `chainmailhelmet`, `chainmailleggings`) ; 4 occurrences en sortie, **0 `minecraft:chain` restant** |
| `result.count > 1` conservé | 34 recettes, dont `blockwaypoint` (16), `colonysign` (6), `large_empty_bottle` (4), `butter` (3) |

## 6. Les quatre types maison parqués

Deux serialiseurs que **personne n'enregistre côté Horizon** (le Java les déclare dans
`ModRecipeSerializerInitializer.java:21` pour `composting` et `:24` pour `zero_waste`). Ils sont hors du
dossier lu par le moteur.

Une réserve mesurée sur la raison écrite dans le script : il affirme qu'un `type` inconnu est **fatal**
et fait refuser toute la table (`crafting.rs:1622-1632`, message construit par
`crafting/mod_kinds.rs:24-43`). Vérifié, et la réponse dépend du chargeur :

| clone de l'API sur la machine | ce qu'il fait d'un `type` maison |
|---|---|
| `/workspace/horizon` @ `3540b64b` | **ne refuse pas** : le type passe par `custom_type()` (`crafting.rs:1248-1252`) puis `crafting.rs:1637-1641`, la recette est gardée en `by_type` puis `continue` — elle n'est simplement jamais cuisinée/craftée. `from_resolved` va de la ligne 1606 à 1909 et n'a **aucun** `Err`, `bail!`, `ensure!` ni `?`. |
| `/workspace/horizon-e` @ `964fd4c1` | **refuse** : `crafting/mod_kinds.rs:24-44` `recipe_type` rend « recipe …, unregistered recipe serializer minecolonies:composting » (message ligne 39), exactement celui que cite le script. Ce clone a la constante `VANILLA_RECIPE_SERIALIZERS` (`crafting.rs:1216`), l'autre a `VANILLA_RECIPE_TYPES` (`crafting.rs:1211`). |

Autrement dit : la phrase du script est vraie pour l'un des deux chargeurs présents sur la machine et
fausse pour l'autre. Le parking reste la bonne décision dans les deux cas — mais pour deux raisons
différentes : refus de chargement dans un cas, **recette inerte** dans l'autre. La justification
écrite dans `MANQUANTS.md` (généré par le script, non corrigé ici puisque je n'édite pas le script)
n'est donc exacte que pour un chargeur sur deux.

| fichier | type | ce qui empêche la conversion | où |
|---|---|---|---|
| `compostables.json` | `minecolonies:composting` | ingrédients qui ne sont pas des items : `{"type": "minecolonies:food", "min-saturation": 0.5}`, `{"type": "minecolonies:plant"}`, plus un tag ; le sens vient de `strength: 4` | `recettes-custom/compostables.json` |
| `compostables_poor.json` | `minecolonies:composting` | idem, filtres `max-saturation` / `min-saturation`, `strength: 2` | `recettes-custom/compostables_poor.json` |
| `compostables_rich.json` | `minecolonies:composting` | idem, `min-saturation: 1.0`, `strength: 8` | `recettes-custom/compostables_rich.json` |
| `soy_milk.json` | `minecolonies:zero_waste` | hérite de `ShapelessRecipe` mais garde une sémantique propre (`ZeroWasteRecipe.java:38`, `:60`) : le contenant n'est pas consommé — un `crafting_shapeless` perdrait cette règle | `recettes-custom/soy_milk.json` |

Pourquoi « parqué » et pas « converti » : aucun des six types vanilla du chargeur ne décrit leur
sémantique, et **le port n'enregistre aucun `CraftingRecipeHandler`** pour ces deux serialiseurs
(`grep -rn "composting\|zero_waste" src horizon-mod.toml data` → 0 occurrence hors `recettes-custom/`).
Les charger demande d'en écrire un en Rust, puis de les déplacer dans `data/minecolonies/recipe/`. Les
trois `composting` ne sont de toute façon pas exprimables en recette vanilla : leurs entrées sont des
**prédicats** (nourriture dont la saturation est dans un intervalle, plante, tag), pas des items.

Fidélité des copies (rien n'a été renommé ni reformaté) :

| fichier | SHA-256 sortie | SHA-256 source |
|---|---|---|
| `compostables.json` | `9c4ddabfc003be20cfb90d675aea165b74ee33893e2dc0ede889b82c1e62d055` | identique |
| `compostables_poor.json` | `240cda87f036416b4318b4453a82f08eaaed3a1310a5e7f56fdf33e83588e6f5` | identique |
| `compostables_rich.json` | `21b1f04bd4f202f6014261c1b3e4cc659af25c4a6aafc5df4871476f84e85ffc` | identique |
| `soy_milk.json` | `8abf737833e2bb3ee36a8a966774081bd9cad981bad68180c0d7622f16e8dfc4` | identique |

## 7. Les ingrédients cités existent-ils ? — la mesure qui dit si c'est utilisable

Méthode, sans faire confiance au script (`MANQUANTS.md` ne couvre que `minecolonies:` et les tags) :

- ids cités : **tous** les ingrédients (`key`, `ingredients`, `ingredient`) **et** les résultats des
  154 recettes → **229 items** et **9 tags** ;
- univers du port : `data/minecolonies/horizon/item/*.json` + `data/minecolonies/horizon/block/*.json`
  déclarant un item (`"item"` ≠ `false`) → **185 ids `minecolonies:` à 16:40** (147 à 16:20 : d'autres
  agents en ajoutent en parallèle — le résultat orphelin ne change pas entre les deux mesures) ;
  sur ces 185, **145 sont cités** par une recette et 40 ne le sont pas ;
- univers vanilla 26.3 : `assets/minecraft/items/*.json` du client jar du build pinné
  (`/workspace/horizon/.local/minecraft/26.3/jars/client.jar`) → **1658 ids** ; tags vanilla :
  `data/minecraft/tags/item/*.json` du même jar → **236 tags** ;
- tags du port : `data/minecolonies/tags/{item,items}/**`, `data/minecraft/tags/{item,items}/**` → **74**.

Répartition des ids cités : 145 `minecolonies:`, 82 `minecraft:`, 2 `structurize:`.

### La liste exacte des ids qui n'existent nulle part

**Items (3) :**

| id cité | recettes | pourquoi il n'existe pas |
|---|---:|---|
| `minecraft:grass` | 1 (`doublegrass`) | renommé **`minecraft:short_grass`** en 1.20.3 ; le jar 26.3 contient bien `short_grass`, `tall_grass`, `grass_block`, et **aucun** `grass` |
| `structurize:sceptergold` | **70** | item du mod **Structurize**, absent du port (`data/` ne déclare que `minecolonies` et `minecraft`) ; c'est le `buildTool` importé `com.ldtteam.structurize.items.ModItems.buildTool` (`DefaultRecipeProvider.java:28`) |
| `structurize:shapetool` | 1 | même mod, même absence |

**Tags (2) :**

| tag cité | recettes | pourquoi il n'existe pas |
|---|---:|---|
| `#forge:chests` | 4 | namespace de tags de **Forge** ; Horizon 26.3 n'en définit aucun (ses conventions sont en `c:`) |
| `#forge:ingots/gold` | 1 | idem |

**Aucun id `minecolonies:` n'est orphelin : 145 cités, 145 déclarés** (mesuré deux fois, à 16:20 sur 147
déclarations et à 16:40 sur 185 — l'ajout d'items par d'autres sessions ne change pas la conclusion).
Les 82 ids `minecraft:` sont tous dans l'univers vanilla sauf `grass`. Le tag `minecolonies:rawmeat` et
les six tags `minecraft:` cités (`planks`, `wool`, `boats`, `fishes`, `wooden_doors`, `wooden_slabs`)
existent bien.

### Ce que ça coûte, en clair

**73 recettes sur 154 (47 %) citent au moins un de ces cinq ids.** La cause dominante n'est pas la
conversion, c'est `structurize:sceptergold` : les 70 gabarits de hutte du mod demandent l'outil de
construction de Structurize. Ces recettes se chargent, mais ne produiront rien tant que l'item
n'existe pas dans le pack.

### Deux angles morts de `MANQUANTS.md`, mesurés ici

1. Il ne vérifie **que** les ids `minecolonies:` contre les déclarations du port ; un id `minecraft:`
   mort (`grass`) ne peut pas y apparaître. Il écrit même, pour les tags, que « les tags `minecraft:`
   sont ceux de la vanille » — vrai pour les tags, mais il n'existe aucun contrôle équivalent pour les
   **items** vanilla.
2. Il classe `structurize:` en « autre mod, hors périmètre » (section séparée), ce qui est juste en
   droit et trompeur en pratique : c'est 70 recettes sur 154.

### Le correctif de `minecraft:grass`, non appliqué

`doublegrass` demande deux `minecraft:grass` pour un `minecraft:tall_grass`. L'id correct en 26.3 est
`minecraft:short_grass`. Le correctif tient en une entrée dans la table `IDS_RENOMMES`
(`convertir_recettes.py:62`) :

```python
IDS_RENOMMES = {"minecraft:chain": "minecraft:iron_chain",
                "minecraft:grass": "minecraft:short_grass"}
```

**Non appliqué, volontairement** : cela change la sortie du script, ce que la mission ne demande pas
(elle demande la liste des orphelins, pas la correction), et Horizon ne connaît lui non plus que la
paire `chain` (`horizon-port-pack/src/carry.rs:353-355`, commentaire « renamed after 1.21.1 ») — un
`grass` de 1.20.1 est antérieur à ces datafixers, donc invisible pour la bibliothèque. À trancher par
l'orchestrateur : une ligne ici, et une ligne dans `RENAMED_IDS` côté Horizon si le pack doit aussi
corriger les fichiers d'un mod 1.20.1.

## 8. Ce que cette tranche ne fait pas

- **Aucune texture, aucun modèle, aucune clé de langue.** Cette mission n'écrit que des recettes : rien
  n'a été copié depuis les assets Java, donc il n'y a aucun `sha256` de texture à rendre. Les seules
  copies sont les 4 recettes parquées, dont les SHA sont ci-dessus (§6) et correspondent à la source.
  Aucune clé de langue n'est nécessaire pour une recette, donc **pas de `LANG_recettes.json`** et
  surtout pas de traduction française inventée.
- `data/minecolonies/crafterrecipes/` (les recettes des colons artisan, système propre à MineColonies)
  n'est pas traité : ce ne sont pas des recettes vanilla.
- Rien de compilé, rien de testé en jeu : la seule preuve de chargeabilité produite ici est
  `verifier_recettes.py` (154/154, 0 problème) et la conformité mesurée au format du parseur d'Horizon
  cité par le script.
