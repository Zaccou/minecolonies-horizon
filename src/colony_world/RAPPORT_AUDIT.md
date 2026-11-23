# Audit de fidélité — `src/colony_world`

Périmètre : les écritures de la colonie dans le monde (poser, casser, claim), contre
`core/colony/Colony.java` et `api/util/BlockPosUtil.java`, avec les fichiers qu'ils
appellent. Chaque écart porte `fichier.java:ligne` vérifié sur
`/home/zaccou/opencode-server/workspace/minecolonies-src/src/main/java/com/minecolonies/`
(et, pour l'ordre d'un blueprint, sur `workspace/strukturize-src`).

## 0. Point de départ

Il n'y avait **ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans le dossier : la liste de
travail est donc venue de `MANQUANT.md` et des doc-commentaires des six fichiers
(`mod.rs`, `guard.rs`, `intent.rs`, `engine.rs`, `mark.rs`, `refusal.rs`), dont chaque
affirmation porte une citation. Toutes ont été ouvertes une par une ; **une affirmation sur
deux environ ne tenait pas à la ligne citée**, ce qui fait l'essentiel de ce rapport.

Bonne nouvelle d'abord : ce qui est faux est presque toujours la **citation**, pas la règle.
Les invariants du module (aucune écriture avant un refus, un ordre canonique, une seule
implémentation du claim — celle de `manager`) sont exacts et testés.

## 1. La prémisse fausse du module (à lire en premier)

`mod.rs:3-8` (avant correction) annonçait : « `Colony.java` — les opérations qui touchent le
monde, dont cette version en a exactement une qui compte, `isCoordInColony` — et
`BlockPosUtil.java` — les primitives par lesquelles toutes passent : `setBlock`,
`getBlockState`, la boîte de chunk et la distance ».

Vérifié :

- **`Colony.java` n'écrit aucun bloc** : ni `setBlock`, ni `destroyBlock` dans le fichier
  (`grep`). Il touche le monde de trois façons, toutes en **lecture** ou en **ticket** :
  `isCoordInColony` (`:1297-1308`, lit le propriétaire du chunk),
  `updateWayPoints` (`:1231-1259`, lit deux blocs par tick), `checkChunkAndRegisterTicket`
  (`:588-599`, demande une preuve de chunk).
- **`BlockPosUtil.setBlock` (`:664-667`) n'a aucun appelant dans l'arbre** (aucun
  `import static` non plus). Ses écritures réelles passent par les gestionnaires de pose :
  `Level.setBlock` (`RackPlacementHandler.java:42`, `GravePlacementHandler.java:48`),
  `setBlockAndUpdate` (`DirectPlaceMessage.java:137`, `SurvivalHandler.java:169`,
  `AbstractBlockHut.java:236`), `destroyBlock` (`AbstractBuilding.java:847`, `:893`).
- `BlockPosUtil.getBlockState` (`:650-654`) n'est lu que par `Tree.java:147` et `:734`.
- Les deux helpers de `BlockPosUtil` réellement utilisés ailleurs sont la boîte de chunk
  (`:591-598`, `RegisteredStructureManager.java:701`) et la distance 2D (`:469-481`,
  `CreateColonyMessage.java:147`) — pas des primitives d'écriture.

Correction : `mod.rs` dit maintenant les trois voies de `Colony.java`, l'absence d'écriture
dans ce fichier, et le fait que `BlockPosUtil` est une référence de **formes**, pas la
primitive des écritures. Aucun code n'en dépendait: c'était une erreur de documentation qui
aurait envoyé le prochain lecteur chercher l'écriture au mauvais endroit.

## 2. Compteurs et citations faux

| Où (lignes **avant** correction) | Affirmé | Réel | Correction |
| --- | --- | --- | --- |
| `guard.rs:9` | claim = `Colony.java:1305-1306` | le `return` est en `:1307`, le fetch du chunk en `:1306` | `:1306-1307` |
| `guard.rs:30,41,43` | `ColonyState` = `:13-26`, `INACTIVE` « (`:13-15`) », `UNLOADED` « (`:24-25`) » | `INACTIVE` en `:13` (commentaire `:10-12`), `UNLOADED` en `:23` (`:20-22`), `:24-25` = blanc + `@Override` | `:13-23`, `:10-13`, `:20-23` |
| `refusal.rs:39,75` | idem `ColonyState` | idem | `:10-13`, `:13-23` |
| `refusal.rs:4-6` | « Java répond à une pose refusée par un message, un son et un `return` (`DirectPlaceMessage.java:117-126`) » | `:117-121` est un `return` **nu**, sans message ni son ; le seul message du fichier est pour une autre raison (`:126-130`) | message + son = `SurvivalHandler.java:107-109`, `:121-123`, `:129-131` ; `DirectPlaceMessage` = silence |
| `intent.rs:15,62`, `engine.rs` | `Break` = `setBlock(pos, air, UPDATE_FLAG)` (`PathingStuckHandler.java:506`) | `:506` est `setBlockAndUpdate(pos, air)`, et la déconstruction de la colonie est `destroyBlock(pos, false)` (`AbstractBuilding.java:893`) | deux sites nommés |
| `engine.rs:52` | « `edit_blocks` ne prend aucun drapeau (`host/world_edit.rs:19-20`) » | la déclaration est `:16-17` ; `:19-20` est la doc de `upgrade_block_entity_nbt` | `:16-17` |
| `engine.rs:13,62,87`, `mod.rs`, `refusal.rs:54` | `edit_blocks` = `:10-20` | le membre occupe `:7-17` | `:7-17` |
| `engine.rs:28,81`, `intent.rs`, `mod.rs` | `structure_template` = `:70-79` / `:74-79`, « l'ordre de pose vanilla » | blocs en `:72-90`, l'ordre en `:77-78`, les entités « left out » en `:79-80` | ligne exacte par affirmation |
| `engine.rs:25,66`, `intent.rs:19`, `refusal.rs` | `RackPlacementHandler.java:46-52` pour « écrire puis réappliquer les données » | `setBlock` en `:42`, `handleTileEntityPlacement` en `:43-46` ; `:48-52` est une autre méthode | `:42-46` |
| `mark.rs:22` | `addBuildingClaim` = `IColonyTagCapability.java:197-205` | la branche propriétaire est `:196-204` | `:196-204` |
| `mark.rs:12` | `buildingClaimInRange` = `:241-255` | la boucle est `:241-262`, le plafond `:248-255` | `:218-269`, marche `:241-262` |
| `guard.rs:96` | un waypoint « que le balayage de la colonie lit pour savoir si un chemin marche encore » | le balayage **oublie** un enregistrement dont le bloc a disparu (`:1243-1251`) ; il n'évalue aucun chemin | reformulé, source `:1243-1251` |
| `MANQUANT.md` §7 | `Action::PlaceHuts` / `Action::ModifyBlocks`, `SurvivalHandler.java:118-124` | `Action.java` n'a pas de `ModifyBlocks` ; les actions réelles sont `PLACE_HUTS` (`Action.java:12` → `AbstractBlockHut.java:328-333`), `PLACE_HUTS`/`PLACE_BLOCKS` (`ColonyPermissionEventHandler.java:104` → `Action.java:20`) et `MANAGE_HUTS` (`SurvivalHandler.java:105-109` → `Action.java:17`) ; `:118-124` est le refus « town hall trop proche » | §7 réécrit |

## 3. Un refus qui ne citait qu'un de ses deux sites

### 3.1 `Change::Break` — un seul des deux `destroyBlock` de Java

Le module ne citait que `PathingStuckHandler.java:506` (le déblocage du pathfinder). Java a
**deux** écritures de ce genre, et elles diffèrent sur les drops :

- sans drops : `AbstractBuilding.java:893` (`deconstruct`, `destroyBlock(pos, false)`),
  `:847`, et `PathingStuckHandler.java:506` (`setBlockAndUpdate(pos, air)`) ;
- **avec** drops : `AbstractBlockHut.java:235` (`destroyBlock(pos, true)` avant de poser
  l'ancre) et `SurvivalHandler.java:168`.

Le port est la branche `false`, ce qui est exact, mais la doc pouvait laisser croire que
Java ne produit jamais de drops. Corrigé dans `intent.rs` (en-tête + variante `Break`) et
`engine.rs` (`AIR`).

### 3.2 `Protection` — la règle de Java a trois branches, le port en citait une

`guard.rs:89-97` affirmait : « Pas « blocs protégés » en général — **Java n'a aucune liste
de ce genre dans cet arbre** ». C'est faux, et l'affirmation était doublement coûteuse :

- `DONT_TOUCH_PREDICATE` (`core/entity/ai/workers/AbstractEntityAIStructure.java:118-129`)
  refuse `IBuilderUndestroyable` (`:125`), `Blocks.BEDROCK` (`:126`) et la hutte du blueprint
  sur celle du monde (`:127-128`) ; `skipClearing` (`:643-647`) et `skipRemoval` (`:670-671`)
  reprennent les deux premières branches ;
- la hutte était citée par `AbstractBlockHut.java:236`, qui est la **pose** de l'ancre, pas
  la protection. Le marqueur est `AbstractColonyBlock.java:54` (`implements
  IBuilderUndestroyable`), et c'est cette ligne que `Protection::Hut::source()` rend
  désormais ;
- **la bedrock manquait** : Java refuse toute écriture dessus, le port l'aurait laissée
  passer. Ajout de `Protection::Bedrock` (source
  `AbstractEntityAIStructure.java:126`) — c'est une règle Java, pas une invention ;
- **waypoint et construction tape ne sont pas protégés par Java** : `BlockWaypoint.java:11`
  et `BlockConstructionTape.java:38` étendent le `AbstractBlockMinecolonies` ordinaire, qui
  ne porte pas `IBuilderUndestroyable`. Le port reste plus strict, c'est maintenant écrit
  dans la doc de `Protection` et chiffré en `MANQUANT.md` §9.

### 3.3 Les preuves de chunk

`engine.rs:31` disait « Java garde les chunks d'une colonie chargés (`Colony.java:543`,
`:596`) ». Vrai **sous condition** : `forceLoadColony` (`:533`) et
`buildingManager.keepChunkColonyLoaded(chunk)` (`:592`). Corrigé.

## 4. Une doc qui disait l'inverse de son champ

### 4.1 « A removal has no ceiling in Java » — faux

`mark.rs` justifiait l'absence de plafond sur `Mark::UnclaimBuilding` par une phrase sur
Java. Or le test de `maxColonySize` dans `ChunkDataHelper.buildingClaimInRange` (`:248-255`)
**ne porte aucune condition sur `add`** : Java saute un chunk trop loin aussi bien pour un
retrait que pour un claim. La phrase est remplacée par ce qui est vrai, et par la raison
assumée du choix inverse du port (un plafond que le serveur abaisse après coup doit rester
défaisable) — avec un test qui épingle le comportement et le nomme comme divergence.

### 4.2 `Change::Keep` — « whatever the cell holds » — faux

`intent.rs` promettait « No engine call, **whatever the cell holds** ». En réalité le garde
tourne avant, donc un `Keep` sur une cellule non chargée (`Refusal::Unloaded`) ou protégée
(`Refusal::Protected`) est refusé. Java, lui, **saute** la cellule
(`AbstractEntityAIStructure.java:643-647`) : c'est exactement ce qu'un `Keep` demande. La
doc dit maintenant les deux refus qui précèdent, et la divergence est en `MANQUANT.md` §9
(conséquence concrète : un collage qui veut conserver les bâtiments doit retirer ces
cellules de son lot).

### 4.3 « l'ordre que `structure_template` rapporte » — à moitié

`intent.rs` et `engine.rs` justifiaient l'ordre canonique `y, x, z` par la citation
`host/world_edit.rs:74-79`. Le SDK groupe **par nature d'abord** — blocs pleins, puis les
autres, puis ceux à block entity — et n'ordonne `y, x, z` qu'à l'intérieur de chaque groupe
(`:77-78`). Un `Change` ne porte pas de nature : le port ne reproduit donc que la **queue**
de cet ordre. Corrigé, en ajoutant que l'itération Java d'un blueprint est `y, z, x`
(Structurize, `blueprints/v1/Blueprint.java:543-547`) — un troisième ordre — et pourquoi le
port suit celui du SDK sans que cela change l'état final (une écriture est un état complet
et ne prévient aucun voisin, `host/world_edit.rs:11`).

## 5. Argument renommé / sémantique masquée

Rien de tel que le cas `leftOver` ici : les noms du module correspondent à ce qu'ils font,
et `Reach::TooFarFromCentre { distance, max }` documente bien deux distances **au carré**.
Deux imprécisions corrigées quand même :

- « l'ordinal d'un `BlockState` est celui de l'hôte » → il est **process-local** et non
  persisté (`block/block_state.rs:4`, `:18-21`). La conséquence (un test ne peut pas en
  fabriquer un) est la même, la raison était fausse.
- `Change::Break` disait « `setBlock(pos, air, UPDATE_FLAG)` » comme si c'était l'appel de
  `PathingStuckHandler.java:506` : ce n'est pas la même méthode (voir §2).

## 6. Ce qui a été corrigé dans le code (et pas seulement dans la doc)

1. `guard::Protection` : nouvelle variante `Bedrock { at }`, source
   `AbstractEntityAIStructure.java:126`, et `Hut::source()` corrigé vers
   `AbstractColonyBlock.java:54` (voir §3.2). La variante est refusée par le garde comme
   les trois autres.
2. `fakes::Cells` : champ `bedrock` et constructeur `Cells::with_bedrock`, pour que la
   bedrock soit testable ; `protection()` rend la hutte puis la bedrock, dans l'ordre des
   branches de Java (`:125-126`).
3. Rien d'autre : **aucune règle n'a été déplacée ni réécrite**. Les deux divergences
   connues (plafond sur un retrait, `Keep` sur une cellule protégée) sont gardées telles
   quelles et documentées, parce que les changer est une décision de conception, pas une
   correction d'audit : voir §7.

## 7. Tests

Aucun test existant n'a été supprimé ni désactivé. **11 tests ajoutés**, 2 attentes
corrigées.

Ajoutés :

| Fichier | Test | Ce qu'il prouve |
| --- | --- | --- |
| `guard.rs` | `an_unloaded_colony_is_active_by_javas_own_test_and_still_refused` | `getState() != INACTIVE` (`Colony.java:1905`) dit oui pour `UNLOADED`, et le garde refuse quand même : c'est `stopped()`, pas `is_active()`, qui décide |
| `guard.rs` | `bedrock_is_refused_and_says_which_position` | `AbstractEntityAIStructure.java:126`, et la cellule voisine n'est pas protégée |
| `guard.rs` | `the_loaded_check_is_asked_before_the_protection` | ordre des questions 4 puis 5 du garde (`host/levels.rs:340-346`) |
| `intent.rs` | `a_protected_cell_is_refused_before_the_operation_is_looked_at` | la 5<sup>e</sup> question passe avant la 6<sup>e</sup> : `Protected`, pas `Occupied` |
| `intent.rs` | `a_break_on_bedrock_is_refused` | idem par le chemin complet `Intent::plan` |
| `intent.rs` | `a_keep_on_a_hut_is_refused_rather_than_kept_silently` | divergence §4.2, épinglée et nommée |
| `intent.rs` | `the_canonical_order_is_by_cell_and_ignores_the_operation` | l'ordre est celui de la cellule, pas de l'opération (`host/world_edit.rs:78`) |
| `refusal.rs` | `every_refusal_has_its_own_namespaced_name` | « une situation, un nom » : aucune des onze refus ne partage son nom, tous namespacés |
| `mark.rs` | `a_building_removal_past_the_ceiling_is_still_applied` | divergence §4.1, épinglée et nommée |
| `mark.rs` | `a_ground_mark_outside_the_batch_has_no_chunks_to_show` | `ground_chunks(index)` hors lot → `None` |
| `mark.rs` | `an_empty_batch_plans_to_nothing_and_applies_nothing` | lot vide : plan vide, `apply` vide, livre intact |

Attentes corrigées (tranchées **contre** le Java, ligne à l'appui) :

- `a_hut_is_protected_and_the_refusal_carries_its_java_line` :
  `api/blocks/AbstractBlockHut.java:236` → `api/blocks/AbstractColonyBlock.java:54`, parce
  que `:236` est `world.setBlockAndUpdate(pos, anchor)` (la pose) et que la protection vient
  du marqueur `IBuilderUndestroyable`, lu en `AbstractEntityAIStructure.java:125`.
- `each_kind_of_machinery_names_its_own_java_line` : waypoint `:1243-1252` → `:1243-1251`
  (la comparaison qui oublie l'enregistrement), tape `:1246-1250` → `:1246` (seule ligne où
  `blockConstructionTape` apparaît), plus la nouvelle branche bedrock.

## 8. Commandes que j'aurais lancées

Interdiction de compiler dans cette session (deux compilations simultanées ont déjà gelé
l'hôte). Les deux commandes, dans l'ordre :

```sh
ssh deb 'cd /home/zaccou/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 colony_world'
ssh deb '/home/zaccou/bin/port-check colony_world'
```

Le `-j 2` et le verrou de `port-check` sont la consigne de `AGENTS.md` : une seule
compilation lourde à la fois.

## 9. Ce que je n'ai pas pu vérifier

1. **Que le code compile.** Aucun `cargo` dans ce conteneur, et l'interdiction de compiler
   est explicite. Les fichiers ont été relus ligne à ligne ; il reste un risque d'erreur de
   type sur les ajouts (`Cells { .. }` littéral, `assert_eq!` sur `Vec<Effect>`).
2. **Le comportement de vanilla hors de cet arbre.**
   `Level.setBlock` charge le chunk qu'il écrit (c'est pourquoi `Refusal::Unloaded` existe) :
   c'est du code Minecraft, pas de MineColonies ni de Structurize, donc non consultable ici.
   Si c'était faux, la justification de `Refusal::Unloaded` tomberait — pas la règle, qui
   reste utile pour `edit_blocks`.
3. **`Action.PLACE_HUTS` chez le joueur** : je n'ai pas vérifié que le rang par défaut la
   porte (`Permissions.java:138`, `:180` la donnent à OP et à un autre rang ; je n'ai pas
   suivi la table complète). §7 de `MANQUANT.md` ne dépend pas de ce détail : il dit qui
   demande quoi, pas qui l'obtient.
4. **Le rayon de claim d'un bâtiment** (`getClaimRadius(niveau)`) : je n'ai pas ouvert
   `AbstractBuilding.getClaimRadius`, donc `MANQUANT.md` §8 dit « `(2 * range + 1)²` chunks
   autour du bâtiment » sans chiffrer le rayon par niveau.
5. **`read_columns` et le tick serveur** (`host/world_edit.rs:63`), cité par `MANQUANT.md`
   §5 : la doc du SDK le dit, je n'ai pas de mesure.
6. **Les effets de l'ordre de pose sur un monde vivant** : mon argument « l'ordre ne change
   pas l'état final » repose sur la doc du SDK (états complets, aucun voisin prévenu,
   `host/world_edit.rs:11`), pas sur une observation en jeu. Si un appelant veut un jour des
   mises à jour de voisins, la question de l'ordre redevient ouverte — et c'est exactement
   ce que l'ordre `y, z, x` de Structurize sert à régler.

## 10. Écarts ouverts, laissés à une décision

- **Claim d'un bâtiment** : Java réclame `(2 * range + 1)²` chunks plus la boîte des coins
  (`ChunkDataHelper.java:152-162`, `:241-262`, `:279-310`) ; `manager::claim_building` en
  réclame un. C'est `manager` qui doit grandir, pas ce module (`MANQUANT.md` §8).
- **Un claim trop loin est refusé en bloc** là où Java saute le chunk et continue
  (`:250-254`) : conséquence directe de « aucune écriture avant un refus », assumée.
- **`Keep` sur une cellule protégée** : refusé au lieu d'être sauté (voir §4.2). Le corriger
  proprement demande de séparer, dans `Guard::may_write`, « la cellule est-elle à la colonie
  et chargée ? » de « puis-je y écrire ? » — un remaniement d'API, hors du mandat minimal.
- **Waypoint et tape protégés** alors que Java les laisse écraser : divergence assumée, à
  peser quand un `ai_build` planifiera un vrai plot (`MANQUANT.md` §9).
