# Audit de `src/ui_window_09` — 23/11/2026

**Portée.** Les quatre fenêtres du lot et leurs sept fichiers, relus ligne par ligne contre le
Java : `WindowCrafting`, `WindowFurnaceCrafting`, `WindowField`, `WindowGrave`, plus
`ContainerCrafting`, `ContainerCraftingFurnace`, `ContainerGrave`, `OpenCraftingGUIMessage`,
`AddRemoveRecipeMessage`, `TileEntityScarecrow`, `TileEntityGrave`,
`AbstractTileEntityGrave`, `FarmField`, `windowfield.xml` et les constantes de traduction
citées.

**Méthode.** Chaque citation du module a été ouverte dans le source Java pour vérifier
qu'elle dit ce que le port prétend. Un écart n'est retenu que s'il change une règle, une
valeur ou une ligne citée — pas une tournure de phrase.

**Sur les tests.** Un écart découvert par un audit n'a par définition **aucun test qui
tombait** : s'il en avait eu un, le test aurait échoué plus tôt. Chaque écart ci-dessous
arrive donc avec le test que l'audit **écrit**, et ce test échoue sur le code d'avant (le
diff du 23/11 le montre : la ligne changée est celle que le test neuf interroge). C'est
plus faible qu'un test rouge existant, et c'est dit plutôt que maquillé.

**Un écart sans test, assumé.** §6 et §7 portent sur des commentaires et des noms de
constantes : rien ne les vérifie mécaniquement, et aucune compilation ne le fera. Ils se
relisent à la main, contre la ligne Java citée en regard.

**Résultat.** Le module tient sur l'essentiel : les quatre formules, les seuils, les clés et
les neuf panneaux sont exacts. **Neuf écarts**, dont **un seul change un comportement**
(§2), et dont aucun ne touche la correction du 17/11, qui était juste (§1).

---

## 0. La prémisse du brief est fausse sur un point

Le brief dit : « un refus `MatrixTooSmall` a été ajouté dans `crafting.rs`, avec la citation
`OpenCraftingGUIMessage.java:225`. »

**Cette citation n'est ni dans l'arbre de travail ni dans l'historique.** Vérifié :

```
$ git log --all --oneline -S "OpenCraftingGUIMessage.java:225" -- port-minecolonies/src/ui_window_09/
(rien)
$ wc -l .../OpenCraftingGUIMessage.java
138
```

Le fichier fait **138 lignes** : il ne peut pas avoir de `:225`. L'origine la plus probable
est une transcription de `WindowCrafting.java:225`, qui est la ligne réellement citée par le
refus. Le refus, lui, est bien là et bien fondé (§1) ; ce qui manquait était le **nom du
fichier** dans la citation, pas la ligne.

**Deuxième constat, qui change la façon de lire ce rapport** : les corrections du 17/11 ne
sont pas commitées. `git diff` sur ce dossier montre les changements du 17/11 **et** ceux du
23/11 empilés. L'audit du 17/11 a corrigé, entre autres, deux citations qui pointaient le
mauvais littéral du paquet (`OpenCraftingGUIMessage.java:110` → `:123` pour « Crafting GUI »,
`:82` → `:84` pour « Furnace Crafting GUI »). **Les deux sont justes**, vérifié à la ligne.

---

## 1. `crafting.rs` — `MatrixTooSmall` : le refus est juste, la citation était muette

| | |
| --- | --- |
| **Où** | `src/ui_window_09/crafting.rs:88-91` et `:215` |
| **Java** | `WindowCrafting.java:225`, `:229-231` ; `ContainerCrafting.java:115-122`, `:94` |
| **Écart** | Les trois références sont des lignes **nues** (`:225`, `:229`, `:241`) dans un fichier qui cite six classes Java. Un lecteur peut les attribuer à `OpenCraftingGUIMessage.java`, qui est nommé deux écrans plus haut. |
| **Correction** | `WindowCrafting.java:225` / `:229` / `:241` écrits en toutes lettres, avec la raison. |

**Le refus est-il fondé ?** Oui, et voici la chaîne complète, relue :

- `WindowCrafting.java:141` — `this.completeCrafting = module.canLearn(LARGE_CRAFTING)`. Le
  drapeau de la **boucle** vient du module, et il est lu à la construction de l'écran.
- `ContainerCrafting.java:115-122` — la **taille** de `craftMatrix` vient du booléen du
  **paquet** (`readBoolean()` en `:94`), donc de l'état du module au moment de l'ouverture
  du conteneur.
- `WindowCrafting.java:229-231` — `for (int i = 0; i < (completeCrafting ? 9 : 4); i++)`
  puis `menu.craftMatrix.getItem(i)`. `TransientCraftingContainer.getItem` délègue à une
  `NonNullList` : au-delà de la taille, `IndexOutOfBoundsException`.

Un module qui gagne `LARGE_CRAFTING` pendant que l'écran est ouvert donne donc 9 lectures
sur une matrice de 4 cases. `Refusal::MatrixTooSmall { wanted: 9, have: 4 }` est la
traduction exacte de cette exception, et le test
`a_matrix_shorter_than_the_loop_is_refused_instead_of_read_past` la couvre dans les deux
sens (y compris le cas inverse, où Java lit 4 cases d'une matrice 3×3 sans rien dire et que
le port laisse passer — fidèle).

**Corroboration indépendante** : `src/jei_transfer/mod.rs:158-163` nomme le même désaccord
pour le dépôt JEI (`CraftingGuiHandler.java:67-73`), avec la même mécanique. Deux modules,
un seul défaut de Java : le port est cohérent avec lui-même.

---

## 2. `plot.rs` — le diviseur négatif n'est pas une exception Java

| | |
| --- | --- |
| **Où** | `src/ui_window_09/plot.rs:267-276` (`next_width`), doc `:253-266` |
| **Java** | `WindowField.java:189` |
| **Écart** | Le code refusait `modulus <= 0` ; Java ne lève que sur **exactement** zéro. |
| **Test qui échoue sans la correction** | `a_negative_divisor_is_computed_like_java_and_not_refused` (ajouté) |

Java écrit :

```java
int newRadius = (currentValue % Math.min(currentValue+leftOver, MAX_RANGE)) + 1;   // :189
```

`%` en Java lève `ArithmeticException` sur un diviseur **nul** et rien d'autre. Sur un
diviseur négatif il se calcule, et comme le dividende (`currentValue`, borné à 20 par
`setFieldSize`) est positif ou nul, le reste l'est aussi : **la largeur rendue n'est jamais
négative**. La justification écrite dans le module (« donnerait une largeur négative que
`setFieldSize` écrirait telle quelle ») était donc fausse.

Cas concret, composé bricolé `sizes = [0, 0, 0, 110]` (est hors bornes) :

```
sum = 110, leftOver = 20 - 110 = -90                     (:184-185)
nord : current = 0, diviseur = min(0 - 90, 20) = -90     (:189)
       0 % -90 + 1 = 1        ← Java calcule, le port refusait
est  : current = 110, diviseur = min(110 - 90, 20) = 20
       110 % 20 + 1 = 11
```

Le port calcule maintenant les deux, et refuse le seul cas qui lève — celui que le test
`a_side_at_zero_on_a_full_field_is_refused_instead_of_dividing_by_zero` couvre déjà
(`[0, 20, 0, 0]`, nord : diviseur nul). `%` de Rust tronque vers zéro comme celui de Java,
donc la traduction est directe.

**Détail fidèle au source que le port séparait mal** : la valeur peut dépasser `MAX_RANGE`
(`20 % -80 + 1 = 21`). Java **envoie** 21 dans `FarmFieldPlotResizeMessage` (`:193`) et
l'affiche (`:191`), puis `setFieldSize` la borne à 20 (`:190`,
`TileEntityScarecrow.java:106`). `Step::Resize::value` porte donc la valeur envoyée et
`Snapshot::sizes` la valeur écrite : c'est bien ce que fait le code, et le nouveau test
l'épingle.

---

## 3. `grave.rs` — une quatrième branche morte que le compte ignorait

| | |
| --- | --- |
| **Où** | `src/ui_window_09/grave.rs` (table du module, `uses_large_blit`, `ROW_BRANCHES`), `mod.rs` (tableau des comptes) |
| **Java** | `WindowGrave.java:123` et `:129-141` |
| **Écart** | Le module comptait **trois** branches dépendant des rangées ; la classe en a **quatre**. |
| **Test qui échoue sans la correction** | `the_four_row_branches_all_take_their_small_side_for_a_real_grave` (ajouté) |

`renderBg` choisit sa mise en page avec `if (inventoryRows < SLOTS_EACH_ROW)` (`:123`). Une
tombe fait **toujours** six rangées (`:93` ; `TileEntityScrarecrow` mis à part, c'est
`AbstractTileEntityGrave.java:42` → `DEFAULT_SIZE * 2` = 54, `Constants.java:143`), et
`6 < 9` est vrai : le **petit** `blit` est pris, et le `else` de `:129-141` — celui qui
décale la texture de `EXTRA_OFFSET` et ajoute `EXTRA_HEIGHT` — ne s'exécute jamais.

Les trois branches déjà comptées (texture `:152`, offset du libellé `:109`, élargissement
de l'image `:96`) restent justes ; il en manquait une, et c'est la plus visuelle des quatre.

**Pourquoi c'était cohérent de la compter** : le module compte déjà `:96-99` (une largeur
d'image, donc du dessin) comme branche morte, tout en excluant le dessin par ailleurs. La
quatrième appartient au même ensemble ; l'ignorer faisait diverger le tableau des comptes du
source.

---

## 4. `plot.rs` — un « libellé » que Java n'écrit pas

| | |
| --- | --- |
| **Où** | `src/ui_window_09/plot.rs` (`FIELDS`, panneau `climate`) |
| **Java** | `WindowField.java:140` |
| **Écart** | `PANE_CLIMATE` portait `CROP_CLIMATE` comme **libellé**. |
| **Test qui échoue sans la correction** | `the_climate_is_a_comma_without_a_space_between_keys` (assertion ajoutée) |

Deux panneaux différents se ressemblent et ne se lisent pas pareil :

- le biome (`:128`) : `Component.translatable("com.minecolonies.core.biome").append(…)` —
  le préfixe est **un composant à part**, écrit une fois avant la valeur. C'est un libellé,
  et `BIOME_KEY` est légitimement sa clé ;
- le climat (`:140`) : `Component.translatable(CROP_CLIMATE + "." + preferredBiome.location().getPath())`
  — le préfixe est **répété dans chaque clé**, et les clés sont jointes par une virgule
  (`:136-139`). Il n'y a pas de texte à côté du panneau : il n'y a pas de libellé.

Le port prêtait donc au panneau `climate` un libellé qui aurait affiché
`com.minecolonies.core.tag.crop.biome` une fois pour toutes au-dessus des clés. Corrigé :
`Pane::new(PANE_CLIMATE, Value::Text, Source::Tag)`, avec la raison écrite sur place.

---

## 4 bis. `plot.rs` — deux flèches sur quatre annonçaient un refus inatteignable

| | |
| --- | --- |
| **Où** | `src/ui_window_09/plot.rs`, `BUTTONS` (`dir-resize-north`, `dir-resize-south`) |
| **Java** | `WindowField.java:119-122`, `:171-182` |
| **Écart** | Nord et sud portaient `UnknownDirection` en plus ; ouest et est, non. |
| **Test qui échoue sans la correction** | `the_four_arrows_are_refused_in_the_same_two_ways` (ajouté) |

`registerButton(DIRECTIONAL_BUTTON_ID_PREFIX + dir.getName(), this::onDirectionalButtonClick)`
(`:119-122`) attache le gestionnaire à **chaque id exact**. Un nom qui n'est pas une des
quatre directions n'atteint donc jamais `onDirectionalButtonClick`, et la résolution de
`:176-182` ne peut pas renvoyer `empty` pour un bouton qui existe. `UnknownDirection` est un
refus du **répartiteur** (`Snapshot::click`, quand l'id porte le préfixe sans être un côté),
pas d'un bouton.

La table disait donc deux choses fausses d'un coup : un refus inatteignable, et deux côtés
refusés autrement que les deux autres — ce que rien dans le source ne justifie. Les quatre
flèches portent maintenant `ButtonDisabled` puis `FieldSizeDivideByZero { face }`, dans
l'ordre de Java, et le test épingle l'identité des quatre.

---

## 5. `refusal.rs` — « aucun texte ne vient du client » est faux

| | |
| --- | --- |
| **Où** | `src/ui_window_09/refusal.rs`, en-tête du module et doc de `Refusal::key` |
| **Java** | `WindowField.java:127-143` et `:325-329` |
| **Écart** | Le module affirmait que *tout* texte vu par le joueur vient du serveur. |
| **Test qui échoue sans la correction** | `not_one_of_these_four_windows_explains_a_refusal_to_the_player` (renommé et assertion ajoutée) |

`WindowField` compose du texte côté client, deux fois :

1. `:127-143` — le biome et le climat, que le port porte déjà
   (`plot::biome_text`, `plot::climate_text`) ;
2. `:325-329` — les **infobulles des quatre flèches** :

```java
PaneBuilders.tooltipBuilder()
  .hoverPane(button)
  .append(Component.translatable(PARTIAL_BLOCK_HUT_FIELD_DIRECTION_ABSOLUTE + dir.getSerializedName()))
  .appendNL(Component.translatable(getDirectionalTranslationKey(dir))...)
```

Deux clés (`TranslationConstants.java:738` et `:518-526`), assemblées par la classe, sans
passer par le serveur.

**Ce qui reste vrai, et qui est la règle utile** : aucune des quatre classes n'explique au
joueur **pourquoi un clic n'a rien fait**. Les treize refus gardent donc `key() == None`.
La phrase est corrigée plutôt que supprimée, parce que la partie « refus » était juste et
que c'est elle qui porte la décision de conception.

---

## 6. Citations de conteneurs qui pointaient la ligne de la fenêtre

| | |
| --- | --- |
| **Où** | `src/ui_window_09/mod.rs`, doc de `Menu::{CraftingTable, Furnace, Grave}` |
| **Java** | `ContainerCrafting.java:27`, `ContainerCraftingFurnace.java:30`, `ContainerGrave.java:22` |
| **Écart** | Le texte nommait un `Container*` et citait la ligne de la `Window*` correspondante (`:40`, `:43`, `:16`). |

Les trois lignes citées étaient exactes — pour l'**autre** classe : `:40` est
`public class WindowCrafting`, `:43` est `public class WindowFurnaceCrafting`, `:16` est
`public class WindowGrave`. Les conteneurs sont en `:27`, `:30` et `:22`. Une citation qui
tombe juste sur la mauvaise classe est plus dangereuse qu'une citation absente : elle se
vérifie du premier coup d'œil et ne se relit jamais.

---

## 7. Deux imprécisions de nommage, corrigées au passage

- `refusal.rs` citait la constante `UNIQUE_KEY` pour le message d'échec d'ajout de recette.
  Elle s'appelle `UNABLE_TO_ADD_RECIPE_MESSAGE` (`TranslationConstants.java:274`) ; sa
  **valeur** (`com.minecolonies.coremod.recipe.unable`) était la bonne, et c'est elle que
  le test compare à `ui_window_08::refusal::UNABLE_KEY`. Le nom est corrigé, la valeur ne
  bouge pas.
- `refusal.rs` décrivait ce que `WindowField` cache quand il n'y a pas de colonie comme
  « l'exploitant, la graine et la loupe ». `:253-256` cache quatre choses : l'exploitant,
  le **bouton** de choix de graine, l'icône de la graine et l'icône constante du centre
  (`dir-center`, `windowfield.xml:19`). Il n'y a pas de loupe dans cette fenêtre.

---

## Ce qui a été audité et qui est **juste**

Pour que le rapport serve à quelque chose, la liste de ce qu'il ne faut pas rouvrir :

- **`furnace.rs` : aucun écart.** Les deux widgets (`:119`, `:126`), le libellé (`:115`), la
  fermeture (`:121-124`), JEI (`:132`), l'ordre `canLearn` → entrée → sortie
  (`:141`, `:144`, `:147`), la grille 1 et le bloc intermédiaire **passé** au lieu de déduit
  (`:149`, `AddRemoveRecipeMessage.java:112-126`), les trois emplacements déclarés pour deux
  ajoutés (`ContainerCraftingFurnace.java:99-102` contre `:163`, `:191`, `FURNACE_SLOTS`
  `InventoryConstants.java:96`), le titre du paquet (`OpenCraftingGUIMessage.java:84`) et
  l'absence de sorties secondaires (le constructeur ne les pose jamais) : tout est exact.
- **`crafting.rs`** : les deux drapeaux, les deux textures, `canLearn` comme appartenance
  (`CraftingModuleView.java:155-158`), le titre en dur `container.crafting`
  (`WindowCrafting.java:255`) qui ignore le nom du paquet
  (`OpenCraftingGUIMessage.java:123`), la bascule invisible (`:178`, `:196`) et JEI
  (`:187`). Les neuf cases et les quatre sont bien opposées.
- **`grave.rs`** : `54` emplacements, `6` rangées, les deux seuils `8` et `6` qui ne bougent
  pas ensemble, les quatre textures `gui81/90/99/108`, et le `gui117` qui n'existe pas.
- **`plot.rs`** (hors §2, §4 et §4 bis) : les neuf panneaux dans l'ordre du XML, les quatre ids qui
  sont panneaux **et** boutons (un `ButtonImage` est un panneau dans BlockUI), l'ordre
  `cold, temperate, humid, dry` de `ModTags.java:91`, la virgule nue, le `min` qui borne
  avant le modulo, `Face::index` = `get2DDataValue`, et — le piège du fichier — le nom
  **relatif** qui prend pour référence l'**opposé** du regard
  (`WindowField.java:359`) : le côté que le joueur a dans le dos est celui que l'infobulle
  appelle « le plus proche ». C'est contre-intuitif, c'est le source, et le port le dit.
- **`pane.rs`** : les six sources ajoutées sont justes, `crate::hut::State` n'a
  effectivement pas de largeur de champ, et l'aller-retour avec `src/ui::Field` ne perd
  rien.
- **`mod.rs`** : les comptes (4 fenêtres, 1 XML, 9 panneaux, 10 boutons, 5 ids du XML,
  3 conteneurs, 13 refus) sont exacts, et les tests qui les pincent sont les bons.

---

## Un écart d'ordre entre la doc et le code, corrigé côté doc

`plot.rs` déclarait les refus d'une flèche « dans l'ordre de Java » : `isEnabled`
(`:171-174`), puis la direction (`:179-182`), puis le modulo (`:189`). Le code, lui, résout
la direction **avant** de lire `enabled`, et il ne peut pas faire autrement : `enabled` est
un tableau indexé par le côté, donc il faut le côté pour l'indexer. Aucun écart de
comportement — un bouton fermé est toujours l'un des quatre ids valides — mais la doc
promettait un ordre que le code ne peut pas tenir. La raison est maintenant écrite dans la
doc de `BUTTONS`, et `UnknownDirection` a quitté les deux listes où il prétendait figurer
(§4 bis).

## Ce qui reste ouvert

- **La sortie de recette** d'un établi et d'un four : `MANQUANT.md` §0, inchangé. Le SDK sait
  la calculer **côté serveur** seulement ; ces quatre fenêtres sont côté client. Les états
  continuent de **recevoir** la sortie.
- **`I18n.exists`** : `MANQUANT.md` §3, inchangé. `plot::biome_text` prend
  `translated: Option<&str>` et ne devine pas.
- **Le nombre écrit sur un bouton** : `MANQUANT.md` §1, inchangé. L'API n'a que `Button` et
  `TextField`, et le libellé d'un `Button` est fixe.

## Vérification

Aucune compilation lancée par l'agent (règle absolue n° 2). Les corrections sont de la
donnée, des constantes et des tests, sans nouvelle dépendance ni appel d'API : la
vérification passe par `port-check ui_window_09` côté orchestrateur.
