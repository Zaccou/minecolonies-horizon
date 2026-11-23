# Les tables de butin des raiders — ce qui existe, ce que le Java déclare, ce que le code génère

Tranche : les 18 tables `minecolonies:entities/*` de `DefaultEntityLootProvider.java`.
Mesures faites le 18/11/2026 à 10:50 UTC. Rien n'a été compilé, aucun `.rs` touché, aucun `cargo`.

**Réponse en une phrase : les 18 tables existent déjà sous `data/minecolonies/loot_table/entities/`, sont
déjà générées par `src/generation/loot.rs`, et j'ai vérifié les 18 valeurs une par une contre le Java avec
un oracle indépendant — 0 écart. Il n'y a donc aucune table de butin de raider à écrire ; ce qui manque,
c'est autre chose, et c'est en §6 : deux objets cités par ces tables ne sont pas déclarés dans le contenu.**

---

## 0. Trois prémisses du brief qui sont fausses sur ce dépôt

Je les corrige au lieu de les contourner, parce que la troisième ferait casser le chargement du paquet.

### 0.1 Le volet contenu du butin n'est pas sous `data/minecolonies/horizon/`

Le brief dit « le volet contenu correspondant vit sous `data/minecolonies/horizon/` ». Mesuré :

```
data/minecolonies/horizon/     ->  block/ 86 · creative_tab/ 3 · entity_type/ 38 · item/ 115 · textures/ 2
data/minecolonies/loot_table/  ->  146 fichiers, dont entities/ = 18
```

Le butin vit sous `data/<namespace>/loot_table/`, pas sous `data/<namespace>/horizon/`.

### 0.2 Écrire `data/minecolonies/horizon/loot/` **empêcherait le mod de se charger**

Ce n'est pas une préférence de rangement, c'est un refus nommé du chargeur :
`crates/horizon-mod-package/src/content.rs:1158-1166` n'accepte sous `data/<id>/horizon/` que
`block/`, `item/`, `mob_effect/`, `creative_tab/`, `fluid/`, `entity_type/` et `menu/*.json` ; tout autre
chemin rend `Err("{name}: data/{id}/horizon/ holds block/, item/, … only")` (`:1163-1165`), et
`Content::read` propage l'erreur — donc **le paquet entier refuse de se charger**.

Le chemin correct est celui qui existe déjà : `data/<namespace>/loot_table/<chemin>.json`, lu par
`crates/horizon-world/src/loot/load_resources.rs:3-18` (`load_kind(data, "loot_table")`) puis `:43-71`
(`load_dir` range chaque fichier sous `<ns>:<chemin>`, d'où `minecolonies:entities/amazon`).

### 0.3 Le `.md` demandé « sous `data/minecolonies/horizon/` » est déjà pris — et un `.md` à cet endroit est un danger

Deux constats mesurés :

1. `data/minecolonies/horizon/RAPPORT.md` **existe déjà** : c'est le rapport de la tranche M-8b
   (`chiefsword` + `pharaoscepter`). L'écraser serait détruire le travail d'un autre agent.
2. Un fichier non-`.json` sous `data/<id>/horizon/` fait échouer `Content::read` — et ce chemin est
   appelé à **chaque** chargement (`content.rs:990`, `content.check(manifest, declared)?`), pas seulement
   par `cargo horizon-mod check`. Deux verrous : `check_path` (`:29-50`) n'accepte que `[a-z0-9_.-]` par
   partie de chemin, donc un nom en majuscules comme `RAPPORT.md` est refusé d'entrée ; et `:1126-1166`
   parcourt **tous** les fichiers du paquet (`folder_files` les ramasse tous, `:1805-1811`) puis refuse
   tout ce qui n'est pas `block|item|mob_effect|creative_tab|fluid|entity_type|menu/<nom>.json`
   (`:1163-1165`) — c'est ce qui attrape `item/mod.rs`, qui est en minuscules.

C'est pourquoi **ce rapport est à la racine du dépôt** (`RAPPORT_BUTIN_RAIDERS.md`), comme
`RAPPORT_M8A.md`, `RAPPORT_VISITOR.md` et `RAPPORT_COPIE_VERBATIM.md` déjà à cet endroit (et les 53
`RAPPORT_*.md` de `workspace/`) : c'est le seul endroit qui ne rentre pas dans le paquet de contenu.
Trois fichiers présents aujourd'hui dans l'arbre de travail violent la règle ci-dessus —
`data/minecolonies/horizon/RAPPORT.md`, `data/minecolonies/horizon/entity_type/RAPPORT.md` et
`data/minecolonies/horizon/item/mod.rs` (ce dernier contient « Module en cours d'ecriture par un agent »).
Ils sont non suivis par git (`git status` → `??`) donc probablement transitoires, mais **si l'un d'eux
part dans un `.hmod`, le mod ne se charge plus**. À trancher par l'orchestrateur, pas par moi : ce ne sont
pas mes fichiers. Je n'en ai ajouté aucun.

---

## 1. Ce qui existe déjà

### 1.1 `ls data/minecolonies/horizon/`

| Dossier | Fichiers | Rôle |
| --- | --- | --- |
| `block/` | 86 `*.json` | déclarations de blocs |
| `creative_tab/` | 3 `*.json` | onglets créatifs |
| `entity_type/` | 37 `*.json` + `RAPPORT.md` | types d'entité (36 raiders + `citizen`) |
| `item/` | 115 `*.json` + `mod.rs` | déclarations d'objets |
| `textures/` | 2 `*.png` (`item/chiefsword.png`, `item/pharaohscepter.png`) | textures des deux objets M-8b |

Aucun dossier de butin ici, et il ne doit pas y en avoir (§0.2). `item/` grossit en direct : il est passé de
113 à 115 fichiers pendant cette session (un autre agent écrit dans ce dossier).

### 1.2 Les tables de butin réellement livrées — `data/minecolonies/loot_table/`

| Sous-dossier | Fichiers |
| --- | --- |
| `blocks/` | 83 |
| `chests/` | 2 |
| **`entities/`** | **18** ← le sujet de cette tranche |
| `fisherman/` | 8 (+ `fisherman.json` à la racine du dossier) |
| `miner/` | 5 |
| `recipes/` | 29 (dont `diamond/` 4, `flint/` 4, `iron/` 4, `netherworker/` 5, `string/` 4, 8 à la racine) |
| **total** | **146** |

Les 18 fichiers de `entities/` : `amazon`, `amazonchief`, `amazonspearman`, `archerbarbarian`,
`archermummy`, `archerpirate`, `barbarian`, `chiefbarbarian`, `chiefpirate`, `drownedarcherpirate`,
`drownedchiefpirate`, `drownedpirate`, `mummy`, `norsemenarcher`, `norsemenchief`, `pharao`, `pirate`,
`shieldmaiden`.

---

## 2. Ce que `DefaultEntityLootProvider.java` déclare, table par table

Fichier : `/workspace/minecolonies-src/src/main/java/com/minecolonies/core/generation/defaults/DefaultEntityLootProvider.java`
(179 lignes). **18 appels `registerLoot`** (`:44` à `:162`), aucun autre.

Le mécanisme commun est `registerLoot` (`:165-178`) :
- l'id de butin est `entities/<chemin de l'entité>` dans le namespace de l'entité (`:169-170`) ;
- la pool part avec `setRolls(ConstantValue.exactly(1))` (`:172-173`) ;
- l'enregistrement se fait en `LootContextParamSets.ALL_PARAMS` (`:176`), **donc aucune table de cette
  famille ne porte de `type`** ;
- **aucune condition** n'est posée sur aucune des 18 tables : ni `survives_explosion`, ni
  `random_chance`, ni `killed_by_player`. C'est la seule famille du mod dans ce cas.

Poids : `EmptyLootItem` = « rien » (il n'a **pas** de `name`) ; un poids de 1 et une qualité de 0 ne sont
pas écrits par le datagen (`LootPoolSingletonContainer`, cf. la doc de `loot.rs:21-24`), ce que vérifient
les fichiers (§4). Dans le tableau, un id sans préfixe est celui de MineColonies (`minecolonies:`).

| # | Entité (registre) | Ligne Java | rolls | Entrées : objet — poids — qualité |
| --- | --- | --- | --- | --- |
| 1 | `amazon` | `:44-47` | 1 | vide 80 · `minecraft:bow` 15 · `ancienttome` 5 |
| 2 | `amazonspearman` | `:49-52` | 1 | vide 80 · `spear` 15 · `ancienttome` 5 |
| 3 | `amazonchief` | `:54-57` | 1 | vide 80 · `minecraft:bow` 80 · `ancienttome` 30 |
| 4 | `barbarian` | `:59-65` | 1 | vide 80 · `minecraft:diamond_axe` 1 · `minecraft:golden_axe` 2 · `minecraft:iron_axe` 5 · `minecraft:stone_axe` 6 · `ancienttome` 3 |
| 5 | `archerbarbarian` | `:67-70` | 1 | vide 80 · `minecraft:bow` 10 · `ancienttome` 5 |
| 6 | `chiefbarbarian` | `:72-79` | 1 | vide 50 · **`chiefsword` 1 / q1** · `minecraft:diamond_sword` 5 · `minecraft:golden_sword` 5 · `minecraft:iron_sword` 10 · `minecraft:stone_sword` 20 · `ancienttome` 30 |
| 7 | `shieldmaiden` | `:81-84` | 1 | vide 80 · `minecraft:shield` 10 · `ancienttome` 5 |
| 8 | `norsemenarcher` | `:86-89` | 1 | vide 80 · `minecraft:bow` 10 · `ancienttome` 5 |
| 9 | `norsemenchief` | `:91-96` | **2** (`:92`) | vide 50 · `minecraft:leather` 15 / **q5** · `minecraft:diamond_axe` 10 / **q1** · `ancienttome` 50 |
| 10 | `pirate` | `:98-101` | 1 | vide 80 · `iron_scimitar` 6 · `ancienttome` 4 |
| 11 | `archerpirate` | `:103-106` | 1 | vide 80 · `minecraft:bow` 10 · `ancienttome` 5 |
| 12 | `chiefpirate` | `:108-119` | 1 | vide 50 · 8 pièces d'armure pirate 5 / q1 · `iron_scimitar` 25 / q1 · `ancienttome` 30 |
| 13 | `mummy` | `:121-123` | 1 | vide 80 · `ancienttome` 15 |
| 14 | `archermummy` | `:125-128` | 1 | vide 80 · `minecraft:bow` 10 · `ancienttome` 5 |
| 15 | `pharao` | `:130-139` | 1 | vide 50 · **`pharaoscepter` 3 / q1** · `minecraft:arrow` 20 + 2 fonctions · `firearrow` 10 + 2 fonctions · `ancienttome` 30 |
| 16 | `drownedpirate` | `:141-144` | 1 | vide 80 · `iron_scimitar` 6 · `ancienttome` 4 |
| 17 | `drownedarcherpirate` | `:146-149` | 1 | vide 80 · `minecraft:bow` 10 · `ancienttome` 5 |
| 18 | `drownedchiefpirate` | `:151-162` | 1 | identique à `chiefpirate` : vide 50 · 8 pièces 5 / q1 · `iron_scimitar` 25 / q1 · `ancienttome` 30 |

### 2.1 Les 8 pièces d'armure pirate, dans l'ordre du Java

L'ordre compte : c'est l'ordre des entrées dans le fichier (même pool pondérée, mais le port doit
reproduire la table telle quelle).

| Java | Champ | Id de registre | Ligne de `ModItemsInitializer.java` |
| --- | --- | --- | --- |
| `:110` | `pirateHelmet_1` | `minecolonies:pirate_hat` | `:282` |
| `:111` | `pirateLegs_1` | `minecolonies:pirate_leggins` | `:284` |
| `:112` | `pirateBoots_1` | `minecolonies:pirate_boots` | `:285` |
| `:113` | `pirateChest_1` | `minecolonies:pirate_top` | `:283` |
| `:114` | `pirateHelmet_2` | `minecolonies:pirate_cap` | `:287` |
| `:115` | `pirateLegs_2` | `minecolonies:pirate_legs` | `:289` |
| `:116` | `pirateBoots_2` | `minecolonies:pirate_shoes` | `:290` |
| `:117` | `pirateChest_2` | `minecolonies:pirate_chest` | `:288` |

Le piège est là : les deux jeux ne portent **pas** les mêmes noms (`leggins` avec deux g, `legs` sans,
`top` vs `chest`, `shoes` vs `boots`). Le port les a bien distingués (§4).

### 2.2 Les deux seules fonctions de la famille — `pharao`, `:133-138`

`Items.ARROW` (`:133-135`) et `ModItems.firearrow` (`:136-138`) reçoivent la même paire :

- `SetItemCountFunction.setCount(UniformGenerator.between(1, 16))` → `set_count`, `add: false`,
  `count: uniform(1.0, 16.0)` ;
- `LootingEnchantFunction.lootingMultiplier(UniformGenerator.between(1, 32))` → `looting_enchant`,
  `count: uniform(1.0, 32.0)`.

C'est la seule table de la famille qui porte des fonctions, et la seule qui portera un défaut (§6.2).

### 2.3 Les ids d'objets, vérifiés au registre

`ModItemsInitializer.java` : `ancienttome` `:255`, `chiefsword` `:256`, `iron_scimitar` `:260` (le champ
s'appelle `ModItems.scimitar`, l'id est `iron_scimitar`), `pharaoscepter` `:262`, `firearrow` `:263`,
`spear` `:266`. Ids d'entités : `EntityInitializer.java:210` (`shieldmaiden`), `:216` (`norsemenarcher`),
`:222` (`norsemenchief`), `:235` (`drownedpirate`), `:241` (`drownedarcherpirate`), `:247`
(`drownedchiefpirate`), `:129` (`chiefpirate`), et `ModEntities.java:37-85` pour le reste.

### 2.4 Où ces tables sont roulées, et avec quel id

`crates/horizon-client/src/mobs/drops.rs:723-733` : `EntityType.getDefaultLootTable` est reproduit
tel quel — `{namespace}:entities/{path}` **dans le namespace du type**. Une entité de mod roule donc bien
`minecolonies:entities/amazon`, et non la table d'un zombie. Les 18 noms de fichiers, les 37 déclarations
`entity_type/` (36 raiders + `citizen`) et les ids de registre du Java concordent (contrôle croisé de §1.2,
§2.3 et `data/minecolonies/horizon/entity_type/`).

---

## 3. Ce que `src/generation/loot.rs` génère déjà — donc à ne pas réécrire

**Les 18 tables sont déjà générées. Je n'en ai donc écrit aucune : le brief dit lui-même « si le code
génère déjà une table, dis-le et n'écris rien pour elle ».**

| Élément | Où |
| --- | --- |
| `type Mob = (&'static str, u32, &'static [Grant])` — nom, rolls, entrées | `loot.rs:724` |
| `const MOBS: [Mob; 18]` — les 18 raiders, poids et qualités du Java | `loot.rs:728-845` |
| `minecolonies:chiefsword` à poids 1 / qualité 1 | `loot.rs:759` |
| `minecolonies:pharaoscepter` à poids 3 / qualité 1 | `loot.rs:817` |
| les deux flèches du pharao en `Count::UniformLooting(1, 16)` | `loot.rs:818-819` |
| `norsemenchief` avec 2 rolls | `loot.rs:777` |
| `pub fn entity_tables()` — les 18 fichiers, contexte `ALL_PARAMS` | `loot.rs:849-863` |

Détail de forme, tous déjà en 26.3 (ce n'est pas moi qui l'ai fait : `LOOT_CONVERSION.md` §4) :

| Règle | Où |
| --- | --- |
| `Context::All` → aucun `type` à la racine (`ALL_PARAMS`) | `constants.rs:65-66`, `:79` |
| `random_sequence` = l'id de la table | `loot.rs:423-435` |
| `weight` écrit seulement s'il n'est pas 1 | `loot.rs:237-243` |
| `quality` écrit seulement s'il n'est pas 0 | `loot.rs:245-251` |
| `minecraft:empty` sans `name` (jamais `{"type":"item","name":"minecraft:empty"}`) | `loot.rs:201-224` |
| fonctions sous `modifier`, sortes sous `type` | `loot.rs:161-163`, `:270-273` |
| `Count::UniformLooting` = `set_count` puis `looting_enchant` | `loot.rs:291-300` |

Et c'est **testé** contre les fichiers livrés : `matches_delivered` (`src/generation/mod.rs:244-254`)
compare le JSON généré au JSON livré ; `mod.rs:267` attend `141` tables sous `minecolonies/loot_table/`
alors que **146** sont livrées — les 5 d'écart sont les tables d'enchanter refusées par nom
(`loot.rs:1149-1156`, `Refusal::HandWritten { files: 5 }`). Aucune des 18 tables de raiders n'est dans cet
écart : elles sont toutes générées *et* comparées.

---

## 4. Vérification indépendante : les 18 valeurs, une par une

`matches_delivered` ne prouve qu'une chose : le code et le fichier sont d'accord. Si les deux se trompent
ensemble, le test est vert. J'ai donc écrit un **oracle séparé** — le Java transcrit à la main, sans lire
`loot.rs` — et comparé les 18 fichiers du disque à cette transcription (annexe A). Résultat :

```
fichiers livres : 18 | declares par le Java : 18
en trop : aucun
manquants : aucun
  amazon ... drownedchiefpirate : OK (18/18)
tables avec ecart : 0
```

Ce que l'oracle compare : le nombre de pools (1), `rolls`, `bonus_rolls` (0.0), la liste des entrées dans
l'ordre, pour chacune `type` / `name` / `weight` (absent = 1) / `quality` (absent = 0) / `modifier` (contenu
des deux fonctions du pharao compris), `random_sequence` = `minecolonies:entities/<nom>`, et l'absence de
`type` à la racine. Les deux pièges sont couverts : `diamond_axe` du barbare est à poids 1 donc **sans clé
`weight`** (`loot_table/entities/barbarian.json:10-13`), et les 8 pièces pirates suivent l'ordre du Java avec
les deux noms distincts (`chiefpirate.json:11-59`, `pirate_hat` à `:12`, `pirate_chest` à `:54`).

---

## 5. Ce que j'ai écrit

**Aucun fichier de butin.** Les 18 tables existent, sont conformes au Java, et sont générées par du code :
en écrire une serait un doublon de ce que le code produit, et `matches_delivered` échouerait si les deux
différaient d'un octet.

Un seul fichier écrit : ce rapport, à la racine du dépôt, pour la raison du §0.3. Aucun fichier touché sous
`src/`, `data/`, `assets/`, ni dans le dossier d'un autre agent.

---

## 6. Ce qui reste — les vrais manques, mesurés

### 6.1 Deux objets cités par ces tables ne sont pas déclarés dans le contenu (bloquant)

`verifier.py` (`python3 verifier.py --root .`) signale **19 erreurs sur les 18 tables de raiders** :

- `minecolonies:ancienttome` — **les 18 tables** le citent (`amazon.json:17`, `barbarian.json:31`,
  `mummy.json:12`, `norsemenchief.json:24`, `pharao.json:66`, `chiefpirate.json:66`…) ;
- `minecolonies:firearrow` — `pharao.json:61`.

Message exact : « `l'objet minecolonies:ancienttome n'est pas déclaré par le port
(data/minecolonies/horizon/{block,item}/ancienttome.json)` ». Or **aucun** de ces deux fichiers n'existe :

```
$ ls data/minecolonies/horizon/item/ | grep -c json      -> 115
$ ls data/minecolonies/horizon/item/ancienttome.json     -> No such file
$ ls data/minecolonies/horizon/item/firearrow.json       -> No such file
```

Le registre Java les déclare pourtant bien : `ModItemsInitializer.java:255` (`ancienttome`) et `:263`
(`firearrow`), avec `ModItems.ancientTome` (`:71`, un `Item` simple) et `ModItems.firearrow` (`:78`, un
`ArrowItem`). `ancienttome` est en plus l'entrée d'artisanat des cinq recettes d'enchanter
(`data/minecolonies/crafterrecipes/enchanter/tome1-5.json:11`).

**Pourquoi je ne les ai pas écrits** : ce ne sont pas des tables de butin, l'agent qui tient
`data/minecolonies/horizon/item/` écrit dans ce dossier **pendant cette session** (113 → 115 fichiers,
`chiefsword`/`pharaoscepter` livrés à 10:33), et choisir un `template` pour ces deux objets serait une
valeur inventée (le Java dit `Item` pour l'un, `ArrowItem` pour l'autre, mais pas de quoi le dériver sans
la tranche « objets »). À traiter par la mission qui possède `horizon/item/`.

Conséquence en jeu, à ne pas surestimer : le moteur **ne refuse pas** un nom inconnu à l'évaluation
(`items.rs:2198-2210` construit la pile depuis la chaîne JSON, sans regarder le registre). Ce que devient
une pile dont l'id n'a pas de définition au moment du ramassage, je ne l'ai pas mesuré — **à vérifier**, le
jeu n'a pas été lancé.

### 6.2 `pharao` perd le bonus de butin : `minecraft:looting_enchant` n'a aucun bras dans le moteur

Les deux entrées de flèches (`pharao.json:16-39` pour `minecraft:arrow`, `:40-63` pour
`minecolonies:firearrow`) portent un `modifier` `{"type": "minecraft:looting_enchant", "count":
uniform(1,32)}` — occurrences exactes `pharao.json:29` et `:53`. Mesuré dans le moteur :

- `crates/horizon-items/src/items.rs` : le `match` des fonctions traite `minecraft:set_count` (`:2363`) et
  `minecraft:enchanted_count_increase` (`:2436`), **`looting_enchant` n'apparaît nulle part** (`grep` → 0) ;
- `crates/horizon-world/src/loot.rs` : même chose, seul `enchanted_count_increase` (`:1685`) ;
- le `match` se termine par `_ => {}` : la sorte inconnue est traversée **sans effet ni message**.

Donc aujourd'hui : les flèches tombent bien de 1 à 16 (`set_count` marche), mais **le multiplicateur de
Butin ne s'applique jamais**. C'est le seul écart de comportement de toute la famille.

Renommage 26.3 exact, d'après le bras du moteur (`items.rs:2436-2448`) :

```json
{ "type": "minecraft:enchanted_count_increase",
  "enchantment": "minecraft:looting",
  "count": { "type": "minecraft:uniform", "min": 1.0, "max": 32.0 } }
```

Le champ `enchantment` est **obligatoire** dans cette forme : sans lui, `f["enchantment"]` vaut `""`
(`:2439`), le niveau lu est 0 et rien n'est ajouté.

**Pourquoi je ne l'ai pas fait** : le correctif touche deux fichiers qui ne sont pas dans mon périmètre —
`data/minecolonies/loot_table/entities/pharao.json` (hors de `data/minecolonies/horizon/`) et
`src/generation/loot.rs:291-300` (interdit). Corriger le seul JSON rendrait `matches_delivered` rouge,
puisque le générateur écrirait encore `looting_enchant`. **Contenu et code doivent bouger ensemble**, dans
une tranche qui a les deux.

### 6.3 Ce qui ne concerne pas cette famille, mais qui traîne dans le même dossier

- `chests/supplycamp.json` et `chests/supplyship.json` citent `minecolonies:scroll_buff`, non déclaré non
  plus (2 erreurs de `verifier.py`) : même cause que §6.1, autre tranche.
- `set_nbt` et `copy_name` restent des no-ops dans le moteur (`LOOT_CONVERSION.md` §5) : **aucune des 18
  tables de raiders n'en porte** (mesuré : 0 occurrence dans `loot_table/entities/`), donc sans effet ici.
- Les 3 tables de blocs sans table (`blockminecoloniesgrave`, `blockminecoloniesnamedgrave`,
  `decorationcontroller`, `NO_TABLE` à `loot.rs:444`) : hors sujet.

---

## 7. Ce que je n'ai pas pu établir

- **Rien n'est prouvé par exécution.** Aucune compilation, aucun `cargo`, aucun lancement du jeu : les
  règles de la mission l'interdisent. `matches_delivered` n'a donc pas tourné pour moi ; ce que j'ai fait à
  la place est en §4 (oracle indépendant sur les 18 valeurs).
- **L'effet en jeu d'un objet non déclaré** (§6.1) : lu dans le code, pas observé.
- **La provenance exacte de `random_sequence`** : `SimpleLootTableProvider.java:172-177` ne l'écrit jamais
  lui-même (il ne construit qu'une pool et appelle `LootTable.lootTable().withPool(pool)`), et la valeur est
  bien présente dans les 146 fichiers livrés. Elle vient donc du `LootTableProvider` vanilla dont
  `SimpleLootTableProvider` hérite (`:27`, `:31`) — **ligne exacte à vérifier**, il n'y a pas de sources
  décompilées sur cette machine (`.local/minecraft/26.3/sources` absent).
- **Le build exact que charge le `.hmod`** : `horizon-mod.toml` épingle `db7638b30c…` ; je n'ai pas vérifié
  que le binaire de test embarque ce commit. La lecture de `content.rs` ci-dessus est celle de
  `/workspace/horizon`, qui est ce fork.

---

## Annexe A — l'oracle, rejouable

Aucune valeur n'est dérivée du code testé : les 18 tables sont retranscrites depuis les lignes du Java
citées en §2, puis comparées au disque.

```python
#!/usr/bin/env python3
"""Oracle independant : les 18 tables de DefaultEntityLootProvider.java transcrites
a la main, comparees aux fichiers livres."""
import json, glob, os

def empty(w): return {"type": "minecraft:empty", "weight": w}
def item(name, w=None, q=None, modifier=None):
    e = {"type": "minecraft:item", "name": name}
    if w is not None: e["weight"] = w
    if q is not None: e["quality"] = q
    if modifier is not None: e["modifier"] = modifier
    return e

ARROW_FN = [                                        # :133-138
    {"type": "minecraft:set_count", "add": False,
     "count": {"type": "minecraft:uniform", "min": 1.0, "max": 16.0}},
    {"type": "minecraft:looting_enchant",
     "count": {"type": "minecraft:uniform", "min": 1.0, "max": 32.0}}]
GEAR = [("minecolonies:pirate_hat", 5), ("minecolonies:pirate_leggins", 5),
        ("minecolonies:pirate_boots", 5), ("minecolonies:pirate_top", 5),
        ("minecolonies:pirate_cap", 5), ("minecolonies:pirate_legs", 5),
        ("minecolonies:pirate_shoes", 5), ("minecolonies:pirate_chest", 5)]

TABLES = {                                          # nom -> (rolls, entrees)
 "amazon": (1, [empty(80), item("minecraft:bow", 15), item("minecolonies:ancienttome", 5)]),
 "amazonspearman": (1, [empty(80), item("minecolonies:spear", 15), item("minecolonies:ancienttome", 5)]),
 "amazonchief": (1, [empty(80), item("minecraft:bow", 80), item("minecolonies:ancienttome", 30)]),
 "barbarian": (1, [empty(80), item("minecraft:diamond_axe"), item("minecraft:golden_axe", 2),
                   item("minecraft:iron_axe", 5), item("minecraft:stone_axe", 6),
                   item("minecolonies:ancienttome", 3)]),
 "archerbarbarian": (1, [empty(80), item("minecraft:bow", 10), item("minecolonies:ancienttome", 5)]),
 "chiefbarbarian": (1, [empty(50), item("minecolonies:chiefsword", q=1),
                        item("minecraft:diamond_sword", 5), item("minecraft:golden_sword", 5),
                        item("minecraft:iron_sword", 10), item("minecraft:stone_sword", 20),
                        item("minecolonies:ancienttome", 30)]),
 "shieldmaiden": (1, [empty(80), item("minecraft:shield", 10), item("minecolonies:ancienttome", 5)]),
 "norsemenarcher": (1, [empty(80), item("minecraft:bow", 10), item("minecolonies:ancienttome", 5)]),
 "norsemenchief": (2, [empty(50), item("minecraft:leather", 15, 5),
                       item("minecraft:diamond_axe", 10, 1), item("minecolonies:ancienttome", 50)]),
 "pirate": (1, [empty(80), item("minecolonies:iron_scimitar", 6), item("minecolonies:ancienttome", 4)]),
 "archerpirate": (1, [empty(80), item("minecraft:bow", 10), item("minecolonies:ancienttome", 5)]),
 "chiefpirate": (1, [empty(50)] + [item(n, w, 1) for n, w in GEAR] +
                     [item("minecolonies:iron_scimitar", 25, 1), item("minecolonies:ancienttome", 30)]),
 "mummy": (1, [empty(80), item("minecolonies:ancienttome", 15)]),
 "archermummy": (1, [empty(80), item("minecraft:bow", 10), item("minecolonies:ancienttome", 5)]),
 "pharao": (1, [empty(50), item("minecolonies:pharaoscepter", 3, 1),
                item("minecraft:arrow", 20, modifier=ARROW_FN),
                item("minecolonies:firearrow", 10, modifier=ARROW_FN),
                item("minecolonies:ancienttome", 30)]),
 "drownedpirate": (1, [empty(80), item("minecolonies:iron_scimitar", 6), item("minecolonies:ancienttome", 4)]),
 "drownedarcherpirate": (1, [empty(80), item("minecraft:bow", 10), item("minecolonies:ancienttome", 5)]),
 "drownedchiefpirate": (1, [empty(50)] + [item(n, w, 1) for n, w in GEAR] +
                            [item("minecolonies:iron_scimitar", 25, 1), item("minecolonies:ancienttome", 30)]),
}

def canon(v):
    if isinstance(v, list): return [canon(x) for x in v]
    if isinstance(v, dict): return {k: canon(x) for k, x in sorted(v.items())}
    return v

root = "data/minecolonies/loot_table/entities"
files = {os.path.basename(p)[:-5] for p in glob.glob(root + "/*.json")}
print("fichiers livres :", len(files), "| declares par le Java :", len(TABLES))
print("en trop :", sorted(files - set(TABLES)) or "aucun")
print("manquants :", sorted(set(TABLES) - files) or "aucun")
bad = 0
for name, (rolls, entries) in TABLES.items():
    data = json.load(open(f"{root}/{name}.json", encoding="utf-8"))
    problems = []
    if len(data.get("pools", [])) != 1: problems.append("pools")
    else:
        pool = canon(data["pools"][0])
        if pool.get("rolls") != float(rolls): problems.append(f"rolls {pool.get('rolls')}")
        if pool.get("bonus_rolls") != 0.0: problems.append("bonus_rolls")
        if pool.get("entries") != canon(entries): problems.append("entries")
    if data.get("random_sequence") != f"minecolonies:entities/{name}":
        problems.append("random_sequence")
    if "type" in data: problems.append("type a la racine")
    print(f"  {name:20s} {'OK' if not problems else 'ECART: ' + ', '.join(problems)}")
    bad += bool(problems)
print("tables avec ecart :", bad)
```

Sortie obtenue :

```
fichiers livres : 18 | declares par le Java : 18
en trop : aucun
manquants : aucun
  amazon OK   amazonspearman OK   amazonchief OK   barbarian OK
  archerbarbarian OK   chiefbarbarian OK   shieldmaiden OK   norsemenarcher OK
  norsemenchief OK   pirate OK   archerpirate OK   chiefpirate OK
  mummy OK   archermummy OK   pharao OK   drownedpirate OK
  drownedarcherpirate OK   drownedchiefpirate OK
tables avec ecart : 0
```

Lancé depuis la racine du port (`/home/zaccou/opencode-server/workspace/port-minecolonies`).

## Annexe B — les commandes de mesure

```
$ python3 verifier.py --root .                       # 122 erreurs, dont 19 sur entities/ (§6.1)
$ python3 verifier.py --root . | grep -c "n'est pas déclaré"          -> 21 (19 entities + 2 chests)
$ python3 verifier.py --root . | grep "loot tables relues"            -> 146 (83 bloc(s) couvert(s))
$ grep -rn "looting_enchant" /workspace/horizon/crates                 -> 0 (le moteur ne l'implémente pas)
$ grep -rn "enchanted_count_increase" /workspace/horizon/crates/horizon-items/src/items.rs  -> :2436
```
