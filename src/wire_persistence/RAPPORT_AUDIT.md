# Audit de fidélité — `src/wire_persistence` contre le Java de MineColonies

Audit fait le 18/11/2026. Sources Java ouvertes une par une sous
`/home/zaccou/opencode-server/workspace/minecolonies-src/src/main/java/com/minecolonies/`.

## 0. Ce que j'ai trouvé en arrivant, et une prémisse fausse de la consigne

La consigne demande de lire d'abord `RAPPORT.md` puis `RAPPORT_AUDIT.md` dans le module. **Aucun des deux
n'existait** : le dossier ne contenait que `mod.rs`, `envelope.rs`, `aftermath.rs` et `MANQUANT.md`.
La liste de travail a donc été reconstruite à partir des citations Java de ces quatre fichiers — l'en-tête de
`mod.rs` et celui d'`envelope.rs` en portent à eux seuls plus de trente.

Deuxième prémisse à corriger tout de suite, et elle n'est pas dans le module : **`core/tileentity/` et
`api/tileentity/` n'existent pas**. Les fichiers sont `core/tileentities/TileEntityColonyBuilding.java` et
`api/tileentities/AbstractTileEntityColonyBuilding.java`. Le chemin `api/colony/IColonyManagerCapability.java`
donné par trois citations du module n'existe pas non plus : il est dans `core/colony/`.

## 1. Méthode

Pour chaque citation : ouvrir le fichier, compter les lignes de la méthode, comparer le contenu de la plage
citée au fait qu'elle est censée prouver. Un `wc -l` a suffi pour voir que deux plages n'existaient pas.
Rien n'a été compilé (consigne) ; la commande que j'aurais lancée est en §6.

Les citations **vérifiées exactes** et laissées telles quelles, pour que le prochain audit ne les rouvre pas :

| Citation du module | Vérification |
| --- | --- |
| `Colony.java:725-745` (`loadColony`) | 725 signature, 744 `return null`, 745 accolade ✓ |
| `Colony.java:356` / `:362` (centre = mairie) | `@param c … (location of Town Hall)`, `center = c;` ✓ |
| `Colony.java:913` (`data_version` posé) | ✓, et `grep DATA_VERSION` ne rend que cette ligne : « relu nulle part » est vrai |
| `Colony.java:917` / `:733` (dimension) | ✓ |
| `ColonyPermissionEventHandler.java:214-265`, `:236-238`, `:250`, `:254` | ✓ (annulation, `destroy()`, `deleteColonyByWorld` sous `pvp_mode`) |
| `BlockHutTownHall.java:57-127`, `:150-153`, `:219-234` | ✓ (`validTownHallBreak`, `getValidBreak`, `canPlaceAt` → `hasTownHall`) |
| `break_block.rs:1-27` | ✓ (`contract = "cancel"`, `out = "canceled"`) |
| `registry_keys.rs:3-12` (`dimension_id` caché) | ✓ (dans `#[doc(hidden)] mod __private`) |
| `host/block_entities.rs:7-11`, `:107-130`, `:111-113`, `:54-58` | ✓ |
| `horizon-core/src/nbt.rs:35` (`BTreeMap`) | ✓ |
| `harness/level.rs:156-162` (`merge_at` répond toujours `true`) | ✓ |
| « 86 blocs » dans `data/minecolonies/horizon/block/` | 86 fichiers ✓ |
| `blocks::Click::TownHall` pour `blockhuttownhall` | `src/blocks/huts.rs:314` ✓ |
| « cinq hooks, pas `break_block` » | `src/lib.rs:207-350` : 5 hooks, aucun `break_block` ✓ |

## 2. Écarts de citation (corrigés)

**Convention de numérotation** : dans cette section, les lignes de `mod.rs`, `envelope.rs` et
`aftermath.rs` sont celles **d'avant correction** (ce que le module affirmait) ; les lignes de Java et des
crates du SDK sont absolues. En §3 et §4, les lignes du module sont celles d'après correction.

Les quatre classes de défauts déjà payées sur ce port, cherchées en premier : **compteur faux** → §2.10 ;
**refus qui ne cite qu'un de ses deux sites** → §2.7, §2.2, §2.6 ; **doc qui dit l'inverse de son champ** →
§2.11 ; **argument renommé** → §2.12.

### 2.1 `core/colony/ColonyConstants.java` n'existe pas (×3)

Cité à `mod.rs:4`, `envelope.rs:4` et `envelope.rs:26`. Le fichier est
`api/util/constant/ColonyConstants.java` : `DATA_VERSION = 1` en **19**, `DATA_VERSION_TAG = "data_version"`
en **20**. Les deux lignes sont nécessaires : le module affirmait « le tag n'y est lu nulle part » sans dire
où le tag est *écrit*. Corrigé aux trois endroits, avec les deux numéros de ligne.

### 2.2 `ColonyManagerConstants.java:25-37` : deux faits, aucun des deux sites cités

Cité à `mod.rs:8`, `envelope.rs:12`, `MANQUANT.md` §3 pour « `colonies.dat` **et** un `colony<id>.dat` par
colonie ». Le fichier est `api/util/constant/ColonyManagerConstants.java`, et la plage 25-37 contient le
**nom du zip de secours** (26) et une constante de recettes (36) — ni l'un ni l'autre des deux faits :

- `colonies.dat` : `:21` (`FILENAME_MINECOLONIES`), utilisé à `BackUpHelper.java:284` ;
- `colony%s.dat` : `:41` (`FILENAME_COLONY`), écrit à `BackUpHelper.java:347`.

Corrigé avec les deux sites. C'est le défaut « un refus qui ne cite qu'un de ses deux sites », appliqué ici à
une constante et non à un refus.

### 2.3 `api/colony/IColonyManagerCapability.java:177-260` et `:279-284` n'existent pas (×5)

Cité à `mod.rs:7`, `mod.rs:127` (avant correction), `envelope.rs:76`, `aftermath.rs:23`, `MANQUANT.md` §3.
Le fichier est `core/colony/IColonyManagerCapability.java` et fait **220 lignes** : la plage 279-284 n'existe
pas, et 177-260 dépasse la fin du fichier. Les vrais sites :

- `:128-155` `writeNBT` (les colonies sous `colonies`, le manager du monde sous `colonyManager`) ;
- `:157-218` `readNBT`, et la reprise sur copie : `:166-175` (manager) et `:216` (n'importe quoi d'autre) ;
- `core/util/BackUpHelper.java:175-192` (`loadManagerBackup`), `:413-461` (`loadColonyBackup`).

Le fait énoncé (« Java retombe sur une copie, le SDK n'a pas ça ») est vrai ; seule la preuve manquait.
Corrigé aux cinq endroits.

### 2.4 Plages de `Colony.java` tronquées : `write` s'arrête à 1013, `read` à 894

`mod.rs:3-4` et `envelope.rs:3` annonçaient `:911-1005` (`write`) et `:760-795` (`read`).
Mesure : `write` = **911-1013**, `read` = **760-894**.

Ce n'est pas cosmétique : `read` cité jusqu'à 795 s'arrête **avant** les lectures avec défaut, et c'est
exactement le sujet de cet audit — `TAG_STYLE` avec repli sur `TAG_PACK` (830-837), `TAG_AUTO_DELETE` à
défaut `true` (841-848), `TAG_REQUESTMANAGER` sous `contains` (863-866). Corrigé.

### 2.5 `src/lib.rs` : trois plages périmées

Le module (écrit quand `lib.rs` avait ~160 lignes) cite `src/lib.rs:156-159` (`mod.rs:77`, `MANQUANT.md` §1),
`src/lib.rs:155-165` (`mod.rs:33`) et `src/lib.rs:144-205` (`MANQUANT.md` §2). Le fichier fait **385 lignes**
et la déclaration du block entity est à **292-295** ; `impl Hooks` est à **207-350**, avec `register` 229,
`right_click_block` 305, `register_commands` 313, `run_mod_command` 319, `entity_join_level` 335.

La prémisse que ces citations portent est **vraie** et re-vérifiée : un seul `block_entity_type` dans tout
`src/` (`lib.rs:293`), `.blocks(&[hut::BLOCK_ID])` — donc `blockhuttownhall` n'a pas de block entity, et
`save` répond bien `NothingThere` à une mairie. Corrigé, la conclusion tient.

### 2.6 `src/hut.rs:46-55` pour un lien de **deux** clés

`mod.rs:36` et `aftermath.rs:25` citent cette plage pour `{colony: id, main: {x,y,z}}`. Mesure :
`KEY_COLONY = "colony"` est en **51**, `KEY_MAIN = "main"` en **56** — la plage citée s'arrête une ligne
avant la seconde clé. Corrigé en `51-56`.

### 2.7 `Refusal::Unreadable` : deux causes, deux sites, une seule citation

`mod.rs:234-235` (avant correction) : « une poignée périmée ou un tick en cours (`host/block_entities.rs:10-18`) ».
Les deux causes sont documentées à **deux endroits différents** :

- poignée périmée : « Stale handles read as `None` » — `crates/horizon-mod-vocab/src/block/types.rs:267-270` ;
- tick en cours : « Its data reads still find nothing during that tick » —
  `crates/horizon-mod-vocab/src/host/block_entities.rs:12-16` (§12-16, pas 10-18).

Ajouté aussi ce que la lecture demande vraiment : `block_entity_data`, `:54-58`. Corrigé.

### 2.8 `WriteRefusal::Stale` ne citait aucun site

`mod.rs:213-215` nommait `BlockEntityError::Stale` sans fichier ni ligne. Le site est
`crates/horizon-mod-vocab/src/block/types.rs:281-288` (« removed, replaced, unloaded or belongs to another
level epoch »), et la fusion ne rend que cette variante (`host/block_entities.rs:111-113`). Corrigé.

### 2.9 Le diagramme de l'en-tête annonçait des clés que la mairie ne porte pas

`mod.rs:47` (avant correction) terminait le tableau du compound de la mairie par
`style, mirror, blueprint, level, hired ← src/hut.rs`. C'est faux deux fois : ces cinq clés viennent de
`hut::initial_data()`, **indexé sur le bloc** (`src/hut.rs:110-118`), et la mairie n'a pas de block entity —
la prémisse que le même en-tête énonce quinze lignes plus bas. Remplacé par ce que la mairie porte vraiment,
et par la liste des cinq noms que Java y écrit (voir §3).

### 2.10 Compteur faux : les copies de la lecture d'un entier NBT

`envelope.rs:208` se disait « **quatrième** copie » en listant quatre fichiers (donc la cinquième), et
`mod.rs:405` se disait « **cinquième** » en listant cinq fichiers **dont `envelope.rs`** (donc la sixième).
`MANQUANT.md` §5 disait « en ajoute une cinquième » en nommant **deux** fonctions.

Mesure, fonction par fonction :

```
src/colony/nbt.rs:52        int
src/building/nbt.rs:45      int
src/research/nbt.rs:25      int
src/persistence/mod.rs:556  int          ← la quatrième de src/persistence/MANQUANT.md §9
src/wire_persistence/envelope.rs:212     whole   ← cinquième
src/wire_persistence/mod.rs:479          whole   ← sixième
```

(numéros **d'après** correction — les lignes d'avant étaient `envelope.rs:208` et `mod.rs:405`.)

Six, pas cinq. Corrigé dans les trois fichiers, avec les numéros de ligne de chaque fonction.

### 2.11 Un test nommait Java là où le refus est celui du port

`a_colony_that_does_not_read_is_refused_with_javas_reason` (`mod.rs:816` avant correction). Java **ne refuse
pas** une colonie sans id : `loadColony` lit `compound.getInt(TAG_ID)` (`Colony.java:729`), ce qui vaut `0`
quand le tag manque, et seule une exception fait abandonner la colonie (`:740-744`). C'est
`crate::persistence` qui choisit de refuser (`src/persistence/mod.rs:81`, et son propre commentaire dit
« A rule of this port's own »).

**L'attente du test n'a pas été touchée** (elle est juste : `Refusal::Colony(MissingId)`), seul le nom et le
commentaire ont été corrigés — c'est la ligne Java qui tranche, et elle dit l'inverse de ce que le nom
affirmait. Renommé `a_colony_without_an_id_is_refused_by_this_port_and_not_by_java`.

### 2.12 Argument renommé : `record` pour deux choses

Dans `restore`, le compound intérieur s'appelait `record` — le nom que `src/wiring` réserve à
`colonyRecord` (`record_in`, `KEY_RECORD`) et que le reste du module emploie dans ce sens
(`standing_at` → « c'est le `record` que `aftermath::survey` attend »). Deux objets différents sous un mot,
dans la fonction qui les compare : c'est le défaut « argument renommé » de la liste.

Renommé `saved` (et `written` dans `save`), ce qui est déjà le nom du champ dans
`Refusal::AnchorHoldsAnotherColony { live, saved }` et dans `WriteRefusal::LiveRecordDiffers { live, saved }`.
Aucun changement de comportement.

## 3. Le cœur de l'audit : ce que `TileEntityColonyBuilding` écrit, et ce que le port lit

Référence demandée : `core/tileentities/TileEntityColonyBuilding.java`, `api/tileentities/`.

**Ce que Java écrit** (`saveAdditional`, `:438-450`), sur le block entity de **chaque** bâtiment d'une
colonie :

| Clé Java | Type | Ligne | Relecture, et son défaut |
| --- | --- | --- | --- |
| `colony` | `int` | `:442` | `:365-368`, sous `contains` — absent ⇒ `0`, et `0` relance la recherche par position (`:177-180`) |
| `mirror` | **`boolean`** | `:443` | `:369`, `getBoolean` — absent ⇒ `false` |
| `pack` | `String` | `:444` | `:390`, `getString` — absent ⇒ `""` |
| `path` | `String` | `:445` | `:391`, `getString` — absent ⇒ `""` |
| `type` | `String` | `:446-449` | `:431-434`, sous `contains` — absent ⇒ `registryName` reste nul |
| `version` | `int` | `api/tileentities/AbstractTileEntityColonyBuilding.java:299` | `:272`, `getInt` — absent ⇒ `0` |

Plus, du parent `AbstractTileEntityColonyBuilding` : le compound de schéma (`writeSchematicDataToNBT`, `:298`).

**Ce que le port écrit** : une seule clé, `colonySave` (l'enveloppe), et rien d'autre. **Ce qu'il lisait**
avant cet audit : `colonyRecord.id` seulement.

**L'écart qui comptait, et il est corrigé.** `colony` est **la même clé et le même type** que
`hut::KEY_COLONY` (`src/hut.rs:51`), et `wire_founding` l'écrit déjà sur la mairie
(`src/wire_founding/hook.rs:260`, `hut::with_colony`). Le module, lui, ne lisait que `colonyRecord.id` : un
block entity écrit par Java — donc sans `colonyRecord` — répondait `AnchorHasNoLiveRecord` à `restore` et
`LiveRecordMissing` à `save`, alors que son id était là, écrit par la même règle.

Correction : `anchor_id_in` (`mod.rs:457-462`) lit `colonyRecord.id`, et **seulement si la clé `colonyRecord`
est totalement absente** se rabat sur `colony`. Cet étroitesse n'est pas un détail :

- `colonyRecord` **présent et vide** est ce que laisse `/colony delete` (`src/wiring.rs:415-427`) ; reprendre
  `colony` à ce moment-là ferait revivre une colonie supprimée, c'est-à-dire exactement le refus que ce module
  existe pour opposer. La présence de la clé est la seule chose qui distingue « écrite par Java » de
  « supprimée par ce port » ;
- `standing_at` reste **strict** (`live_id_in`) : une hutte porte elle aussi `colony` (son lien), donc un
  repli ici ferait répondre à une hutte l'id qu'elle *réclame* au lieu de celui qui *se tient* à sa position.

**Ce qui reste et n'est pas corrigé ici** : `mirror` / `pack` / `path` / `type`. Le port écrit `mirror` en
**`String`** (`"NONE"`, `src/hut.rs:43`, relu par `text`, `:274-279`) là où Java pose un **booléen** ;
`blueprint` là où Java lit `path` ; et `style`, qui chez Java est une clé de *lecture* legacy passant par
`BlueprintMapping.getStyleMapping` (`:373-375`) avant de retomber sur `pack` (`:390`) — deux sémantiques sous
un nom. C'est un travail de `src/hut.rs`, hors de mon dossier : écrit dans `MANQUANT.md` §7, avec les lignes
des deux règles.

## 4. Tests ajoutés

Aucun test existant n'a été supprimé ni désactivé. **Neuf tests ajoutés** (une ligne du tableau en porte
deux) et **un renommé** ; chacun avec ses lignes Java en commentaire quand la règle vient de Java :

| Test | Fichier | Règle prouvée | Source |
| --- | --- | --- | --- |
| `a_town_hall_written_by_java_is_the_same_colony_through_its_own_key` | `mod.rs` | une mairie sans `colonyRecord` s'écrit et se relit par son `colony` | `TileEntityColonyBuilding.java:442`, `:365-368` |
| `a_java_town_hall_that_names_another_colony_is_refused_by_name` | `mod.rs` | le repli ne croit pas n'importe quel entier : 8 contre 7 = `LiveRecordDiffers` | idem |
| `a_deleted_record_is_not_rescued_by_javas_key` | `mod.rs` | un `colonyRecord` présent et vide **plus** un `colony` valide restent « aucune colonie » | `src/wiring.rs:415-427` |
| `standing_at_reads_a_record_and_never_a_hut_link` | `mod.rs` | une hutte ne « tient » pas une colonie : `standing_at` reste strict | `src/hut.rs:51` |
| `an_id_stored_as_a_byte_or_a_short_is_the_same_id_on_both_sides` | `mod.rs` | `whole` lit les trois largeurs **aux deux** endroits qui s'en servent | `/data merge block` (largeur au choix) |
| `an_id_of_another_kind_is_left_to_the_colony_read` | `mod.rs` | un id qui n'est pas un entier n'est pas un refus d'ancre : c'est `persistence` qui tranche | `src/persistence/mod.rs:81` |
| `a_version_written_as_a_byte_or_a_short_is_read_as_one` + `a_version_of_another_kind_is_missing_not_a_version` | `envelope.rs` | `portVersion` en `Byte`/`Short` vaut la version ; en `String`, c'est `VersionMissing` | règle du fichier (`whole`) |
| `a_half_written_link_counts_as_an_orphan_beside_a_dangling_one` | `aftermath.rs` | `fate` additionne **les deux** listes (`dangling + half_written`) | règle du fichier (`fate`) |

Le dernier ferme une règle de comptage qui n'était prouvée qu'avec `dangling` seul : `Fate::Orphaned` était
testé à « 2 huttes orphelines » alors que le calcul est `dangling.len() + half_written.len()`, et aucun test
n'atteignait la seconde moitié de la somme.

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé ni testé** : consigne explicite, et deux compilations simultanées ont déjà gelé
   l'hôte. Les neuf tests ajoutés n'ont donc jamais tourné. Les trois risques que j'ai relus à la main :
   `hut::State` n'est pas `Copy` (d'où le `half.clone()` dans le test d'`aftermath`), `contains_key(&…into())`
   sur `Compound` (même forme que le `get` déjà présent), et `for written in [Tag::Byte(…), Tag::Short(…)]`
   (édition 2024 du crate, `IntoIterator` sur les tableaux).
2. **`Refusal::Unreadable` et `WriteRefusal::Stale` restent sans test.** Ce n'est pas un oubli :
   `FakeHost::block_entity` ne rend une poignée que là où `has_data` est vrai (`src/harness/host.rs:133-136`)
   et rend alors toujours le compound (`:191-197`) ; aucune fixture ne peut donc produire « un block entity
   sans compound lisible » ni une poignée périmée. Écrit dans `MANQUANT.md` §8, avec la sortie
   (`FakeLevel::drop_data`, `FakeHost::stale`) — dans un dossier qui n'est pas le mien.
3. **Le désaccord `colonyRecord.id` ≠ `colony` sur une mairie réelle.** Les deux sont écrits par deux
   modules (`src/wiring.rs:143-157` et `src/wire_founding/hook.rs:260`) à deux moments ; je n'ai pas pu
   exécuter la pose d'une mairie ni la fondation (pas de compilation, et `lib.rs` n'a pas de block entity pour
   la mairie de toute façon — `src/lib.rs:292-295`). Le module ne refuse pas ce cas : `colonyRecord.id`
   gagne et un `colony` qui le contredit n'est pas lu — choix documenté dans `anchor_id_in`, mais **non
   mesuré en jeu**.
4. **La sémantique de `style`.** Je dis dans `MANQUANT.md` §7 que Java lit `style` puis retombe sur `pack` ;
   c'est ce que font `:373-375` et `:390-391`. Ce que `BlueprintMapping.getStyleMapping` fait d'un
   `"minecolonies:medieval_oak"` — la valeur que le port écrit — n'est pas dans ce dépôt (`BlueprintMapping`
   est dans l'API Structurize, non clonée ici) : je n'ai donc **pas** vérifié si une hutte écrite par ce port
   serait relue par Java avec le bon pack.
5. **Les cinq clés de Java contre les 86 JSON de `data/`.** Je n'ai pas ouvert les 86 JSON de blocs pour vérifier
   qu'aucun ne déclare un block entity de mairie : j'ai vérifié `blockhuttownhall.json` (cinq clés, aucune
   `block_entity`) et le fait qu'un seul `block_entity_type` existe dans `src/`.

## 6. La commande que j'aurais lancée

```sh
ssh deb '/home/zaccou/bin/port-check wire_persistence'
```

C'est le seul chemin de build supporté ici (verrou `flock` partagé ; un `cargo` direct sur l'arbre Horizon
peut geler l'hôte). En équivalent explicite, si le wrapper n'existe pas :

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 wire_persistence'
```

À lancer par l'orchestrateur : je rends ce rapport sans avoir vu la sortie du compilateur, et les trois
risques du §5.1 sont ceux qu'il faut lire en premier si c'est rouge.
