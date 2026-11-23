# ITEMS_RESTE — les items de MineColonies qui manquent au port

Mesure et contenu faits le **2026-11-17**. Toutes les valeurs de ce rapport viennent d'un
script ou d'une commande rejouable citée en clair ; aucune n'est recopiée d'un rapport
antérieur.

## 0. Les deux sources, et le compte

| Côté | Chemin | Compte |
| --- | --- | ---: |
| Java | `minecolonies-src/src/main/java/com/minecolonies/apiimp/initializer/ModItemsInitializer.java` — appels `registry.register(new ResourceLocation(Constants.MOD_ID, "<id>"), …)` | **148** |
| Port | `data/minecolonies/horizon/item/*.json` | **107** avant ce tour, **112** après |

```
$ python3 outils/compare_items.py | head -7
# appels registry.register : 148
# ids uniques en Java      : 148
# doublons d'enregistrement: aucun
# fichiers item dans le port: 112
# portes (Java∩port)       : 112
# MANQUANTS                : 36
# dans le port, absents du Java: 0
```

**Le compte se fait par l'initialiseur, pas par les clés de langue** : `colony_banner`
(`ModItemsInitializer.java:301`) n'a aucune clé `item.minecolonies.*` et il est dans le port
(`data/minecolonies/horizon/item/colony_banner.json`). Deux des 148 ids ne sont pas des
littéraux : `gate_iron` et `gate_wood` viennent des constantes `AbstractBlockGate.IRON_GATE`
et `WOODEN_GATE` (`minecolonies-src/…/api/blocks/decorative/AbstractBlockGate.java:45-46`),
que le script résout. Le compte est vérifié dans les deux sens : **les 112 fichiers du port
sont exactement un sous-ensemble des 148 ids Java, aucun orphelin** (`0` en « absents du
Java »).

Trois outils, tous dans `port-minecolonies/outils/` :

| Script | Question à laquelle il répond |
| --- | --- |
| `compare_items.py` | la liste exacte des manquants (initialiseur Java contre dossier du port) |
| `classify_missing.py` | pour chaque manquant : la classe Java instanciée et **les méthodes qu'elle surcharge, avec leur ligne** — la seule base du tri « contenu pur / exige du code » |
| `check_item_chain.py` | pour chaque item déclaré : `données → assets/items → models/item → textures` ; 112 chaînes complètes, 0 cassée |

**Transparence sur le périmètre d'écriture.** La mission liste mes fichiers et `outils/`
n'y est pas ; la mission demande aussi « un script Python de comparaison, pas une lecture à
l'œil ». Ces trois scripts sont donc **la seule écriture hors de la liste**, dans un dossier
qui existe déjà et qu'une autre session utilise (`outils/verif_tabs_banniere.py` y est). Sans
eux la mesure n'est pas rejouable. Aucun autre fichier hors liste n'a été touché : ni `src/`,
ni `block/`, ni `blockstates/`, ni `recipe/`, ni `loot_table/`, ni `assets/minecolonies/lang/`.

## 1. Ce que cette session a porté — 5 items

| Item | Id | Définition | Modèle | Texture | Langue |
| --- | --- | --- | --- | --- | --- |
| Pain au lait | `milky_bread` | `data/minecolonies/horizon/item/milky_bread.json` | `assets/minecolonies/models/item/milky_bread.json` | `assets/minecolonies/textures/item/milky_bread.png` | `LANG_content_items_reste.json` |
| Pain sucré | `sugary_bread` | idem | idem | `assets/minecolonies/textures/item/sugary_bread.png` | idem |
| Pain doré | `golden_bread` | idem | idem | `assets/minecolonies/textures/item/golden_bread.png` | idem |
| Pain de chorus | `chorus_bread` | idem | idem | `assets/minecolonies/textures/item/chorus_bread.png` | idem |
| Jeton de monstre | `adventure_token` | `data/minecolonies/horizon/item/adventure_token.json` | `assets/minecolonies/models/item/adventure_token.json` | `assets/minecolonies/textures/item/moneygold.png` (partagée, c'est le modèle Java) | idem |

Les cinq ont aussi leur `assets/minecolonies/items/<id>.json` (`{"model":{"type":"minecraft:model",…}}`).

### 1.1 Les quatre nombres de nourriture, lus et non devinés

`ModItemsInitializer.java:143-230` donne les 60 `ItemFood`/`ItemBowlFood` ; **les quatre pains
ne sont pas là** : leur nourriture est dans leur propre classe, et `saturationMod` est un
**multiplicateur** (la saturation ajoutée vaut `nutrition × saturationMod × 2`, cf.
`src/items/food.rs:20-22`). La durée de consommation est `32 ticks × max(1, palier)`
(`ItemFood.java:74-77`), soit 1,6 s par palier.

| Item | Classe Java (ligne du `FoodProperties`) | nutrition | saturationMod | → `saturation` du JSON | palier | `consume_seconds` | `can_always_eat` |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `milky_bread` | `ItemMilkyBread.java:30-31` | 5 | 0.6 | **6.0** | 1 (`:41`) | 1.6 | – |
| `sugary_bread` | `ItemSugaryBread.java:31-32` | 6 | 0.7 | **8.4** | 1 (`:43`) | 1.6 | – |
| `golden_bread` | `ItemGoldenBread.java:31-32` | 5 | 0.6 | **6.0** | 1 (`:42`) | 1.6 | – |
| `chorus_bread` | `ItemChorusBread.java:32-34` | 5 | 2.0 | **20.0** | 2 (`:44`) | 3.2 | `true` (`.alwaysEat()` `:34`) |

Contrôle croisé rejoué contre la table Rust déjà écrite par la session précédente
(`src/items/food.rs:291-346`) — les deux côtés donnent les mêmes nombres :

```
milky_bread    rust=5/0.6/t1/always=false  json=5/6.0/always=False/cons=1.6  points=6.0   ok=True
sugary_bread   rust=6/0.7/t1/always=false  json=6/8.4/always=False/cons=1.6  points=8.4   ok=True
golden_bread   rust=5/0.6/t1/always=false  json=5/6.0/always=False/cons=1.6  points=6.0   ok=True
chorus_bread   rust=5/2.0/t2/always=true   json=5/20.0/always=True/cons=3.2 points=20.0  ok=True
```

### 1.2 Ce que la donnée ne porte **pas**, et qui reste dû au code

Les quatre pains surchargent `finishUsingItem` — un effet **à la fin du repas**, pas un clic
droit. Il n'est **pas** dans les JSON, volontairement : le port l'a déjà modélisé comme une
conséquence d'après-repas dans `src/items/food.rs` (`AfterEating::CureAll` `:297`,
`CurePoison` `:310`, `Heal(4)` `:328`, `SurfaceTeleport` `:341`) et attend le hook
`item_use_finish`, que `src/lib.rs` ne souscrit pas (`src/items/MANQUANT.md` §2). L'écrire
aussi en `minecraft:consumable.on_consume_effects` ferait appliquer l'effet **deux fois** le
jour où le hook arrive ; et deux des quatre n'y sont pas exprimables de toute façon
(`heal(4)` : aucun type de la vanilla ; téléport **à la surface**, pas aléatoire).

| Item | Méthode Java qui porte l'effet | Effet | Représentable en donnée ? |
| --- | --- | --- | --- |
| `milky_bread` | `ItemMilkyBread.java:48-55` | `curePotionEffects(milk_bucket)` = tout dissiper | oui (`clear_all_effects`), **non écrit** : doublon avec `AfterEating::CureAll` |
| `sugary_bread` | `ItemSugaryBread.java:33` et `:50-57` | `MOVEMENT_SPEED` 600 ticks à 100 % + retrait du poison | oui (`apply_effects` + `remove_effects`), **non écrit** : doublon avec `Effect` et `AfterEating::CurePoison` de `food.rs` |
| `golden_bread` | `ItemGoldenBread.java:49-56` | `heal(4)` = 2 cœurs | **non** — aucun type de consommation vanilla ne soigne |
| `chorus_bread` | `ItemChorusBread.java:51-58` | téléport **à la surface** (`TeleportHelper.surfaceTeleport`) | **non** — `teleport_randomly` n'est pas un téléport à la surface |

`adventure_token` (`ModItemsInitializer.java:280`) : sa classe (`ItemAdventureToken.java`)
ne surcharge que `getName` (`@Override` `:31`, signature `:32`) et `appendHoverText`
(`@Override` `:43`, signature `:44`) ; c'est un item nu qui « existe pour le matching et
pour porter des tags » (commentaire du constructeur, `:23`). Aucun clic, aucun contenant,
aucune durabilité, aucune entité : contenu pur, porté.

## 2. Les 36 manquants restants — tous hors contenu pur, avec la raison

`classify_missing.py` sort ces 36 lignes ; chaque « raison » ci-dessous est la méthode
surchargée qui l'impose, avec sa ligne. **Convention de numérotation** : les tableaux du
§2.1, §2.3, §2.4 et §2.5 donnent la ligne du `@Override` (c'est ce que le script imprime) ;
le §2.2 cite la ligne de la signature, une de plus, parce qu'elle vient d'une lecture
directe de `AbstractItemScroll`. Aucun des deux ne tombe plus loin qu'une ligne du nom de la
méthode.

### 2.1 Dix-huit œufs de monstre (18)

`ForgeSpawnEggItem`, `ModItemsInitializer.java:386-463` — un œuf **est** une entité à
invoquer, et il n'y a rien à invoquer : `data/minecolonies/horizon/entity_type/` ne contient
**qu'un** fichier (`citizen.json`), alors que `api/entity/ModEntities.java:89-123` déclare
les 18 camps (`CAMP_BARBARIAN`, `CAMP_AMAZON`, `CAMP_PHARAO`, `CAMP_DROWNED_PIRATE`…).
Déclarer l'œuf maintenant donnerait un item qui ne fait rien, ou qui pointe sur un type
absent.

| id | ligne Java | entité attendue (`ModEntities.java`) |
| --- | ---: | --- |
| `barbarianegg` | 386 | `CAMP_BARBARIAN` (:89) |
| `barbarcheregg` | 390 | `CAMP_ARCHERBARBARIAN` (:91) |
| `barbchiefegg` | 394 | `CAMP_CHIEFBARBARIAN` (:93) |
| `pirateegg` | 399 | `CAMP_PIRATE` (:95) |
| `piratearcheregg` | 403 | `CAMP_ARCHERPIRATE` (:99) |
| `piratecaptainegg` | 407 | `CAMP_CHIEFPIRATE` (:97) |
| `mummyegg` | 412 | `CAMP_MUMMY` (:107) |
| `mummyarcheregg` | 416 | `CAMP_ARCHERMUMMY` (:111) |
| `pharaoegg` | 420 | `CAMP_PHARAO` (:109) |
| `shieldmaidenegg` | 425 | `CAMP_SHIELDMAIDEN` (:115) |
| `norsemenarcheregg` | 429 | `CAMP_NORSEMEN_ARCHER` (:113) |
| `norsemenchiefegg` | 433 | `CAMP_NORSEMEN_CHIEF` (:117) |
| `amazonegg` | 438 | `CAMP_AMAZON` (:101) |
| `amazonspearmanegg` | 442 | `CAMP_AMAZONSPEARMAN` (:103) |
| `amazonchiefegg` | 446 | `CAMP_AMAZONCHIEF` (:105) |
| `drownedpirateegg` | 451 | `CAMP_DROWNED_PIRATE` (:119) |
| `drownedpiratearcheregg` | 455 | `CAMP_DROWNED_ARCHERPIRATE` (:123) |
| `drownedpiratecaptainegg` | 459 | `CAMP_DROWNED_CHIEFPIRATE` (:121) |

### 2.2 Cinq parchemins (5) — clic droit / consommation

`AbstractItemScroll` : `use` (`AbstractItemScroll.java:108`), `finishUsingItem` (`:67`),
`useOn` (`:119`). Aucun n'est une simple déclaration : le parchemin choisit une colonie,
téléporte, ou demande une confirmation avant d'agir.

| id | ligne Java | classe | méthode qui impose du code |
| --- | ---: | --- | --- |
| `scroll_tp` | 97 | `ItemScrollColonyTP` | `onItemUseSuccess` `:49`, `onUseTick` `:108` |
| `scroll_area_tp` | 100 | `ItemScrollColonyAreaTP` | `getUseDuration` `:44`, `onItemUseSuccess` `:50`, `onUseTick` `:103` |
| `scroll_buff` | 103 | `ItemScrollBuff` | `onItemUseSuccess` `:45` |
| `scroll_guard_help` | 106 | `ItemScrollGuardHelp` | `useOn` `:158`, `onUseTick` `:182` |
| `scroll_highlight` | 109 | `ItemScrollHighlight` | `useOn` `:46`, `onItemUseSuccess` `:96` |

### 2.3 Huit outils à comportement (8)

| id | ligne Java | classe | méthode qui impose du code |
| --- | ---: | --- | --- |
| `scan_analyzer` | 247 | `ItemScanAnalyzer` | `useOn` `:88`, `use` `:97`, `onAirRightClick` `:127` |
| `scepterpermission` | 248 | `ItemScepterPermission` | `useOn` `:119`, `use` `:150` |
| `scepterguard` | 249 | `ItemScepterGuard` | `useOn` `:47` |
| `assistanthammer_iron` | 251 | `ItemAssistantHammer` | `useOn` `:194`, `use` `:207` |
| `assistanthammer_diamond` | 252 | `ItemAssistantHammer` | idem |
| `scepterlumberjack` | 261 | `ItemScepterLumberjack` | `useOn` `:55`, `canAttackBlock` `:70` |
| `pharaoscepter` | 262 | `ItemPharaoScepter` (un `BowItem`) | `use` `:40`, `releaseUsing` `:55` |
| `scepterbeekeeper` | 264 | `ItemScepterBeekeeper` | `useOn` `:55` |

Le `pharaoscepter` n'est pas un bâton mais un **arc** (`ItemPharaoScepter extends BowItem`,
`:27`) : il lance une flèche maison, donc c'est une entité de projectile.

### 2.4 Trois items à tick ou à entité (3)

| id | ligne Java | classe | méthode qui impose du code |
| --- | ---: | --- | --- |
| `ancienttome` | 255 | `ItemAncientTome` | `inventoryTick` `:28` : écrit dans le NBT de la pile « un raid aura lieu cette nuit » |
| `chiefsword` | 256 | `ItemChiefSword` | `inventoryTick` `:36` (met en surbrillance les barbares proches), `hurtEnemy` `:46` (lévitation sur un barbare) |
| `firearrow` | 263 | `ItemFireArrow` (un `ArrowItem`) | `createArrow` `:36`, `createEntity` `:45` : la flèche **est** une entité |

### 2.5 Deux items-blocs dont le bloc manque (2)

`ItemGate extends BlockItem` (`ItemGate.java:22`) ; l'item **est** son bloc.

| id | ligne Java | raison |
| --- | ---: | --- |
| `gate_iron` | 299 | `data/minecolonies/horizon/block/gate_iron.json` n'existe pas — le dossier `block/` a 78 fichiers sur 86 blocs enregistrés, et `gate_iron`/`gate_wood` sont deux des 8 manquants (`BLOCS_MANQUANTS.md` §1, lignes `ModBlocksInitializer.java:125-126`). La session blocs les porte ; un bloc déclaré crée son item par défaut (`content_declarations.rs`, `Block::default().item = true`), donc l'item suivra le bloc, pas l'inverse. |
| `gate_wood` | 300 | idem (`:126`) |

### 2.6 Un écart de convention à signaler, sans y toucher

Le port contient déjà des déclarations d'items **à comportement** :
`assistanthammer_gold` (`data/minecolonies/horizon/item/assistanthammer_gold.json`, durabilité
200, même classe que les deux marteaux manquants), `clipboard`, `colonymap`, `questlog`,
`resourcescroll`, `spear`, `iron_scimitar`, `compost`, `large_*_bottle`… Ces fichiers ont été
posés par des sessions précédentes et **je n'y ai pas touché** (ils sont hors de mon lot).
Conséquence à trancher par l'orchestrateur : soit c'est la convention (« la donnée de l'item
se pose même quand le hook n'existe pas encore »), et alors les 8 outils du §2.3, les 5
parchemins et `ancienttome`/`chiefsword`/`firearrow` sont déclarables aussi ; soit c'est du
travail en avance, et `assistanthammer_gold` est incohérent avec ses deux frères. J'ai suivi
la consigne de la mission (« un item qui exige du code n'est pas de ce lot ») : **rien de
tout ça n'a été ajouté**.

## 3. Textures : SHA-256 de la source contre le fichier posé

Une ligne par texture. Source :
`minecolonies-src/src/main/resources/assets/minecolonies/textures/item/<f>.png`.
Destination : `port-minecolonies/assets/minecolonies/textures/item/<f>.png`.

| Texture | Source `sha256` | Fichier posé `sha256` | Verdict |
| --- | --- | --- | --- |
| `milky_bread.png` | `e6c7b1693d0691b4f05de0fc4c1c74c4d2f6a32fcc1ebf46b7e6a4d6105c051b` | `e6c7b1693d0691b4f05de0fc4c1c74c4d2f6a32fcc1ebf46b7e6a4d6105c051b` | identique |
| `sugary_bread.png` | `fc8527c671e278b60a53af3f69775efd583ed81f80bac2dcafcc7c2b8681aba5` | `fc8527c671e278b60a53af3f69775efd583ed81f80bac2dcafcc7c2b8681aba5` | identique |
| `golden_bread.png` | `0e2313e32e27fefd0a82d4adc26ff733662e2539c8cb2ca5c25b0937def3a2e8` | `0e2313e32e27fefd0a82d4adc26ff733662e2539c8cb2ca5c25b0937def3a2e8` | identique |
| `chorus_bread.png` | `91e739b3dbb19e1cbc1d385a15c200c3786ee72eef024542d371649e7adbe58b` | `91e739b3dbb19e1cbc1d385a15c200c3786ee72eef024542d371649e7adbe58b` | identique |
| `moneygold.png` | `7cc0f6cfdb5e235e0c91e17e23acddaafd046f3683ab8ee2382c69836c108a9d` | `7cc0f6cfdb5e235e0c91e17e23acddaafd046f3683ab8ee2382c69836c108a9d` | identique |

`moneygold.png` n'est pas renommée : le modèle Java de `adventure_token`
(`minecolonies-src/…/models/item/adventure_token.json`) pointe `minecolonies:item/moneygold`,
et le port copie les modèles verbatim. Un seul fichier sert donc le jeton — aucun autre item
du port ne référence cette texture aujourd'hui.

La chaîne complète est vérifiée pour **les 112 items** : `outils/check_item_chain.py` →
`# items declares : 112 / # chaine complete : 112 / # chaine cassee : 0`.

## 4. Clés de langue — `LANG_content_items_reste.json` uniquement

Aucune écriture dans `assets/minecolonies/lang/en_us.json` (autre session).

| Clé | Valeur (source `lang/manual_en_us.json`) |
| --- | --- |
| `item.minecolonies.milky_bread` | Milk-Infused Bread (`:325`) |
| `item.minecolonies.sugary_bread` | Sweet Bread (`:326`) |
| `item.minecolonies.golden_bread` | Golden Bread (`:327`) |
| `item.minecolonies.chorus_bread` | Chorus Fruit Bread (`:328`) |
| `item.minecolonies.adventure_token` | Monster Encounter token (`:330`) |
| `com.minecolonies.coremod.item.milky.bread.gui` | Removes potion effects (`:2022`) |
| `com.minecolonies.coremod.item.sugary.bread.gui` | Boosts speed and removes poison effect (`:2021`) |
| `com.minecolonies.coremod.item.golden.bread.gui` | Instantly heals 2 hearts (`:2023`) |
| `com.minecolonies.coremod.item.chorus.bread.gui` | Teleports you to the surface (`:2024`) |
| `com.minecolonies.coremod.item.adventure.token.gui` | This token represents an encounter with a monster, and is not useful outside of a Minecolonies adventure simulation (`:331`) |
| `com.minecolonies.coremod.item.adventure.token.name.gui` | Encounter with: (`:332`) |

Les six clés `com.minecolonies.coremod.item.*.gui` sont les infobulles que
`appendHoverText` ajoute (`ItemMilkyBread.java:58`, `ItemSugaryBread.java:60`,
`ItemGoldenBread.java:59`, `ItemChorusBread.java:61`, `ItemAdventureToken.java:43`). Rien ne
les lit encore — l'infobulle est du code (`appendHoverText`), et le hook n'est pas souscrit —
mais la traduction est copiée telle quelle pour que le jour du hook il n'y ait que du code à
écrire. `fr_fr` reste vide, comme dans les `LANG_*.json` des sessions précédentes.

## 5. Compteurs avant / après

| | avant ce tour | après |
| --- | ---: | ---: |
| fichiers `data/minecolonies/horizon/item/` | 107 | **112** |
| items Java portés sur 148 | 107 | **112** |
| items manquants | 41 | **36** |
| dont contenu pur | 5 | **0** |
| textures copiées | – | 5 |
| clés de langue | – | 11 (5 noms + 6 infobulles) |

Répartition des 36 restants : 18 œufs, 5 parchemins, 8 outils, 3 items à tick/entité,
2 items-blocs.

Et les trois familles que la mission nommait sont soldées : **armures : 0 restante** (les 8
pièces pirate, les 4 pièces de plaque, `santa_hat`, les 4 mailles de tamis sont dans le port) ;
**matériaux : 0 restant** (`adventure_token` était le seul, il est porté) ; **nourriture :
0 restante** (les quatre pains portés, les 60 plats et les 15 cultures étaient déjà là —
les cultures par leur bloc, `core/blocks/MinecoloniesCropBlock.java:226-229`).

### 5.1 Ce qui reste à faire, hors de mes fichiers

- **Les onglets créatifs** : `data/minecolonies/horizon/creative_tab/food.json` liste
  `minecolonies:manchet_bread` (`:51`) mais pas les quatre pains, et
  `general.json` ne nomme pas `adventure_token` (`grep` sans résultat). Ce dossier n'est pas
  dans mon lot (une autre session l'édite en ce moment : `git status` le montre modifié), donc
  mes cinq items existent mais n'apparaissent dans aucun onglet. À ajouter par la session qui
  tient les onglets.
- **Les recettes** : les quatre pains ne sont produits par **aucune** recette au format
  vanilla — la source Java ne livre aucun fichier de recette qui les nomme
  (`grep -rl "milky_bread" src/main/resources/data` → rien ; le dossier
  `data/minecolonies/recipes/` n'existe même pas dans ce dépôt), et le port non plus. Ils
  sortent du **fournil des colons**, un système à part
  (`DefaultBakerCraftingProvider.java` : `sugary_bread` `:75`, `milky_bread` `:84` et `:93`,
  `golden_bread` `:102`, `chorus_bread` `:110`). Ces `crafterrecipes` ne se chargent pas comme
  des recettes vanilla (`MANQUANTS.md`, dernière section) : c'est un chantier séparé, et il ne
  bloque pas l'item.

## 6. Ce que je n'ai pas pu vérifier

1. **Rien n'a été chargé par Horizon.** Pas de toolchain Rust et pas de jeu dans ce
   conteneur : les cinq JSON n'ont jamais été lus par le moteur. Ce que j'ai vérifié est la
   *forme* attendue, lue dans le code de l'hôte — `template` / `components` dans
   `crates/horizon-mod-vocab/src/content/content_declarations.rs:244-266`,
   `minecraft:food.can_always_eat` dans
   `crates/horizon-protocol/src/item/hash/exact.rs:65` et `horizon-client/src/item_sync.rs:155-162`,
   `minecraft:consumable.consume_seconds` dans `horizon-client/src/item_sync.rs:336-345`.
   **À vérifier par une compilation.**
2. **Le contenu exact du gabarit `minecraft:bread` en 26.3.** Je ne l'ai pas lu dans le
   catalogue vanilla ; j'ai choisi `minecraft:bread` parce que c'est un pain, à pile 64 et
   sans effet de consommation — donc un gabarit qui n'ajoute aucun comportement. Si son
   `minecraft:consumable` portait autre chose que 1,6 s, mes patches l'écrasent de toute
   façon (`consume_seconds` est explicite pour les quatre).
3. **L'apparence des modèles.** Aucun rendu possible : les PNG ont le bon SHA-256, les
   modèles ont la bonne forme, mais je n'ai pas vu l'item à l'écran.
4. **Les textures des 107 items antérieurs** : `check_item_chain.py` dit 112/112, ce qui
   couvre tout le dossier — donc aucun item déclaré n'a de texture manquante — mais ce
   contrôle ne dit rien de la *justesse* visuelle (une texture partagée par erreur passerait).
5. **La course avec les autres sessions.** Le dossier est partagé : `models/item/` est passé
   de 156 à 159 fichiers pendant ma session. Je n'ai créé que des noms neufs
   (`milky_bread`, `sugary_bread`, `golden_bread`, `chorus_bread`, `adventure_token`) et
   relu chaque fichier après écriture ; un autre agent écrivant le même nom écraserait mon
   travail sans que je le voie.
6. **Le doublon potentiel d'effets** signalé au §1.2 dépend d'une décision qui n'est pas la
   mienne : si l'orchestrateur préfère porter `clear_all_effects` / `apply_effects` /
   `remove_effects` en données et *retirer* `AfterEating` de `food.rs`, c'est un autre
   arbitrage, à faire d'un seul côté.

## 7. Annexe — les 112 items portés, mesurés

Sortie de `outils/compare_items.py` (`OK <id>`), triée. **†** = posé par cette session.

| | | | | |
| --- | --- | --- | --- | --- |
| `adventure_token` **†** | `apple_pie` | `assistanthammer_gold` | `baked_salmon` | `banner_rally_guards` |
| `borscht` | `bread_dough` | `build_goggles` | `butter` | `cabochis` |
| `cake_batter` | `cheddar_cheese` | `cheese_pizza` | `cheese_ravioli` | `chicken_broth` |
| `chorus_bread` **†** | `clipboard` | `colony_banner` | `colonymap` | `compost` |
| `congee` | `cooked_rice` | `cookie_dough` | `corn_chowder` | `cornmeal` |
| `creamcheese` | `eggdrop_soup` | `eggplant_dolma` | `feta_cheese` | `fish_dinner` |
| `fish_n_chips` | `flatbread` | `fried_rice` | `golden_bread` **†** | `hand_pie` |
| `iron_scimitar` | `kebab` | `kimchi` | `lamb_stew` | `large_empty_bottle` |
| `large_milk_bottle` | `large_soy_milk_bottle` | `large_water_bottle` | `lembas_scone` | `magicpotion` |
| `manchet_bread` | `manchet_dough` | `meat_ravioli` | `milky_bread` **†** | `mint_jelly` |
| `mint_tea` | `mintchoco_cheesecake` | `mistletoe` | `muffin` | `muffin_dough` |
| `mushroom_pizza` | `mutton_dinner` | `pasta_plain` | `pasta_tomato` | `pea_soup` |
| `pepper_hummus` | `pierogi` | `pirate_boots` | `pirate_cap` | `pirate_chest` |
| `pirate_hat` | `pirate_leggins` | `pirate_legs` | `pirate_shoes` | `pirate_top` |
| `pita_hummus` | `plain_cheesecake` | `plate_armor_boots` | `plate_armor_chest` | `plate_armor_helmet` |
| `plate_armor_legs` | `polenta` | `potato_soup` | `pottage` | `questlog` |
| `ramen` | `raw_noodle` | `raw_pumpkin_pie` | `resourcescroll` | `rice_ball` |
| `santa_hat` | `schnitzel` | `sifter_mesh_diamond` | `sifter_mesh_flint` | `sifter_mesh_iron` |
| `sifter_mesh_string` | `soysauce` | `spear` | `spicy_eggplant` | `spicy_grilled_chicken` |
| `squash_soup` | `steak_dinner` | `stew_trencher` | `stuffed_pepper` | `stuffed_pita` |
| `sugary_bread` **†** | `supplycampdeployer` | `supplychestdeployer` | `sushi_roll` | `tacos` |
| `tofu` | `tortillas` | `veggie_quiche` | `veggie_ravioli` | `veggie_soup` |
| `yogurt` | `yogurt_with_berries` | | | |

112 lignes, et les 36 du §2 complètent les 148 de l'initialiseur.
