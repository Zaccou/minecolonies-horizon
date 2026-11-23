# RAPPORT D'AUDIT — `src/ai_work_07` contre le Java de MineColonies

**Mission** : auditer la fidélité du module (mineur du Nether, apiculteur, couture du
composteur) contre `EntityAIWorkNether`, `EntityAIWorkBeekeeper`, `EntityAIWorkComposter`
et leurs classes partagées ; corriger ce que le port affirme et que le Java ne dit pas ;
prouver chaque corrigé par un test.

Pas de compilation, pas de `git`, aucune écriture hors de ce dossier.

---

## 0. Résumé

Cinq écarts trouvés, chacun vérifié à la ligne Java, chacun corrigé ici. Un sixième point
(le défaut par défaut de l'élevage) est signalé sans être changé, §3.

| # | Ce que le port disait | Ce que dit le Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `INVENTORY_FULL → IDLE` et `GATHERING_REQUIRED_MATERIALS → IDLE` à **5** ticks (`STANDARD_DELAY`) | `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` (`AbstractEntityAIBasic.java:226`) et `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)` (`:242`) → **20** | `CORRIGE` |
| 2 | un bloc miné verse son butin **une** fois (`processed.extend(loot)`), quel que soit `count` | la table de butin est roulée **dans** la boucle, une fois par item miné (`:525-531`), donc `count` fois | `CORRIGE` |
| 3 | une pile vide (`count == 0`) est traitée comme les autres : délai posé, pile versée | `else if (!currStack.isEmpty())` (`:513`) : une pile vide est **sautée**, aucun `setDelay` | `CORRIGE` |
| 4 | `has_flower` = « une fleur en main possible » (`facts.rs:526`) | `equipBreedItem` passe d'abord par `checkIfRequestForTagExistOrCreateAsync(FLOWERS, 2)` : il faut **une pile d'au moins deux fleurs** (`AbstractEntityAIBasic.java:1764-1772`) | `CORRIGE` (doc) |
| 5 | « une position marquée non chargée n'est pas de l'air » (`facts.rs:74`) | `Level.getBlockState` hors chunk chargé rend `VOID_AIR` ; `at()` rend `Air`, ce qui est **juste** — c'est la phrase qui était fausse | `CORRIGE` (doc + test) |

Le reste du module tient : les cinq taux du mineur (`:102-106`), les six de l'apiculteur
(`:109-115`), les constantes numériques (40, 5, 20, 2, 100, 120, 400, 0,005, 2,5, 16, 60,
6, 10, 3, 5, 22, 400..799), l'ordre des 16 branches de `decide`
(`:182-312`), les quatre barreaux de `decideWhatToDo` (`:200-259`), les cinq sorties de
`isReadyForBreeding` (`:441-475`), les cinq paliers d'armure (`:110-114`), `xpOnDrop`
(`:599-626`), `checkHeal` (`:955-980`).

**Les deux pièges d'`ai_work_03` ne se répètent pas ici.** (a) Le module ne lit aucun
four : pas de `Furnace::loaded` à filtrer, il n'y a ni four ni fonte dans ces trois
métiers. (b) Il ne lit aucune liste de carburant, ni brute ni active. La seule lecture de
bloc entité du lot est la ruche, et elle arrive par un fait (`Hive`), pas par un scan.
Le module **ajoute** en revanche un `is_loaded` dont aucune règle du Nether ne se sert —
voir §2.5, c'est une phrase fausse, pas un filtre manquant.

**Pas de doublon avec `crate::ai_build::crafter`** : le module ne porte ni les six cibles
ni les huit sorties de `getRecipe`/`craft` ; la moitié crafting arrive comme un fait
(`CrafterState`) et c'est déclaré (`MANQUANT.md` §4). Aucune durée de craft n'est recopiée
ici — les seules durées du module sont des taux de cible, et c'est le n°1 qui était faux.

---

## 1. Tableau des règles vérifiées

`Rust` = la ligne **après** correction. Verdict : `OK`, `CORRIGE`, `MANQUE` (déclaré).

### 1.1 Mineur du Nether — `nether.rs`, `mod.rs`

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 1 | cinq cibles propres au taux 40 | `nether.rs:717-765` | `EntityAIWorkNether.java:102-106`, `:71` | OK |
| 2 | `START_WORKING → decide` à 5 | `nether.rs:720-729` | `AbstractEntityAICrafting.java:166`, `AbstractEntityAIBasic.java:100` | OK |
| 3 | `IDLE → START_WORKING` à 20 | `mod.rs:302-319`, `:197` | `AbstractEntityAICrafting.java:164` | OK |
| 4 | condition `hasWorkToDo()` de cette ligne | absente, déclarée | `EntityAIWorkNether.java:147-150` | MANQUE (`MANQUANT.md` §4) |
| 5 | `INVENTORY_FULL → IDLE` | `mod.rs:321-330` | `AbstractEntityAIBasic.java:226` (20) + `:1213-1222` (état) | **CORRIGE** (était 5) |
| 6 | `GATHERING_REQUIRED_MATERIALS → IDLE` | `mod.rs:331-340` | `AbstractEntityAIBasic.java:242` (20) | **CORRIGE** (était 5) |
| 7 | voyage / `isInNether` → `NETHER_AWAY` | `nether.rs:262-268` | `:186-189` | OK |
| 8 | la moitié crafting rendue telle quelle | `nether.rs:272-276` | `:201-206` | OK |
| 9 | nourriture → `GATHERING_REQUIRED_MATERIALS` | `nether.rs:282-284` | `:212-216`, `:936-950` | OK |
| 10 | entrées de recette absentes → `IDLE` + 60 | `nether.rs:287-292` | `:219-236` | OK |
| 11 | pas de portail → `IDLE` + 120 | `nether.rs:295-299` | `:238-244` | OK |
| 12 | cinq outils → `STUCK` + 60 + `IDLE` | `nether.rs:302-306` | `:248-258` | OK |
| 13 | pas de recette → `IDLE` ou `NETHER_CLOSEPORTAL` | `nether.rs:309-327` | `:260-279` | OK |
| 14 | voyage non prêt → `IDLE` + 120 | `nether.rs:330-335` | `:282-287` | OK |
| 15 | pas à la hutte → reste | `nether.rs:338-340`, `mod.rs:581-588` | `:288-291` → `EntityNavigationUtils.java:20`, `:115-124` | OK (4 inclusif, §3.2) |
| 16 | sac plein → `INVENTORY_FULL` | `nether.rs:343-345` | `:292-295` | OK |
| 17 | `checkForItems` : trois sorties | `nether.rs:348-359` | `:297-309` | OK |
| 18 | `leaveForNether` : quatre sorties | `nether.rs:362-406` | `:317-370` | OK |
| 19 | `stayInNether` : file `crafted` puis `processed` | `nether.rs:411-486` | `:380-595` | OK |
| 20 | bloc miné : butin par item | `nether.rs:439-464` | `:520-543` | **CORRIGE** |
| 21 | pile vide sautée | `nether.rs:435-437` | `:513` | **CORRIGE** |
| 22 | `setDelay` par pile, pas après la boucle | `nether.rs:469-471` | `:561` | OK |
| 23 | mort → deux files vidées, `IDLE` | `nether.rs:424-430` | `:479-490` | OK |
| 24 | `xpOnDrop` : six minerais, six bornes | `nether.rs:596-638` | `:599-626` | OK |
| 25 | `returnFromNether` | `nether.rs:488-512` | `:631-652` | OK |
| 26 | `openPortal` | `nether.rs:514-535` | `:657-685` | OK |
| 27 | `closePortal` | `nether.rs:537-555` | `:690-713` | OK |
| 28 | `canBeInterrupted` = `!isInvisible()` | `nether.rs:570-572` | `:164-167` | OK |
| 29 | dégâts : entrée, attaque, soin, coût de saturation | `nether.rs:640-685` | `:406-432`, `:460-465`, `:955-980` | OK |
| 30 | cinq paliers d'armure, quatre pièces chacun | `nether.rs:157-190` | `:110-114`, `GuardGearBuilder.java:38-41` | OK |
| 31 | `vault_travel_ticks` = 400 × items | `nether.rs:688-690` | `:176` | OK |
| 32 | `MAX_PER_PERIOD` 1, `isReadyForTrip` | `nether.rs:99-103`, `:242-244` | `BuildingNetherWorker.java:61`, `:215-228`, `:257-260` | OK |
| 33 | `FOOD_STOCK` 16, saturations 6/10/60 | `nether.rs:89-118` | `:938`, `CitizenConstants.java:43`, `:48`, `:53`, `ICitizenData.java:30` | OK |
| 34 | `TICK_DELAY` 40, `SECONDARY_DAMAGE_REDUCTION` 0,005 | `nether.rs:57`, `:61` | `:71`, `:76` | OK |

### 1.2 Apiculteur — `beekeeper.rs`, `mod.rs`

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 35 | cinq cibles, taux 20/1/1/1/20 | `beekeeper.rs:534-592` | `EntityAIWorkBeekeeper.java:110-114` | OK |
| 36 | `IDLE → START_WORKING` à 1 | `mod.rs:302-319`, `:200` | `:109` | OK |
| 37 | `startWorkingAtOwnBuilding` + `setDelay(2)` | `beekeeper.rs:363-371` | `:185-193` | OK |
| 38 | `prepareForHerding` : cisailles puis bouteilles | `beekeeper.rs:380-392` | `:161-178` | OK |
| 39 | `decideWhatToDo` : quatre barreaux dans l'ordre | `beekeeper.rs:394-443` | `:200-259` | OK |
| 40 | `decide_delay` = `40 + (99 / skill - 1)` | `beekeeper.rs:206-215` | `:202` | OK |
| 41 | `hasMaxAnimals` : `(abeilles + ruches) >= niveau × 3` | `beekeeper.rs:220-222` | `:130-137` | OK |
| 42 | `getHiveToHarvest` : niveau 5, invalides signalées | `beekeeper.rs:229-247` | `:314-333` | OK |
| 43 | `breeding_pair` : `!isBaby()` puis `age == 0`, `<= 10` | `beekeeper.rs:250-259` | `:272-289`, `:79` | OK |
| 44 | `isReadyForBreeding` : cinq sorties, ordre de Java | `beekeeper.rs:271-297` | `:441-475` | OK |
| 45 | `breedAnimals` : 40, pas de paire → `DECIDE`, pas de fleur → `START_WORKING` | `beekeeper.rs:445-470` | `:266-305` | OK |
| 46 | la fleur d'élevage est **une pile de deux** | `facts.rs:519-528` | `AbstractEntityAIBasic.java:1764-1772` | **CORRIGE** (doc) |
| 47 | `harvestHoney` : outil, ruche, marche, produit, action | `beekeeper.rs:472-512` | `:341-416` | OK |
| 48 | cisailles : 3 cires ; bouteille : 1 miel | `beekeeper.rs:299-313` | `:371-397`, `:603-611` | OK |
| 49 | `BOTH` alterne par `lastHarvestedBottle` | `beekeeper.rs:319-324` | `:343`, `:382`, `:396` | OK |
| 50 | abeilles en colère : `(50 - dex/99*50)/100 > draw`, 400..799 | `beekeeper.rs:330-340` | `:399-412` | OK |
| 51 | compteur sans abeille : plafond 100, seuil `> 4` | `beekeeper.rs:342-357` | `JobBeekeeper.java:16`, `:50-56`, `:71-74` | OK |
| 52 | `ACTIONS_UNTIL_DUMPING` 5 | `beekeeper.rs:94`, `mod.rs:250-251` | `:118-122` | OK |
| 53 | mode par défaut = honeycomb | `facts.rs:238-249` | `BuildingModules.java:162`, `StringSetting.java:56` | OK |
| 54 | l'élevage est **actif** par défaut dans Java | `facts.rs:491` (`Default` = faux) | `BuildingModules.java:160` (`new BoolSetting(true)`) | MANQUE (déclaré §3.3) |

### 1.3 Composteur, états, faits

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 55 | couture `ai()` vers `crate::ai::composter`, pas de seconde table | `composter.rs:135-141` | `EntityAIWorkComposter.java:95-102` | OK |
| 56 | produit du baril : compost / terre / podzol (`<=` 5 %) | `composter.rs:107-133` | `:316-344`, `TileEntityBarrel.java:322` | OK |
| 57 | profil composteur : vidage après 1 action | `composter.rs:143-145` | `:380-384` | OK |
| 58 | 13 états, `Base(...)` pour les six de `crate::ai` | `state.rs:44-100` | `AIWorkerState.java:357`, `:555-575`, `:638` | OK |
| 59 | `HERDER_BREED(false)`, tout le reste du lot `true` | `state.rs:113-124` | `:357`, `:555-575`, `:638` | OK |
| 60 | `belongs_to` : 5 au mineur, 4 à l'apiculteur | `state.rs:148-176` | `:102-106` vs `:109-114` | OK |
| 61 | 22 refus nommés, chacun avec sa ligne | `state.rs:187-246` | aucun type Java (invention déclarée) | OK |
| 62 | emplacement non rapporté = air ; « non chargé ≠ air » | `facts.rs:70-84`, `:103-110` | `Level.getBlockState` → `VOID_AIR` | **CORRIGE** (doc + test) |
| 63 | `TICKS_SECOND` 20, `STANDARD_DELAY` 5, `BUILDING_REACH_DIST` 4 | `mod.rs:86-102` | `Constants.java:21`, `AbstractEntityAIBasic.java:100`, `EntityNavigationUtils.java:20` | OK |

---

## 2. Les cinq corrigés

### 2.1 `register_handover` : deux taux de cible à 5 au lieu de 20

**Symptôme.** Le module enregistre les deux retours de la table de base — le vidage de
sac et la récolte d'articles — à `STANDARD_DELAY` (5 ticks). Un citoyen qui vide son sac
ou qui va chercher son article recommence donc **quatre fois plus vite** que dans le jeu.

**Java.**
`core/entity/ai/workers/AbstractEntityAIBasic.java:226`

```java
new AITarget(INVENTORY_FULL, this::dumpInventory, 20),
```

et `:242`

```java
new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND),
```

soit 20 et 20 (`Constants.java:21`). Les lignes `:1213-1222` que le port citait sont
`afterDump()`, c'est-à-dire **l'état de retour** (`IDLE`/`PAUSED`) ; elles restent citées
pour la destination, et le taux cite maintenant la ligne de la cible.

**Ce qui change.** `src/ai_work_07/mod.rs` — les deux `Transition::goto` passent
`TICKS_SECOND`, les commentaires portent la ligne du taux.

**Test ajouté.** `the_hand_over_seam_ticks_at_the_base_targets_rate` (`tests.rs:223`) :
lit `machine().transitions()`, vérifie 20 sur les deux transitions, la ligne citée, et que
ce n'est pas `STANDARD_DELAY`.

### 2.2 Le butin d'un bloc miné est versé une fois par item

**Symptôme.** Pour `CraftedResult::Block { count: 3, has_tool: true, loot: [...] }`, le port
versait `loot` **une** fois dans `processed`. Java le verse trois fois.

**Java.** `EntityAIWorkNether.java:525-531`

```java
for (int i = 0; i < currStack.getCount() && !tool.isEmpty(); i++)
{
    ...
    List<ItemStack> mobLoot = loot.getRandomItems(context);
    job.addProcessedResultsList(mobLoot);
```

La table de butin est roulée **dans** la boucle, une fois par item miné.

**Ce qui change.** `nether.rs::stay_in_nether` (ligne 439) : `for _ in 0..count { processed.extend(loot.iter().copied()) }`.
Le délai reste `TICK_DELAY × count` : Java l'incrémente de 40 par itération (`:543`) et la
boucle s'arrête si l'outil casse sans remplaçant (`:525`, `:535-539`) — l'usure de l'outil
est une donnée que le module n'a pas, et c'est écrit dans le commentaire plutôt que
supposé. `facts.rs` dit maintenant que `loot` est **un** tirage, pas le total.

**Test réécrit.** `one_block_item_costs_ticks_and_one_without_a_tool_costs_one`
(`nether.rs:1029`) attendait **1** pile pour `count: 3` : l'attente décrivait le port, pas
le Java. Elle attend **3** piles, avec le commentaire qui cite la boucle. C'est le seul
test dont l'attente a changé, et c'est le Java qui a tranché.

### 2.3 Une pile vide ne pose pas de délai

**Symptôme.** `CraftedResult::Plain { count: 0 }` (ou `Block { count: 0, .. }`) posait
`setDelay(0)` et versait une pile vide dans `processed`.

**Java.** `:513` `else if (!currStack.isEmpty())` : une pile vide ne prend ni la branche
bloc, ni la branche « autre objet », donc **aucun** `setDelay` — la valeur précédente reste,
comme pour un jeton d'aventure — et rien dans la file.

**Ce qui change.** `nether.rs:435-437` : un bras de `match` pour les deux variantes à
`count == 0`, qui ne fait rien.

**Test ajouté.** `an_empty_crafted_stack_sets_no_delay_and_drops_nothing`
(`nether.rs:1079`).

### 2.4 `has_flower` : une pile de deux fleurs, pas une fleur

**Symptôme.** `BeekeeperFacts::has_flower` était documenté comme «
`findFirstSlotInItemHandlerWith(inventory, flowersModule::isItemInList)` a rendu un slot ».
Ce `findFirstSlotInItemHandlerWith` (`:565`) ne s'exécute **que si** la garde de la même
méthode est passée, et cette garde demande **deux** fleurs.

**Java.** `EntityAIWorkBeekeeper.java:296` appelle `equipBreedItem`, qui commence par
`checkIfRequestForTagExistOrCreateAsync(ItemTags.FLOWERS, NUM_OF_FLOWERS_TO_BREED)`
(`:561`), dont la règle est `AbstractEntityAIBasic.java:1764-1772` :

```java
if (InventoryUtils.hasItemInItemHandler(worker.getInventoryCitizen(), stack -> stack.is(tag) && stack.getCount() >= count))
```

Un appelant qui posait `has_flower = true` pour une fleur unique faisait donc élever le
citoyen là où Java répond `START_WORKING` et redemande des fleurs.

**Ce qui change.** `facts.rs:519-528` : la doc dit la règle exacte (une **seule pile** d'au
moins `NUM_OF_FLOWERS_TO_BREED` fleurs, ou le transfert de deux fleurs depuis la hutte).

**Test ajouté.** `the_flower_held_for_breeding_is_a_stack_of_two_not_one`
(`beekeeper.rs:880`) : même scène, deux abeilles, une fleur → `START_WORKING` +
`NoBreedItem` ; une pile de deux → `DECIDE`.

### 2.5 Un emplacement non chargé est de l'air, comme dans Java

**Symptôme.** La doc de `WorkBlocks` disait « une position que l'appelant marque non
chargée **n'est pas** de l'air », alors que `WorkBlocks::at` (`facts.rs:103-110`) ne
consulte jamais la liste des non chargés : elle rend `Air`. Le nom du test disait la même
chose que la doc (`an_unrecorded_position_is_air_and_an_unloaded_one_is_not`). La phrase et
le code se contredisaient : c'est vérifiable dans l'arbre, sans Java.

**Pourquoi c'est le code qui a raison.** Java lit `Level.getBlockState(pos)`, qui rend
`Blocks.VOID_AIR.defaultBlockState()` quand le chunk n'est pas chargé — ni portail, ni
solide, donc `WorkBlock::Air` pour les trois questions du module. (**Cette dernière phrase
vient de la sémantique vanilla de `Level.getBlockState`, pas d'une ligne du dépôt Java de
MineColonies** : voir §3.9.)

**Ce qui change.** `facts.rs:70-84` : la phrase est retournée (non chargé = air, comme non
rapporté ; `is_loaded` reste pour la règle de type bloc entité, que seul le composteur pose
et qu'aucune règle du Nether ne lit) et le test s'appelle
`an_unrecorded_position_and_an_unloaded_one_both_read_as_air` en vérifiant que `at()` rend
bien `Air` sur un emplacement marqué non chargé.

---

## 3. Ce que je n'ai pas établi

1. **Rien n'a été compilé ni exécuté** (consigne : pas de `cargo`). Le module passe de 72 à
   **75 tests** (3 ajoutés, 2 réécrits) ; je n'affirme pas qu'ils sont verts.
2. **L'arrivée à 4 (hutte) et 7 (poste de travail) est la branche principale, pas la
   seule.** `walkCloseToXNearY` (`EntityNavigationUtils.java:57-90`) compare
   `<= distToDesired` seulement si le chemin en cours est celui de la destination
   (`isOnRightTask`) ; sinon il compare à `REACHED_DIST` = **1,5** (`:22`, `:78`). Le port
   garde 4 et 7 inclusifs et ne modélise pas l'état de navigation : l'écart existe au tout
   premier tick d'un trajet et n'est pas mesurable sans le chemin.
3. **L'élevage par défaut.** `BeekeeperFacts::default()` laisse `breeding_enabled = false`
   (c'est le `derive(Default)`), alors qu'une hutte neuve a l'élevage **actif**
   (`BuildingModules.java:160`, `new BoolSetting(true)`). Changer le défaut ferait bouger
   des tests que je ne peux pas exécuter : je le signale au lieu de le changer.
4. **L'usure de l'outil d'un bloc miné** (`:535-539`) : Java peut s'arrêter avant `count`
   itérations si l'outil casse et qu'aucun remplaçant n'est trouvé. Le port mine `count`
   fois et pose `40 × count` ; le fait `has_tool` ne porte pas la durabilité. Déclaré dans
   le commentaire de `stay_in_nether`.
5. **La boucle de combat** (`:409-474`) reste à l'appelant (deux `nextBoolean()` par round,
   une `LootTable`, un `LivingEntity`) : je n'ai vérifié que les quatre nombres qu'on lui
   fournit, pas le rendu de la boucle.
6. **L'XP d'un item miné ou d'un jeton** (`:541`, `:509`) est une écriture de l'appelant
   (`CitizenItemUtils.applyMending`) : `xp_on_drop` donne la valeur, pas l'effet.
7. **`incoming_damage` clampe la compétence à 0** (`nether.rs:654`). Java ne clampe pas :
   une compétence négative **augmenterait** les dégâts. Inatteignable
   (`CitizenSkillHandler.java:40-47` remplit tout à 1), laissé tel quel et signalé.
8. **`crate::ai::composter`** (hors frontière) : son `walkToWorkPos` en `< 7` strict et son
   `at_hut` en 7 restent divergents — c'est déjà listé au §7 de `RAPPORT_RELECTURE.md`, je
   ne le re-corrige pas ici.
9. **Le `VOID_AIR` de `Level.getBlockState`** (§2.5) vient de la sémantique vanilla de
   Minecraft, pas d'une ligne du dépôt `minecolonies-src` : je n'ai pas trouvé
   d'implémentation de `Level` dans cet arbre. Ce qui **est** établi ici, c'est que la doc
   de `WorkBlocks` contredisait son propre `at()`, et que le Java du module appelait
   `world.getBlockState(pos)` sans jamais tester la validité du chunk — donc rien dans le
   Java ne demande la distinction que la doc promettait.

---

## 4. Fichiers touchés

- `src/ai_work_07/mod.rs` — deux taux de cible + leurs citations
- `src/ai_work_07/nether.rs` — butin par item, pile vide sautée, doc, 2 tests
- `src/ai_work_07/facts.rs` — `loot` d'un bloc, pile vide, `has_flower`, `WorkBlocks`, 1 test
- `src/ai_work_07/beekeeper.rs` — 1 test (la fleur d'élevage vaut deux)
- `src/ai_work_07/tests.rs` — 1 test (les deux taux de la couture)
- `src/ai_work_07/RAPPORT_AUDIT.md` — ce fichier

Non touchés : `state.rs`, `composter.rs`, `RAPPORT.md`, `RAPPORT_RELECTURE.md`,
`MANQUANT.md`, et tout ce qui est hors du dossier.
