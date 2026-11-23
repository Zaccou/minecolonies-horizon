# État des recettes — mesure du 17/11/2026

Rapport de mesure. **Aucune compilation, aucun `cargo`, aucune déclaration de contenu créée.**
Deux fichiers écrits : celui-ci et `MANQUANTS.md`.

Références de code lues : le SDK pinné du port, `.horizon/sdk/api/crates/` (build
`db7638b30c531c7f8004fdc5b6946de468db7aac`, jeu 26.3), et le clone de l'API
`/workspace/horizon` au commit `3540b64b`. Le parseur d'ingrédient est identique dans les deux
(mêmes lignes) ; `recipe_result_id` n'existe que dans le clone, faute de `horizon-world` dans le SDK.

## 1. `convertir_recettes.py` : ce qu'il lit, ce qu'il écrit

**Une phrase :** il lit les 158 recettes générées de MineColonies 1.20.1 dans
`minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes/`, et il écrit
**trois destinations** — `data/minecolonies/recipe/` (les 154 recettes converties, après avoir
**supprimé** tous les `.json` déjà présents, `ligne 172-173`), `recettes-custom/` (les 4 types maison,
`ligne 174-175`) et `MANQUANTS.md` (`ligne 319`).

`SOURCE`/`SORTIE` sont définis lignes 43-47 :

```
SOURCE = RACINE.parent / "minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes"
SORTIE = RACINE / "data/minecolonies/recipe"
PARKING = RACINE / "recettes-custom"
```

Il écrit donc **ailleurs que `MANQUANTS.md`**, et précisément dans `data/`, que la consigne m'interdit
de toucher. **Je ne l'ai pas lancé.** Lancer la partie rapport seule aurait demandé de commenter
l'écriture des recettes, c'est-à-dire de modifier un fichier que je n'ai pas le droit d'éditer non
plus. J'ai donc rejoué sa logique de mesure en lecture seule, en important ses propres fonctions
(`main()` est sous `if __name__ == "__main__"`, l'import n'écrit rien) :

```sh
cd ~/opencode-server/workspace/port-minecolonies && python3 -c "
import sys, json; sys.path.insert(0,'.')
import convertir_recettes as C
items=set()
for f in sorted(C.SOURCE.glob('*.json')):
    i,_,_ = C.ids_references(json.loads(f.read_text())); items |= i
pres = {f'minecolonies:{p.stem}' for p in (C.RACINE/'data/minecolonies/horizon/item').glob('*.json')}
pres |= {f'minecolonies:{p.stem}' for p in (C.RACINE/'data/minecolonies/horizon/block').glob('*.json')}
print(len(items), len(pres), len(items - pres))"
```

→ `145 147 0` (le nombre de déclarations monte encore : 146 en début de mesure, 147 à 16:10, une autre
session ajoute des blocs).

## 2. Les quatre chiffres

| mesure | valeur | commande |
|---|---:|---|
| recettes lues dans la source | **158** | `ls minecolonies-src/src/datagen/generated/minecolonies/data/minecolonies/recipes/*.json \| wc -l` |
| dont portées dans `data/minecolonies/recipe/` | 154 | `ls data/minecolonies/recipe/*.json \| wc -l` |
| dont mises de côté dans `recettes-custom/` | 4 | `ls recettes-custom/*.json \| wc -l` |
| fichiers JSON lisibles | **154 / 154** | `python3 -c "import json,glob;[json.load(open(f)) for f in glob.glob('data/minecolonies/recipe/*.json')];print('ok')"` |
| types de recette dans le dossier chargé | **6 distincts, 6 connus, 0 inconnu** | voir §4 |
| types de recette parqués | 2 distincts, **2 inconnus** (4 fichiers) | voir §4 |
| items manquants **avant** (ancien `MANQUANTS.md`) | **143** sur 145 cités | fichier du 16/11 18:12, avant les déclarations |
| items manquants **après** (mesure à 16:10) | **0** sur 145 cités | commande du §1 |

Le compte tombe donc de 143 à 0. Ce n'est pas le script qui se trompait de dossier : `SOURCE`,
`SORTIE` et les deux globs de `presents` (`ligne 215-221`) pointent sur les bons chemins, et la
mesure rejouée donne plus de déclarations que d'items cités. `MANQUANTS.md` était simplement
**périmé** : il a été écrit avant que `data/minecolonies/horizon/item/` (69 fichiers) et
`.../block/` (78) existent.

Le chiffre des déclarations bouge pendant la mesure (146 puis 147) : une autre session ajoutait
`blockhutbarrackstower` à 16:07. Les 154 recettes, elles, n'ont pas bougé.

## 3. Ce qui manque vraiment : les 154 recettes n'ont pas été converties

Les 154 fichiers portés sont **identiques octet pour octet** à leur source 1.20.1 :

```sh
python3 -c "
import sys; sys.path.insert(0,'.')
import convertir_recettes as C
n=sum(1 for f in (C.RACINE/'data/minecolonies/recipe').glob('*.json')
      if f.read_bytes()==(C.SOURCE/f.name).read_bytes())
print(n, '/', len(list((C.RACINE/'data/minecolonies/recipe').glob('*.json'))))"
```

→ `154 / 154` (les 4 fichiers de `recettes-custom/` aussi : `4 / 4`).

Aucune conversion n'a donc eu lieu : ce sont des copies. Mesures sur les 154 fichiers :

| forme restée en 1.20.1 | quantité | effet en 26.3 |
|---|---:|---|
| ingrédient `{"item": …}` | **394** objets, dans **152** fichiers | non parsé (`ingredient_parser.rs:11-15` : `ingredient_kind` exige `type`/`neoforge:ingredient_type`; `:146` → `walk_object` → `None`) |
| ingrédient `{"tag": …}` | **73** objets | idem ; la forme 26.3 est la chaîne `"#tag"` |
| une liste imbriquée d'ingrédients | 1 (`blockhutfield.json`) | sans forme 26.3 |
| `result` en `{"item": …}` | **134** fichiers | `recipe_result_id` ne lit que `id` ou une chaîne nue (`loot.rs:445-451`) → résultat vide |
| `result` en chaîne nue | 20 fichiers | correct |

Résultat : **0 fichier sur 154** n'a tous ses ingrédients sous une forme que le parseur accepte
(commande : parcours des `key`/`ingredients`/`ingredient`, test `isinstance(x, str)` sur chaque →
`0 []`).

Le mode d'échec est silencieux, ce qui explique que personne ne l'ait vu : la recette est abandonnée
une par une (`crafting.rs:1871`, `if let Some(recipe) = parsed`), la table se charge quand même.
`ingredient.rs:280` en émet un `log::error!("recipes: invalid ingredient …")` par recette.

Bonne nouvelle : `neoforge:conditions` est absent des 154 fichiers (0 fichier) — la conversion ne sera
pas court-circuitée par cette clause de `carry.rs`, et `minecraft:chain` n'apparaît que dans les 4
recettes de cotte de mailles prévues par le script (`chainmailhelmet`, `chainmailchestplate`,
`chainmailleggings`, `chainmailboots`).

## 4. Types de recette : 6 connus, 0 inconnu dans le dossier chargé ; 2 maison exclus

Le moteur connaît 22 types de recette de base (`horizon-client/src/crafting.rs:1211-1234`,
`VANILLA_RECIPE_TYPES`). Répartition mesurée :

```sh
python3 -c "
import json,glob,collections
print(collections.Counter(json.load(open(f))['type'] for f in glob.glob('data/minecolonies/recipe/*.json')))"
```

| type | fichiers | dans `VANILLA_RECIPE_TYPES` |
|---|---:|:--:|
| `minecraft:crafting_shaped` | 88 | oui |
| `minecraft:crafting_shapeless` | 46 | oui |
| `minecraft:smelting` | 7 | oui |
| `minecraft:smoking` | 6 | oui |
| `minecraft:campfire_cooking` | 6 | oui |
| `minecraft:blasting` | 1 | oui |

**6 types utilisés, 6 connus, 0 inconnu.** Les deux types maison exclus, et pourquoi :

| type maison | fichiers | pourquoi il est exclu |
|---|---:|---|
| `minecolonies:composting` | `compostables.json`, `compostables_poor.json`, `compostables_rich.json` | ses `input` ne sont pas des items mais des **prédicats maison** (`{"type": "minecolonies:food", "min-saturation": 0.5}`, `{"type": "minecolonies:plant"}`). Aucune forme 26.3 ne les exprime ; le serialiseur est `CompostRecipe.Serializer` (`ModRecipeSerializerInitializer.java:21`) et il n'existe pas en Rust. |
| `minecolonies:zero_waste` | `soy_milk.json` | recette shapeless dont le résidu est rendu au joueur (bouteille d'eau vidée) ; `ZeroWasteRecipe.Serializer`, `ModRecipeSerializerInitializer.java:24`. Un `crafting_shapeless` vanilla perdrait le résidu. |

**Correction d'une affirmation du script (docstring, lignes 27-31) :** dans ce build, un type maison
n'est **pas** fatal. `from_resolved` range la recette dans `by_type` puis passe
(`crafting.rs:1637-1643`), et un type `minecraft:` inconnu est filtré (`crafting.rs:1626-1628`). Le
message « unregistered recipe serializer » n'existe nulle part dans l'arbre, et le fichier cité
(`crates/horizon-client/src/crafting/mod_kinds.rs:19-22`) **n'existe plus**. La décision de parquer ces
4 fichiers reste juste — ils ne produiraient rien — mais pas pour la raison écrite.

Second écart du même genre : le port range tous ses tags au pluriel (`tags/items/`, `tags/blocks/`,
`tags/entity_types/`), alors que 26.3 lit `tags/item`, `tags/block`, `tags/entity_type`
(`horizon-world/src/loot.rs:838-850`, `PackOverlay::tag_kind` `loot.rs:77-85`, renommage documenté
`carry.rs:21-35`). **98 fichiers** sont donc dans un dossier que rien ne lit (73 + 16 + 5 + 1 + 3),
alors que `tags/worldgen/biome/` (4) et `data/minecraft/tags/damage_type/` (3) sont bien nommés.
Aucune recette chargée ne cite de tag `minecolonies:` (0), donc cela ne bloque pas une recette — cela
manque au code Rust.

## 5. Les dix manques les plus bloquants, et leur statut Java

Tous mesurés ci-dessus. « Statut Java » = l'id est-il déclaré dans
`minecolonies-src/src/main/java` ?

| # | manque | fanout mesuré | statut Java |
|---|---|---:|---|
| 1 | convertir les ingrédients `{"item": …}` en chaîne | 394 objets / 152 fichiers | oui — recettes générées par `DefaultRecipeProvider.java` (data : `src/datagen/generated/…/recipes/`) |
| 2 | convertir les ingrédients `{"tag": …}` en `"#tag"` | 73 objets | oui — même générateur |
| 3 | convertir les `result` `{"item":…}` en `{"id":…}` | 134 fichiers | oui — même générateur |
| 4 | renommer `minecraft:chain` → `minecraft:iron_chain` | 4 recettes | oui — `DefaultRecipeProvider.java:576, 585, 594, 602` |
| 5 | fournir le tag `#forge:chests` | 4 recettes (`blockstash`, `blockpostbox`, `supplycampdeployer`, `blockhutwarehouse`) | oui — Forge `Tags.Items.CHESTS`, `DefaultRecipeProvider.java:111, 402, 406` |
| 6 | fournir le tag `#forge:ingots/gold` | 1 recette (`assistanthammer_gold`) | oui — `Tags.Items.INGOTS_GOLD`, `DefaultRecipeProvider.java:247` |
| 7 | renommer `tags/items/` → `tags/item/` | 73 fichiers | oui — tags générés, même disposition 1.20.1 que la source |
| 8 | renommer `tags/blocks/` et `tags/entity_types/` (+ 4 fichiers `data/minecraft/tags/*`) | 21 + 4 fichiers | oui — idem |
| 9 | écrire le handler Rust `minecolonies:composting` | 3 recettes parquées | oui — `ModRecipeSerializerInitializer.java:21`, `CompostRecipe.java` |
| 10 | écrire le handler Rust `minecolonies:zero_waste` | 1 recette parquée | oui — `ModRecipeSerializerInitializer.java:24`, `ZeroWasteRecipe.java` |

Statut des 147 contenus déclarés, pour situer : **69/69 items** sont nommés dans un
`new ResourceLocation(Constants.MOD_ID, "<id>")` du Java, et **78/78 blocs** sont enregistrés par
`registry.register(getRegistryName(), …)` (`AbstractBlockMinecolonies.java:25`, `MinecoloniesCropBlock.java:221-229`)
— pas de littéral `ResourceLocation` pour eux, l'id est construit à l'exécution depuis `getHutName()`
ou le champ de culture. Aucune déclaration inventée. Côté assets, 221 textures sont référencées par
les modèles et **0 manque**, et les 147 ids ont une clé de langue. En revanche il n'y a que
**146 définitions d'item** dans `assets/minecolonies/items/` : celle de `blockhutbarrackstower`, ajouté
par une autre session à 16:07, n'est pas encore écrite (blockstate, modèle et langue, oui). C'est un
chantier en cours, pas un manque de cette mesure.

## 6. Ce que `convertir_recettes.py` devrait faire, à mon avis

1. **Séparer le rapport de la mutation.** Un mode `--check` (défaut) qui n'écrit **que**
   `MANQUANTS.md`, et un `--write` explicite pour `data/minecolonies/recipe/` +
   `recettes-custom/`. Aujourd'hui les trois écritures sont indissociables, donc l'outil ne peut pas
   servir de thermomètre : c'est exactement pourquoi `MANQUANTS.md` a dérivé pendant que personne ne
   relançait le script.
2. **Ne jamais supprimer sans le dire.** `ligne 172-175` efface `*.json` des deux dossiers avant de
   réécrire. Un `--check` qui se contente de comparer est le seul moyen sûr de mesurer sans risque.
3. **Détecter la non-conversion**, le défaut qu'il aurait dû voir : si un fichier de `SORTIE` est
   identique octet pour octet à sa source, il n'a pas été converti — compter ces fichiers et les
   nommer. C'est le seul contrôle qui aurait attrapé les 154 fichiers actuels.
4. **Compter les restes de forme 1.20.1** dans la sortie (`{"item":…}`, `{"tag":…}`, `result.item`) et
   refuser de conclure « portées » tant qu'il en reste. Un compte de 154 « portées » alors que 0 se
   charge est un faux vert.
5. **Vérifier les dossiers, pas seulement la présence d'un fichier.** Sa logique de tags
   (`ligne 224-230`) accepte `tags/item` **et** `tags/items` ; elle déclare donc présents 4 tags que
   26.3 ne lit pas. Elle doit exiger le nom que le moteur lit (`tags/item`, `tags/block`,
   `tags/entity_type`) et signaler les fichiers rangés dans l'ancien dossier au lieu de les compter
   comme servis.
6. **Dire ce que le moteur fait vraiment.** Un type maison n'est pas fatal dans ce build : la recette
   est parquée dans `by_type` et ignorée (`crafting.rs:1637-1643`). Les parquer reste la bonne
   décision, mais le commentaire doit citer les lignes qui existent — `crafting/mod_kinds.rs` et le
   message « unregistered recipe serializer » sont absents de l'arbre, et `crafting.rs:1622-1632` est
   aujourd'hui `1626-1643`.
7. **Publier le fanout, pas juste la liste.** « 2 tags absents » ne dit pas que 5 recettes en
   dépendent ; « `#forge:chests` — 4 recettes » si.
