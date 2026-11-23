# Audit de fidélité — `src/ui_window_12` contre le Java de MineColonies

Machine : Debian 192.168.50.10, sources Java dans
`/home/zaccou/opencode-server/workspace/minecolonies-src` (branche de référence du port,
MineColonies 1.20.1). Fichiers audités : les six fichiers du module, plus `MANQUANT.md`.

## 0. D'où vient la liste de travail

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md` dans le dossier** : c'est le premier
audit. La liste de travail vient donc de `MANQUANT.md` (9 sections) et des doc-comments des
six fichiers — chaque `fichier.java:ligne` cité est devenu une ligne à vérifier.

Les quatre fenêtres sont réellement celles décrites, et les six messages réellement ceux
nommés :

| Fenêtre | Classe Java | XML | Vérifié |
| --- | --- | --- | --- |
| mine | `WindowHutMinerModule.java` | `layoutminermodule.xml` | oui |
| gardes | `WindowMineGuardModule.java` | `layoutguardlist.xml` | oui |
| tâches | `WindowHutRequestTaskModule.java` | `layouttasklist.xml` | oui |
| recettes | `WindowListRecipes.java` | `layoutlistrecipes.xml` | oui |

Ce que l'audit a trouvé, par gravité : **une règle fausse sur la donnée** (les sorties
affichées d'une recette, §1), **un état décidé sur une copie périmée** (le clic d'un garde,
§2), **un panneau que Java n'écrit jamais et que le port disait vide** (§3), **quatre textes
qui disent autre chose que le champ qu'ils décrivent** (§4, §5, §7, §9.1), **quatre
compteurs faux** (§6), et une série de citations de lignes fausses (§11) — le module n'a de
valeur que par ses citations, donc une ligne fausse est un défaut.

## 1. `recipes.rs` — la sortie affichée ne suivait pas le type de recette

**Java.** `WindowListRecipes.java:179-180` :

```java
List<ItemStack> displayStacks = recipe.getRecipeType().getOutputDisplayStacks();
icon.setItem(displayStacks.get((lifeCount / LIFE_COUNT_DIVIDER) % (displayStacks.size())));
```

Et les deux types ne répondent pas la même chose :

- `ClassicRecipe.java:30-41` : la sortie principale **si elle existe ou s'il n'y a aucune
  secondaire** (`:34`), puis `addAll(recipe.getSecondaryOutputs())` (`:38`) ;
- `MultiOutputRecipe.java:29-40` : la principale si elle existe (`:33-36`), puis
  `recipe.getAlternateOutputs()` (`:37`) — les secondaires n'y entrent **jamais**.

**Ce que le port faisait.** `Row::from_crafter` prenait `result` + `alternate_output` pour
tous les types, et sa doc affirmait qu'« `additional-output` n'y est pas ». Vrai pour
`multi_output`, faux pour `classic` : une recette classique à `additional-output` — le cas
ordinaire d'une fonderie qui rend aussi des scories — **perdait ses sorties secondaires**,
alors que Java les fait clignoter.

**Correction.** Nouvelle fonction `recipes::output_stacks(&CrafterRecipe)` qui lit
`CrafterRecipe::storage_type()` et applique la règle du type. Le port avait déjà la règle
écrite ailleurs : `StorageType::shows_secondary()` (`src/crafting/kinds.rs:501-510`) — la
dupliquer ici aurait été la troisième copie. `from_crafter` ne choisit plus la liste, il
appelle la fonction ; `None` signifie maintenant « aucune sortie à afficher » (le cas où
Java lève `ArithmeticException` sur `% 0`), et non plus « pas de `result` » — une recette
de butin avec une seule sortie secondaire garde donc sa ligne, comme dans Java.

La fonction suit aussi le **stockage**, pas le fichier : `RecipeStorage.processInputsAndTools`
(`api/crafting/RecipeStorage.java:381-390`) retire de la liste des secondaires toute pile qui
correspond à une entrée et la range dans les `tools` (la pile rendue au joueur). Une recette
qui déclare un `additional-output` égal à une de ses entrées — un seau rendu — n'affiche
donc **pas** ce seau, et `duplicates_an_input` le fait ici aussi.

**Tests ajoutés** (`recipes.rs`) :

- `a_classic_recipe_shows_its_secondary_outputs_and_a_multi_output_its_alternates` :
  classique → `[iron_ingot ×2, stone ×1]` ; multi-output → `[wheat ×1, carrot ×3]` et
  **pas** `stone` ; l'icône alterne bien entre les deux (`output_at(0)`, `output_at(30)`) ;
- `a_recipe_with_no_output_at_all_has_no_line_and_one_with_a_secondary_output_still_has`.

## 2. `guards.rs` — le clic décidait sur l'état du dernier rendu, pas sur la donnée

**Java.** `WindowMineGuardModule.java:51-77`, le gestionnaire lit la donnée **vivante** :
`guardbuilding.getMinePos()` (`:58`, `:68`) et `assignedGuards < getMaxGuards()` (`:60`).
`updateElement` (`:161-189`) écrit un état pour l'image courante, mais le clic ne le relit
pas.

**Ce que le port faisait.** `Guards::click` prenait `line.button`, c'est-à-dire la valeur
calculée au dernier `refresh()`. Une ligne dessinée à un niveau N puis cliquée après une
montée de niveau gardait son refus, et une tour repointée entre-temps gardait son
« assigner » — l'inverse de ce que Java exécute.

**Correction.** `click` recalcule l'état avec `state_of()` sur la tour et le garde désignés
par la ligne (quelques lignes, aucun changement d'API). Le commentaire cite les trois lignes
de Java qui l'exigent.

**Test ajouté** : `a_click_decides_on_the_live_tower_and_not_on_the_row_it_was_drawn_with`
— ligne périmée « pleine » + niveau 5 → le clic affecte quand même ; ligne périmée
« pleine » + tour pointée ailleurs → `MinePostTakenElsewhere`.

## 3. `recipes.rs` — `res6` n'est jamais vide dans Java, il n'est jamais écrit

**Java.** `WindowListRecipes.java:249-260`, la branche des **quatre** entrées :

```java
res1 = input(0); res2 = input(1); res3 = EMPTY; res4 = input(2); res5 = input(3);
for (int i = 6; i < 9; i++) { res(i + 1) = EMPTY; }     // res7, res8, res9
```

`i` part de **6**, donc la boucle écrit `res7`, `res8`, `res9` — et **`res6` n'est écrit
nulle part**. Le panneau réutilisé par `ScrollingList` garde l'icône de la ligne
précédente.

**Ce que le port faisait.** `slots_of` rendait `[Option<usize>; 9]`, `None` valant « vide »,
et sa doc annonçait « laisse 3 et 6 à 9 vides » : 6 n'est pas vidé, il est *laissé tel
quel*. C'est exactement le défaut que le module reproche ailleurs (`Row::priority`,
`Row::name`), non modélisé ici.

**Correction.** `Cell::{Item(usize), Empty, Unwritten}` remplace `Option<usize>`, et
`slots_of(4)` marque `res6` **`Unwritten`** au lieu de `Empty`. Les deux autres branches
(`:237-247`, `:263-266`) écrivent bien les neuf panneaux : elles restent `Item`/`Empty`.

**Tests.** `four_inputs_are_laid_out_in_a_cross_and_the_rest_in_a_row` réécrit (attente
fausse tranchée contre `:256`) : `cross[5] == Cell::Unwritten`, `cross[6..9] == Cell::Empty`,
et les branches à 0/1/2/3/5/12 entrées vérifient qu'aucun `Unwritten` n'y apparaît.

## 4. `refusal.rs` — `WorkOrderExists` : la doc dit « brute », le code passe `+ 1`

**Le défaut.** `Refusal::WorkOrderExists { level }` était documenté « la profondeur du
couple stocké, **brute** … c'est la valeur que la recherche d'ordre de travail compare ».
Or `miner::Levels::repair` construit `Refusal::WorkOrderExists { level: level.depth
.wrapping_add(1) }`, et le test du module l'assure explicitement (« the refusal names the
depth the player sees »). Les deux moitiés se contredisaient, et c'est la doc qui mentait.

**Java.** La ligne affiche `getB() + 1` (`WindowHutMinerModule.java:102-106`) ; la recherche
compare `getB()` brut (`MinerLevelManagementModuleView.java:106`). Le refus porte la valeur
que le joueur lit, donc `+ 1`.

**Correction.** Doc réécrite : la valeur est celle de la ligne (`getB() + 1`, le « Y depth
fix »), et la valeur brute est nommée à sa place (`miner::Level::depth`).

## 5. `guards.rs` / `MANQUANT.md` §7 — « le libellé n'est écrit que dans deux branches » : c'est l'état

**Java.** `WindowMineGuardModule.java:161-189` :

| Branche | `setText` | `setEnabled` |
| --- | --- | --- |
| tour sans mine, sous le plafond (`:162-172`) | oui (`:164`) | oui, `true` (`:171`) |
| tour sans mine, au plafond (`:165-168`) | oui (`:164`) | oui, `false` (`:167`) |
| tour sur cette mine (`:174-177`) | oui (`:176`) | **non** |
| tour sur une autre mine (`:178-182`) | oui (`:180`) | oui, `false` (`:181`) |
| citoyen non chargé (`:185-189`) | **non** | oui, `false` (`:188`) |

Le libellé est donc écrit **partout où il y a quelque chose à écrire** ; ce qui manque dans
une branche sur trois, c'est `setEnabled` — et c'est précisément le mécanisme de recyclage
que `MANQUANT.md` §7 invoque.

**Correction.** `MANQUANT.md` §7 dit maintenant ce fait-là. Dans `guards.rs` :
`ButtonState::label()` documente les quatre branches qui écrivent un libellé ;
`ButtonState::is_enabled()` dit qu'il répond pour le **port** (un widget qui recrée ses
panneaux n'a pas d'état à hériter) ; nouvelle méthode `ButtonState::writes_enabled()` qui
dit, branche par branche, si Java écrit l'état — `CanUnassign` répond `false`.

**Test.** Assertions ajoutées dans
`the_three_button_states_come_from_the_mine_and_the_cap` : les quatre états à libellé en ont
un, `CanUnassign.writes_enabled()` est faux alors que `is_enabled()` est vrai (divergence
nommée), `UnknownGuard.writes_enabled()` est vrai (`:188`).

## 6. Quatre compteurs faux

Deux d'entre eux sont le même fait répété dans deux fichiers (le nombre de textes d'une
ligne de tâche) ; les quatre sites sont corrigés.

| Où | Ce qui était écrit | Ce que Java dit |
| --- | --- | --- |
| `recipes.rs`, doc de `MODULE_KEYS` | « Trois bâtiments en ont deux … un en a trois (`smelter_smelting`, `smelter_orebreak`) » | **six** bâtiments en ont deux (alchimiste, boulanger, cuisinier, teinturier, souffleur de verre, fonderie), **aucun** n'en a trois ; 28 clés sur 22 bâtiments, dont 16 à une seule |
| `tasks.rs`, doc de module ; `mod.rs` (tableau) ; `mod.rs` §2 des prémisses | « quatre textes » par ligne de tâche | **trois textes** (`requester`, `shortDetail`, `priority`) et **deux icônes** (`deliveryImage`, `detailIcon`) — `layouttasklist.xml:9-15` |
| `guards.rs`, commentaire `// exhaustive` de `ButtonState` | « les cinq branches de Java, plus le trou » | Java a **six** branches (`:154-189`) ; cinq sont représentables, la sixième (`:157`, citoyen chargé dont le bâtiment n'est pas une tour → **aucune** écriture) ne l'est pas |
| `mod.rs` §2 des prémisses, ligne des tâches | « un détail et une priorité » | idem : deux icônes en plus |

Les 28 clés, elles, sont justes : `grep 'CraftingModuleView::new'` en trouve 28 dans
`BuildingModules.java:126-625`, et la liste du port est identique, dans le même ordre.

## 7. `tasks.rs` — `getDisplayIcon()` n'est pas un objet, c'est une texture

**Java.** `WindowHutRequestTaskModule.java:115-116` :

```java
final Image logo = rowPane.findPaneOfTypeByID(DELIVERY_IMAGE, Image.class);
logo.setImage(request.getDisplayIcon(), false);
```

`IRequest.getDisplayIcon()` répond une `ResourceLocation` de **texture**
(`IRequest.java:270-278`), `MISSING` par défaut (`AbstractRequest.java:429-434`). Le panneau
`deliveryImage` est une `Image` (`layouttasklist.xml:9`) : il ne peut pas dessiner un objet.

**Ce que le port faisait.** `Row::icon: ItemName`, alimenté par `request.item()`, avec la doc
« `request.getDisplayIcon()` (`:115-116`) : toujours écrite, jamais vide dans Java ». Le nom
du champ et la citation désignaient deux choses différentes, et le panneau du type qui n'est
pas celui de la donnée.

**Correction.** Champ renommé `Row::item`, doc qui dit ce qu'il porte **et** ce qu'il ne
porte pas : l'objet de la requête, pas la texture que le panneau dessine. La texture
manquante est une ligne de plus dans `MANQUANT.md` §2.

**Test ajouté** : `the_row_carries_the_request_object_and_not_a_texture`.

## 8. `tasks.rs` — l'ordre des panneaux n'était pas celui de Java

`ROW_PANES` était documenté « dans l'ordre où Java les écrit » et listait `…, shortDetail,
priority, deliveryImage, detailIcon`. Java écrit `detailIcon` (`:96`) **avant**
`shortDetail` (`:101`), puis `priority` (`:111`), puis `deliveryImage` (`:116`). Ordre
corrigé : `[REQUESTER, DETAIL_ICON, SHORT_DETAIL, PRIORITY, DELIVERY_IMAGE]`.

Et `Tasks::rows` passe `None` comme parent pour toutes les lignes : c'est la conséquence de
`IRequest.getParent()` (`IRequest.java:121`), que `crate::requests::Request` ne porte pas. Ce
n'était pas écrit ; la doc de `rows` le dit maintenant, avec le renvoi à `MANQUANT.md` §2 et
le fait que la flèche n'est atteignable que par `Row::of`.

## 9. `miner.rs` — trois prémisses du source, corrigées

1. **« le couple stocké porte la coordonnée du plafond, la fenêtre affiche celle du sol »**
   est une interprétation que Java ne donne pas. `MinerLevel.depth` est documenté « the
   depth of the level stored as the y coordinate » (`MinerLevel.java:68-70`), et le seul
   commentaire de Java sur le `+1` est « Extra 1 is for Y depth fix »
   (`WindowHutMinerModule.java:102-106`). La doc dit désormais cela, sans plafond ni sol.
2. **« les trois conditions de Java, dans son ordre »** était faux : `Levels::mine` teste la
   borne avant `index == current`, quand Java teste `row != current` d'abord (`:73`). Le nom
   du refus change dans un seul cas (`index` à la fois courant et hors bornes : Java se tait,
   le port nomme la borne) ; aucun des deux n'envoie de message ni ne déplace `current`. La
   doc le dit et un test le fixe.
3. **`repair` refuse là où Java envoie.** `repairClicked` envoie sans condition (`:58-63`) et
   `MinerLevelManagementModule.repairLevel` (`:266-282`) monte la structure du niveau reçu
   **sans chercher d'ordre existant**. Le seul garde-fou de Java est le bouton grisé (`:99`).
   Le port refuse ; c'est une politique **plus stricte** que Java, et c'était présenté comme
   si Java refusait aussi. Doc corrigée, et le test porte le commentaire qui empêche de
   croire que Java bloque.

**Argument renommé** : `visible(quarriers_assigned)` laissait croire à un nombre de
carriers ; Java teste `module.getJobEntry() == quarrier && !getAssignedCitizens().isEmpty()`
(`MinerLevelManagementModuleView.java:88-93`), donc c'est **le nombre de citoyens du module
`quarrier`**. Paramètre renommé `citizens_in_quarrier_module`, doc de la conjonction.

## 10. `refusal.rs` — refus à deux et trois sites

| Refus | Sites Java | Corrigé |
| --- | --- | --- |
| `RecipeAlterationForbidden` | `WindowListRecipes.java:85-86` (bouton masqué), `:150-154` (clic ignoré), **`:202-204`** (`remove.off()`) | le troisième site ajouté, plus la source unique de la condition (`CraftingModuleView.java:145-148`) |
| `MineAtCapacity` | `:165-168` (bouton), `:122-137` (plafond), **`:60`** (gestionnaire) | le site du gestionnaire ajouté |
| `NoSuchRow` | `WindowListRecipes.java:140`, `CraftingModuleView.java:275` | la citation `:336` était fausse : `:336` est le `}` de la classe |
| `EdgeOfList` | `CraftingModuleView.java:231-250` | `:220-240` était faux |
| `TaskMissing` | `WindowHutRequestTaskModule.java:56` | juste |

Les dix autres refus n'ont qu'un site dans Java, ou les deux qu'ils citent déjà
(`WorkOrderExists` `:99` + `MinerLevelManagementModuleView.java:104-115` ; `CurrentLevel`
`:100` + `:73` ; `MinePostTakenElsewhere` `:178-182` + `:58-74` ; `GuardUnknown` `:98-101` +
`:185-189`). Sur les treize, **un seul** porte une clé de traduction
(`BuiltinRecipeNeedsControl`, `...removebuiltin`, `WindowListRecipes.java:190-195`) : c'est
vérifié par test.

## 11. Citations de lignes fausses (aucun changement de comportement)

`CraftingModuleView.java` était cité avec un décalage systématique :

| Ce qui était cité | Ce que la ligne dit vraiment | Corrigé |
| --- | --- | --- |
| « les quatre mutations, `:131-352` » | la classe va de 34 à 303 ; les mutations de 217 à 292 | `:217-292` + compteurs `:252-260` |
| `switchOrder` `:220-240` (2 endroits) | `switchOrder` est à **231-250** | oui |
| `toggle` `:334-352` | `toggle` est à **273-292** | oui |
| `openCraftingGUI` `:252-257` | **262-267** | oui |
| compteurs `:242-250` | `getActiveRecipes` 252-255, `getMaxRecipes` 257-260 | oui |
| `getWindow` `:185-190` | `@Override` 185, `@OnlyIn` 186, méthode **187-190** | `:186-190` |
| `toggle(row)` `:336` (refusal.rs) | `recipes.get(row)` est à **275** | oui |
| `removeRecipe` `:217-225` | **217-224** | oui |

Et les citations **internes au port** (elles aussi fausses, donc vérifiées par lecture) :

| Fichier | Citait | Est à |
| --- | --- | --- |
| `MANQUANT.md` §1 | `src/ui/field.rs:120-125` | `Source::Module` à `:122` |
| `MANQUANT.md` §2 | `src/requests/request.rs:56` | `KEY_TYPE` à `:55` |
| `MANQUANT.md` §2, `tasks.rs` | `src/requests/request.rs:120-123` | `Requester` à `:113-116` |
| `MANQUANT.md` §2, `tasks.rs` | `src/requests/request.rs:118-135` | `Request` à `:130-139` |
| `MANQUANT.md` §3 | `src/colony/ordre.rs:109-126` | `WorkOrder` à `109-130` |
| `MANQUANT.md` §4 | `src/ui/screen.rs:76-81` | `Gate` à `88-92` |
| `MANQUANT.md` §5 | `src/crafting/crafter.rs:131-168` | `CrafterRecipe` à `142-179` |
| `MANQUANT.md` §6 | `src/colony/colonie.rs:61-64` | `Citizen` à `114-117` |

## 12. `MANQUANT.md` — une prémisse fausse

§2 disait, pour `request.getRequest() instanceof IDeliverymanRequestable` : « rien : ni type
de requétable, ni **priorité de livraison** ». La seconde moitié est fausse : `Request`
porte `priority` (`src/requests/request.rs:188`, tag `priority`), et c'est cette valeur que
`tasks::Row::priority` affiche. Ce qui manque réellement, c'est le **type** — rien ne dit si
la requête vient d'un livreur, et Java lit la priorité sur l'objet demandé
(`((IDeliverymanRequestable) request.getRequest()).getPriority()`, `:112`). La ligne du
tableau est réécrite dans ce sens.

Le §7 passe de trois à cinq comportements de recyclage de panneaux : `setEnabled` non
réécrit (§5), `res6` jamais écrit (§3), et — nouveau, sans changement de code — l'infobulle
du demandeur, que la branche sans parent (`WindowHutRequestTaskModule.java:80-83`) ne retire
pas, si bien qu'une ligne simple qui suit une ligne parente garde l'ancienne. Le champ
`Row::requester_tip` le dit.

## 13. Ce qui a été vérifié et qui est juste

Pour que le rapport dise aussi ce qui n'a pas bougé :

- **Conditions d'affichage des boutons**, une par une : `repair = !doesWorkOrderExist`
  (`:99`), `mine = !isCurrentLevel` (`:100`), les cinq branches du bouton de garde
  (`:162-189`), `crafting` et `recipestatus` = `isRecipeAlterationAllowed()` (`:85-86`),
  `remove` `on/off/disable` (`:185-206`), `toggle` visible et son libellé (`:221-232`), et
  les deux `up`/`down` que Java n'éteint jamais. Aucune fenêtre ne montre une action
  interdite.
- **Plafond de gardes** : `getMaxGuards` (`:122-137`), cinq cas et un `default` à zéro —
  `max_guards` est identique, y compris pour un niveau 0 ou négatif.
- **Filtre de la liste des gardes** : `PATROL_MINE` seulement (`:88-90`), comptage par tour
  (`:94-97`), citoyen absent ajouté quand même (`:98-101`), avertissement sur liste vide
  (`:104-111`), sortie anticipée si la hutte manque (`:84-87`).
- **Quatre réglages** `guard_task` (`GuardTaskSetting.java:31-34`) : les quatre clés sont
  exactes.
- **Remontée des parents** de tâche (`:65-91`) : la flèche dépend de `parent != null`, et le
  `break` sans remise à `null` (`:69-78`) est bien reproduit (`requester_text`).
- **Couleur** : `DARK_GREEN` si `IN_PROGRESS`, `BLACK` sinon (`:101`, `:106`) ; `RequestState`
  a bien **treize** valeurs (`RequestState.java:18-78`), donc la phrase du module est juste.
- **Priorité collée** au libellé, sans `": "` (`:111-112`) ; `§f` seul retiré (`:106`).
- **Animation de sortie** : diviseur 30 (`WindowConstants.java:922`), `Shift` arrête le
  compteur (`:286-289`).
- **`switchOrder`** : `add(0, remove(i))` en montée, `add(remove(i))` en descente
  (`CraftingModuleView.java:231-250`) — « en tête ou en queue », pas « d'une ligne ».
- **`toggle` / `removeRecipe`** : le compte ne bouge que pour une recette non intégrée
  (`:273-292`, `:217-224`), et une recette désactivée ne compte pas.
- **Panneaux `intermediate`** : `setVisible(true)` rappelé pour un outil (`:213`), commenté
  pour un bloc (`:218`) — le port garde les deux cas séparés.
- **Les 33 clés de module** : 28 recettes + `miner_levels` + `miner_guard_assign` +
  `craft_task_view`, `courier_task_view`, `warehouse_request_queue` (`RequestTaskModuleView`
  a exactement trois sous-classes) ; `src/ui::MODULE_SCREENS` en connaît bien 4.
- **Les six messages** existent dans `src/network/building_modules.rs` avec les champs
  annoncés (`GuardSetMinePos.mine_pos: Option<[i32; 3]>` vérifié).
- **Le module `miner_guard_assign` n'a pas de serveur** (`BuildingModules.java:505-506`,
  `null`) et sa vue ne désérialise rien (`MinerGuardAssignModuleView.java:19-23`) : la
  prémisse du module est exacte.

## 14. Tests — ce qui a été ajouté, et pourquoi aucun n'a été retiré

Aucun test supprimé ni désactivé. Une seule attente existante a été tranchée contre Java :
`four_inputs_are_laid_out_in_a_cross_and_the_rest_in_a_row` attendait `None` (vide) pour
`res6`, alors que `WindowListRecipes.java:256` ne l'écrit pas — l'attente est corrigée en
citant la ligne.

| Test | Fichier | Ce qu'il prouve |
| --- | --- | --- |
| `a_classic_recipe_shows_its_secondary_outputs_and_a_multi_output_its_alternates` | `recipes.rs` | §1 |
| `a_recipe_with_no_output_at_all_has_no_line_and_one_with_a_secondary_output_still_has` | `recipes.rs` | §1 (bord du `% 0`) |
| `four_inputs_are_laid_out_in_a_cross_and_the_rest_in_a_row` (réécrit) | `recipes.rs` | §3 |
| `a_click_decides_on_the_live_tower_and_not_on_the_row_it_was_drawn_with` | `guards.rs` | §2 |
| `the_row_carries_the_request_object_and_not_a_texture` | `tasks.rs` | §7 |
| assertions dans `the_three_button_states_come_from_the_mine_and_the_cap` | `guards.rs` | §5 |
| assertions dans `mining_moves_the_current_index_and_refuses_the_two_bad_rows` | `miner.rs` | §9.2 |
| assertions dans `a_work_order_on_the_main_shaft_blocks_repair_at_its_own_depth_only` | `miner.rs` | §9.3 |

## 15. La commande que j'aurais lancée

Je n'ai lancé **aucune** compilation (deux builds simultanés ont déjà gelé l'hôte). La
commande qui vérifie ce dossier :

```sh
ssh deb '/home/zaccou/bin/port-check ui_window_12'
```

et, si le wrapper n'existe plus, l'équivalent direct :

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 ui_window_12'
```

Attendu : les tests du module, dont les quatre nouveaux. Si quelque chose tombe, la
correction se tranche contre le Java cité ci-dessus, jamais en réécrivant l'attente.

## 16. Ce que je n'ai pas pu vérifier

1. **La compilation.** Aucun `cargo` lancé, par consigne. Les changements de type (`Cell`,
   `output_stacks`, `Row::item`, `writes_enabled`) sont relus à la main, pas compilés ; une
   erreur de type reste possible.
2. **Ce que `getSecondaryOutputs()` contient, aux deux extrémités.** J'ai vérifié le milieu :
   `additional-output` → `recipe.secondary` (`CustomRecipe.java:92`, `:298-317`), puis
   `RecipeStorage.processInputsAndTools` (`:352-390`) filtre (`:358`, les piles vides et le
   build tool), retire les doublons d'entrée vers `tools` (`:381-390`, fait ici) et ajoute
   les **contenants non consommés** quand aucune liste secondaire n'est fournie
   (`:374-379`). Ce dernier cas n'est pas modélisé : `CrafterRecipe` ne calcule pas
   `getCraftingRemainingItem()`, donc une recette de grille dont les contenants comptent
   afficherait **plus** de sorties dans Java que dans le port. Je n'ai pas non plus mesuré
   combien de fichiers de `crafterrecipes/` sont dans ce cas.
3. **Le cas `citizen != null` mais bâtiment non-garde** (`WindowMineGuardModule.java:157`) :
   représentable seulement si une ligne pouvait ne pas avoir de tour, ce que la construction
   actuelle interdit. Nommé dans la doc de `ButtonState`, pas modélisé — et je ne peux pas
   prouver que Java ne l'atteint jamais.
4. **Le rendu lui-même** : les positions, tailles, couleurs et sprites sont dans le XML, et
   ce module ne les porte pas. Rien ici ne prouve qu'un widget placé ailleurs dessine juste.
5. **Les valeurs réelles** : aucun test n'appelle l'hôte ; les noms de citoyens, positions,
   recettes et ordres de travail viennent de l'appelant. Un `main_shaft` mal rempli par
   l'appelant rendrait `repair` faux sans qu'un test d'ici le voie.
6. **`String.format("%02d", …)`** : le port utilise le formatage Rust (`{:02}`). Identique
   pour tout entier positif, et la doc le dit ; je n'ai pas vérifié le comportement Java
   pour un index négatif, qui ne peut pas arriver puisque `index` est un `int` de boucle.
7. **`toShortString()`** : le port écrit `x, y, z`, la forme de `Vec3i`. Je n'ai pas vérifié
   la locale du client ni une éventuelle virgule d'espacement différente.
