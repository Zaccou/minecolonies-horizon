# Audit de fidélité — `src/placement/` contre le Java de MineColonies

2 912 lignes de Rust (5 fichiers + `MANQUANT.md`) relues contre
`com.minecolonies.core.placementhandlers` (20 classes + l'initialiseur, 2 handlers de `main/`)
et `com.ldtteam.structurize.placement.handlers.placement.PlacementHandlers` (22 lignes
`static`, `add`, `getHandler`).

## 0. D'où vient la liste de travail — et pourquoi ce rapport n'est pas dans `src/render/`

Deux prémisses du brief sont fausses, je les corrige ici plutôt que de les contourner.

1. **Il n'y a ni `RAPPORT.md` ni `RAPPORT_AUDIT.md` dans `src/placement/`** (ni dans
   `src/render/`, qui ne contient qu'un `MANQUANT.md`). La liste de travail vient donc de
   `src/placement/MANQUANT.md` et des doc-comments des cinq fichiers — exactement le cas
   « pas de RAPPORT » prévu par la méthode.
2. **Le brief dit « audite `src/placement/` » et « écris dans `src/render/RAPPORT_AUDIT.md` ».**
   Ces deux phrases sont incompatibles avec la règle absolue n° 1 (« tu n'écris que dans
   `src/placement` ») et avec la règle 6 de la méthode. J'ai écrit **`src/placement/RAPPORT_AUDIT.md`**,
   pour trois raisons mesurées : la règle n° 1 est la plus explicite ; `src/render/` est en
   cours d'écriture par un autre agent (`above.rs`, `blocks.rs`, `entities.rs`, `mod.rs`,
   `models.rs`, `states.rs` ont des mtimes de 15:03 à 15:09 pour une session ouverte à 15:14,
   et `git status` les liste modifiés) ; et un rapport sur le placement dans le dossier d'un
   autre module est précisément ce que ces règles interdisent.

Le compte de 2 912 lignes du brief est exact (`wc -l` sur les cinq `.rs`).

## 1. Méthode

Chaque affirmation citant un `fichier.java:ligne` a été ouverte et comparée. La liste, sans
exception, est dans `Handler::source` (41 entrées), `Refusal::*`, `Why::*`, `Admission::*`,
`Gate::*`, `Chest::*`, les en-têtes `//!` et `MANQUANT.md`. Mesure : **190** mentions
`fichier.java:NN` dans le dossier (`rg -o` sur les six fichiers) ; j'ai ouvert chaque fichier
Java cité et vérifié les deux bornes de chaque plage. Aucune compilation lancée (règle 2),
aucun test désactivé.

Les quatre classes de défauts déjà payées sur ce port ont été cherchées en premier ; j'en ai
trouvé trois sur quatre (compteur faux, refus à deux sites, doc inverse, argument renommé) —
les quatre, en fait, plus trois autres.

## 2. Les écarts

### É1 — `is_hut` : deux huttes qui n'en sont pas, deux carrières qui en sont

**Le Java.** `HutPlacementHandler.canHandle` est
`blockState.getBlock() instanceof AbstractBlockHut<?>` (`HutPlacementHandler.java:35-38`).
L'héritage va dans ce sens : `AbstractBlockHut<B> extends AbstractColonyBlock<B>`
(`api/blocks/AbstractBlockHut.java:57`).

- `core/blocks/huts/BlockPostBox.java:20` : `BlockPostBox extends AbstractColonyBlock<BlockPostBox>`
  → **pas** une hutte. `core/blocks/huts/BlockStash.java:33` : idem.
- `core/blocks/huts/SimpleQuarry.java:11` : `extends AbstractBlockHut<SimpleQuarry>` → **une**
  hutte ; `getHutName()` répond `ModBuildings.SIMPLE_QUARRY_ID`
  (`api/colony/buildings/ModBuildings.java:58` = `"simplequarry"`), et
  `AbstractColonyBlock.getRegistryName()` (`:288-291`) est
  `new ResourceLocation(MOD_ID, getHutName())` → l'id est `minecolonies:simplequarry`, **sans**
  le préfixe `blockhut`. `MediumQuarry` de même (`:11` et `:59`).

**Ce que le port faisait.** `POSTBOX | STASH => true`, puis
`other.starts_with("minecolonies:blockhut")`.

- postbox / stash : Java les envoie au handler **général** (écriture, aucune condition de
  blueprint) ; le port les envoyait à `Hut`, donc `Refusal::NoBlueprint` dès que
  `Request::placing` est `None`, et le chemin de donnée d'une hutte.
- `minecolonies:simplequarry` / `minecolonies:mediumquarry` : Java les traite comme des huttes
  (`DENY` sans blueprint, donnée de blueprint avec) ; le port les envoyait à `General` — ni
  refus, ni donnée. **C'est le cas « le Java refuse là où le port accepte », et son symétrique.**

**La citation qui portait la règle était fausse.** La doc justifiait « les deux huttes sans
préfixe (`api/blocks/ModBlocks.java:170-171`) » : ces lignes sont dans le tableau
`getHuts()` (`:120-185`), pas des déclarations, et un tableau ne dit pas l'héritage. Les
déclarations sont `:77-78` et leur type est `AbstractColonyBlock`.

**Correction** — `kind.rs` : `POSTBOX | STASH | SCARECROW | PLANTATION_FIELD => false`,
`SIMPLE_QUARRY | MEDIUM_QUARRY => true`, deux constantes ajoutées avec leurs lignes, doc
réécrite autour de l'héritage (quatre pièges, dont les deux nouveaux).
**Tests** : `a_postbox_and_a_stash_are_colony_blocks_but_not_huts`,
`a_quarry_is_a_hut_without_the_blockhut_prefix` (ce dernier asserte aussi que l'id de la
carrière ne porte pas le préfixe, pour que le test ne puisse pas passer par accident), et
`a_scarecrow_is_not_a_hut_whatever_its_id_says` corrigé (il affirmait le contraire pour
postbox/stash).

### É2 — `Gate::carried` : un champ qui répond à deux questions différentes

**Le Java a deux faits indépendants.**

- `SurvivalHandler.java:152-153` : `findFirstSlotInItemHandlerWith(...)` puis
  `if (slot == -1 && !player.isCreative())` → *un item a-t-il été trouvé ?*
- `:160-161` : `if (compound != null && compound.contains(TAG_COLONY_ID) && tempColony != null
  && tempColony.getID() != compound.getInt(TAG_COLONY_ID))` → *quel id de colonie porte-t-il,
  s'il en porte un ?*

Un item trouvé **sans** `TAG_COLONY_ID` est donc parfaitement valide : Java ne lit le tag que
s'il est là.

**Ce que le port faisait.** Un seul champ, `carried: Option<i32>`, documenté uniquement comme
« l'identifiant de colonie que l'item en main porte (`TAG_COLONY_ID`, `:161`) », et testé au
`:152` sous la forme `gate.carried.is_none() && !gate.creative → NoItem`. Deux conséquences :

- le cas « item trouvé, sans tag » était **inreprésentable** : pour ne pas tomber en `NoItem`
  il fallait mentir (`Some(...)`) et risquer un `WrongColony` inventé ;
- le nom du champ masquait la sémantique réelle : ce n'est pas l'id qui décide du refus, c'est
  la présence de l'item.

C'est la classe « argument renommé », et elle produit le cas « le Java accepte là où le port
refuse ».

**Correction** — `survival.rs` : `held: bool` (question du `:152`) séparé de
`carried: Option<i32>` (question du `:161`), avec les deux doc-comments qui disent lequel
répond à quoi ; `admit` teste `!gate.held && !gate.creative` ; `Gate::hut` pose `held: true`.
**Tests** : `a_hut_still_needs_its_item_and_the_event` réécrit (l'attente était fausse au
regard du `:160`, je la tranche contre le Java et je cite la ligne), et
`an_item_without_a_colony_tag_is_not_an_item_from_another_colony` ajouté.

### É3 — `MissingPack` ne citait qu'un de ses deux sites

**Le Java.** La condition « pack absent » a **deux** occurrences, avec **deux messages
différents pour le joueur** :

- `SurvivalHandler.java:142-147` → `BUILDING_MISSING` (et, en plus, le test `scans/`) ;
- `SuppliesHandler.java:70-75` → `NO_CUSTOM_CAMPS` (sans test `scans/`).

**Ce que le port faisait.** Un seul variant `MissingPack`, dont la doc ne citait que
`:142-147`. Le refus existe donc pour deux situations que le joueur ne lit pas de la même
façon, et l'une des deux était invisible.

**Correction** — doc de `Refusal::MissingPack` : les deux sites, les deux clés de traduction,
et la précision que `scans/` n'appartient qu'au premier.

### É4 — `Follow::Data` / `Change::Keep` : la doc disait l'inverse du code

**Le Java.** `RackPlacementHandler.java:42-46` écrit le bloc **puis** applique la donnée du
blueprint (`handleTileEntityPlacement`, méthode à `PlacementHandlers.java:1370-1397`, appelée
depuis `:1344-1347`). La donnée n'est donc pas un détail : c'est l'inventaire du rack.

**Ce que le port fait.** `Change::Keep` est documenté dans `colony_world/intent.rs` comme
« No engine call » : garder la cellule, c'est ne rien écrire. Donc `Follow::Data` **n'écrit
aucune donnée** ; son seul effet est de choisir `Keep` plutôt que `Replace` pour un conteneur.

**Ce que la doc disait.** `Follow::Data` : « La donnée du blueprint s'écrit dans l'entité de
bloc de la cellule » — le contraire du code. Et la table de `Cell::change` :
« Java réécrit le bloc pour reposer sa donnée (`RackPlacementHandler.java:42-46`) : rien à
écrire » — la première moitié décrit Java, la seconde nie la perte.

**Correction** — doc de `Follow::Data` : ce que Java fait, ce que le port ne fait pas, et le
renvoi à `MANQUANT.md` §3 (la perte la plus lourde du port) ; quatrième ligne de la table de
`Cell::change` réécrite pour dire *pourquoi* `Keep` est le moindre mal (garder un inventaire en
place plutôt que le détruire). La citation `:1344-1350` (site d'appel) devient `:1370-1397`
(la méthode) avec le site d'appel à côté.

### É5 — `table::replace` ne faisait pas ce que `add(handler, override)` fait

**Le Java.** `PlacementHandlers.java:87-101` : boucle sur les lignes, `handlers.set(i, handler)`
si la classe est trouvée (`:95`), **sinon `add(handler)` (`:99`)** — donc insertion à l'index 3
(`:145`), pas abandon.

**Ce que le port faisait.** `None => false` : rien n'était inséré, et la doc l'affirmait
(« n'ajoute rien si elle est absente ») — l'inverse du Java.

**Correction** — `replace` retombe sur `insert_at_three` et renvoie `false`, doc corrigée avec
les deux lignes. Effet mesuré : **aucun** sur `Table::java()` (la ligne
`StructurizeGeneral` existe toujours, donc le remplacement est pris) — c'est une fidélité
rétablie, pas un changement de table.
**Test** : `an_absent_override_falls_back_to_the_index_three_insert`.

### É6 — compteur faux : « 41 lignes »

`table.rs` annonçait « La table : **41** lignes » ; `Table::java()` en construit **40**
(22 lignes du bloc `static`, `PlacementHandlers.java:55-79` ; la ligne
`GeneralBlockPlacementHandler` de structurize remplacée en place par celle de MineColonies ;
puis 18 insertions, `PlacementHandlerInitializer.java:23-40`), et le test du même fichier
asserte 40. 41 est le nombre de **classes** (`Handler`), pas de lignes. Corrigé, avec la
décomposition dans l'en-tête.

### É7 — perte non documentée : l'enregistrement du waypoint

`WayPointBlockPlacementHandler.java:44-47` ne vide pas seulement la cellule : dans une colonie
et en construction il appelle `colony.addWayPoint(pos, Blocks.AIR.defaultBlockState())`, donc
il **inscrit le point dans la colonie** (le pathfinder s'en sert). Le port répond
`Verdict::Clears` et s'arrête là : `Verdict` ne porte aucun effet de colonie et `crate::colony`
n'expose pas `addWayPoint`. La perte n'était écrite nulle part — ni dans la doc de la fonction,
ni dans `MANQUANT.md`. Ajoutée en `MANQUANT.md` §7 avec ce qu'il faudrait, et signalée sur
`handlers::waypoint`.

### É8 — « Java se tait : pas de message, pas de son » (faux pour le son)

`Refusal::EventRefused` affirmait qu'un refus de `EventHandler.onBlockHutPlaced` (`:150`) ne
produit ni message ni son. Le message, oui. Le son, non : `SoundUtils.playSuccessSound(player,
player.blockPosition())` est à `:264`, **hors** du `if` de `:150` mais **dans** la branche
`AbstractBlockHut` ouverte à `:140`. Un refus d'événement joue donc le son de **succès**. Le
port ne porte aucun son, donc son refus est muet — c'est un écart de plus que la doc niait.
Corrigé dans les deux endroits (doc du variant + commentaire de `admit`).

### É9 — une citation de `canHandle` qui ne tombe pas sur le `canHandle`

`Handler::source(StructurizeDoDoor)` citait `placement/DoDoorBlockPlacementHandler.java:39-43`.
Ces lignes sont dans la liste de paramètres de `handle` (`39` = `@NotNull final BlockPos pos,`
… `43` = `@Nullable final CompoundTag`). Le `canHandle` est `:31-35`. Corrigé en `:31-35`.

Même classe, plus discrète : `WeatheredCopperPlacementHandler.java:82-107` annonçait `handle`,
qui est `:87-107` (82-85 est `canHandle`). Corrigé.

## 3. Ce qui a été vérifié et qui est juste (pour que personne ne le re-vérifie)

| Affirmation du port | Java | Verdict |
| --- | --- | --- |
| ordre de la table, `add(handler)` insère à 3 | `PlacementHandlers.java:141-148` | exact ; 22 lignes `:57-78` puis 18 insertions `PlacementHandlerInitializer.java:23-40` → Hut en 5, BarracksTower en 15 |
| `BarracksTowerHandler` jamais atteinte | `BarracksTowerHandler.java:31-34` vs `HutPlacementHandler.java:37` | exact, et les deux lignes DO de structurize sont mortes pour la même raison (DoBlock MC en 17 < 18, DoDoor MC en 16 < 19) |
| `SolidPlaceholderPlacementHandler` jamais enregistrée | `initHandlers()` `:20-41` | exact (19 classes enregistrées ; 19 implémentent `IPlacementHandler`, `GatePlacementHandler` hérite au lieu d'implémenter) |
| cache par bloc, pas par état | `:153`, `:167-179` | exact ; aucun `canHandle` du dossier ne lit une propriété (vérifié sur les 41) |
| `Behive` : seul `facing` survit | `BeehivePlacementHandler.java:44` | exact (`defaultBlockState().setValue(FACING, …)`) |
| coop : le monde plus vieux est gardé | `WeatheredCopperPlacementHandler.java:65-78`, `:96-99` | exact : la boucle atteint l'âge du monde ⟺ `world_age >= blueprint_age` |
| infesté → hôte | `InfestedBlocksPlacementHandler.java:41`, `:70-79` | exact |
| hutte : PASS, puis DENY sans blueprint, puis donnée | `HutPlacementHandler.java:48-56`, `:63-99` | exact ; `:125-128` (tour de caserne gratuite) aussi |
| waypoint vidé avant la question de colonie | `:40` | exact, y compris « pas de colonie → vide » |
| tombe debout jamais réécrite | `GravePlacementHandler.java:43-46` | exact (comparaison de **bloc**, comme le port) |
| fluide non-source laissé au monde en construction | `DimensionFluidHandler.java:77-80` | exact ; l'absence de `scheduleTick` (`:82`) est bien dans `MANQUANT.md` §4 |
| jigsaw : `structure_void` → rien, pas de `final_state` → rien, illisible → air | `JigsawPlacementHandler.java:66`, `:70-84`, `:86-89`, `:91` | exact ; le refus du port à la place de l'effacement est un choix assumé et documenté |
| double bloc : basse écrit les deux, haute ne fait rien | `DoDoorBlockPlacementHandler.java:50-59`, `:73-74` ; `FieldPlacementHandler.java:42-46` | exact, y compris `twin` (porte : donnée aux deux moitiés `:61-67` ; épouvantail : à la cellule courante `:48-59`) |
| épouvantail / plantation hors huttes | `ModBlocks.java:90-91` | exact |
| porte de colonie = `DoorBlock`, sauvée par l'ordre | `AbstractBlockGate.java:40`, `:45-46` | exact (`gate_iron` / `gate_wood`) |
| listes vanilla de `kind.rs` : `:336`, `:411`, `:460`, `:533`, `:585`, `:632-634`, `:675`, `:731`, `:786`, `:893`, `:987`, `:1143` | — | toutes exactes |
| `Handler::source`, les 39 autres entrées | — | exactes ; la plupart pointent la **déclaration de classe** et non le corps du `canHandle` (constante, sans conséquence sémantique) |
| les 8 refus de `SurvivalHandler` et leurs 10 clés | `:92`, `:105`, `:113`, `:127`, `:142`, `:150`, `:152`, `:161` ; `SuppliesHandler.java:70`, `:81`, `:122` | compte exact (8 puis 10), **ordre exact** : blueprint → permission → hôtel de ville → boîte → pack → événement → item → colonie |
| `supplies` : pack → une caisse par joueur → item | `SuppliesHandler.java:70`, `:81-87`, `:106-125` | exact ; `instant` (`:99-104`, `:137`) et `creative` (`:82`) sont bien les deux autres exceptions |
| `supplyship` → caisse, `supplycamp` → camp | `:90-97` | exact **et** le bon item (`ModItems.supplyChest` / `supplyCamp`) |
| deux portes de Domum seulement | `ModBlocks.java:137` et `:146` (domum) | exact : `vanilla_doors_compat` et `fancy_door` sont bien les deux seules `AbstractBlockDoor` |
| `parse_state` : nom sans espace de noms → `minecraft:` | `BlockStateParser.parseForBlock` (`:74`) | exact |
| `Cell::change` : conteneur même bloc → `Keep` | `intent.rs` (`Change::Keep`) | exact (le problème était la doc, É4) |

## 4. Les bornes de distance et de chevauchement

Il n'y en a **aucune** dans ce module, et c'est conforme au Java :

- la seule règle de distance (hôtel de ville) arrive déjà résolue en booléen,
  `Gate::far_enough` ← `IColonyManager.isFarEnoughFromColonies(world, blockPos)`
  (`SurvivalHandler.java:115`) ;
- la seule règle de chevauchement (boîte du blueprint entièrement dans la colonie) arrive en
  booléen, `Gate::inside` ← `isBlueprintInColony` (`:127`, corps `:296-325`) ; le port ne la
  recalcule pas (la boîte est `Placing::boxed`, le propriétaire de chunk
  `Manager::owner_at`), et c'est dit dans l'en-tête de `survival.rs`.

Vérifié qu'aucune constante numérique n'a été inventée : `rg "const [A-Z_]+: (i|u|f)(8|16|32|64)"`
sur `src/placement/` ne rend **rien**. Donc rien à auditer de ce côté — et rien qui puisse
diverger silencieusement.

## 5. Tests

Ajoutés (aucun test supprimé ni désactivé) :

| test | fichier | ce qu'il fige |
| --- | --- | --- |
| `a_postbox_and_a_stash_are_colony_blocks_but_not_huts` | `kind.rs` | É1, sens « pas des huttes » |
| `a_quarry_is_a_hut_without_the_blockhut_prefix` | `kind.rs` | É1, sens « huttes sans préfixe » |
| `an_item_without_a_colony_tag_is_not_an_item_from_another_colony` | `survival.rs` | É2, le cas que Java accepte |
| `an_absent_override_falls_back_to_the_index_three_insert` | `table.rs` | É5 |

Réécrits parce que leur attente contredisait le Java (ligne citée dans le commentaire du test) :

- `a_hut_still_needs_its_item_and_the_event` : passait un `carried: None` pour déclencher
  `NoItem`, ce qui confondait `:152` et `:161` ; le `NoItem` se déclenche maintenant sur
  `held = false` et l'item sans tag est accepté.
- `a_scarecrow_is_not_a_hut_whatever_its_id_says` : affirmait `is_hut(blockpostbox)` et
  `is_hut(blockstash)` ; les deux assertions sont fausses contre
  `AbstractBlockHut.java:57` et sont maintenant négatives.

## 6. La commande que j'aurais lancée

Aucune compilation n'a été lancée (règle 2 / règle 5 du brief). Ce que j'aurais lancé, dans
l'ordre :

```sh
ssh deb '/home/zaccou/bin/port-check placement'
# à défaut, à la main (verrou global inclus) :
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 placement::'
```

`port-check` est le seul chemin sanctionné sur cette machine (verrou `flock` : deux
compilations simultanées ont déjà gelé l'hôte deux fois). Si le retour est ROUGE, les
premières erreurs à attendre sont hors de mon dossier (`src/render/` est en écriture
concurrente) : elles ne viennent pas de ces changements.

## 7. Ce que je n'ai pas pu vérifier

1. **Les comptes du corpus dans `kind.rs`.** `data/minecolonies/structure/` est **vide** dans
   mon conteneur (0 `.nbt`), donc aucun des comptes cités n'est mesurable ici :
   `blockminecoloniesrack` 10 886, `blocksubstitution` 8 960, `blocksolidsubstitution` 7 278,
   `fancy_door` 3 828, `vanilla_doors_compat` 1 734, `blockhutbarrackstower` 542,
   `blockfluidsubstitution` 426, `blockminecoloniesnamedgrave` 415, `blocktagsubstitution` 264,
   `blockhutfield` 216, `gate_iron` 186, `blockwaypoint` 143, `gate_wood` 116,
   `blockhutplantationfield` 98. Ce sont exactement les chiffres qu'un « compteur faux »
   produirait : à rejouer sur la machine où le corpus est monté, en distinguant bien cellules
   et fichiers (une palette NBT est dédupliquée par fichier).
2. **`is_double_plant` inclut `tall_grass` et `large_fern`.** Le `canHandle` est
   `instanceof DoublePlantBlock` (`PlacementHandlers.java:585`). Ces deux blocs sont, dans mon
   souvenir de vanilla 1.20.1, des `TallGrassBlock` et **non** des `DoublePlantBlock` : les
   inclure ferait déléguer à la ligne structurize `DoublePlant` (row 11) un bloc que Java
   envoie au handler général. Je n'ai **aucune** source vanilla dans ce conteneur (pas de jar
   décompilé, pas de mappings) pour le prouver ligne à ligne, donc **je n'ai pas touché au
   code** — mais si la hiérarchie le confirme, les deux ids doivent sortir de la liste.
3. **`is_falling` : `suspicious_sand` et `suspicious_gravel`.** Même question de hiérarchie
   vanilla (`FallingBlock || Fallable`, `:336`), même impossibilité de trancher ici. À noter
   quand même : `dragon_egg` **est** un `FallingBlock` en vanilla, et c'est la ligne
   `SpecialBlock` (12) qui le prend avant `FallingBlock` (16) — l'ordre est bon des deux côtés.
4. **`is_container` est une liste, pas une classe.** `instanceof BaseEntityBlock` (`:893`)
   couvre beaucoup plus que les 17 ids et les trois suffixes du port. Chaque oubli tombe au
   handler général, qui écrit aussi la donnée (`GeneralBlockPlacementHandler.java:80-91`) :
   seule la perte du `try/catch` du conteneur (`PlacementHandlers.java:904-917`) est en jeu.
   Le coût est écrit dans `MANQUANT.md` §2 et je n'ai pas tenté d'énumérer les blocs manquants.
5. **Le troisième argument de `parseForBlock`.** La doc du port dit « Le lecteur de Java est
   **indulgent** (`false` en troisième argument, `:74`) ». Je crois que ce booléen est
   `allowTag` (donc que `false` interdit `#tag`, ce que le port refuse explicitement) et que
   l'indulgence sur les propriétés absentes est une **autre** propriété du parseur : la
   parenthèse attribuerait donc l'indulgence au mauvais argument. Sans source vanilla, je ne
   l'ai pas réécrite — c'est une phrase à vérifier avant de la garder.
6. **Le double écran du champ de plantation.** `SurvivalHandler.java:134-139` n'a **pas** de
   `return` : Java ouvre la fenêtre du champ puis continue vers `:140` (échec du test
   `AbstractBlockHut`) puis vers la fenêtre de décoration `:266-284`. Le port s'arrête au
   champ (`Admission::Field`). Je l'ai documenté, je n'ai pas modélisé la seconde fenêtre.
7. **`is_copper` reste une heuristique de nom** (`contains("copper")` moins `waxed`, `_ore`,
   `raw_`) là où Java teste `instanceof WeatheringCopper` (`:84`). C'est juste pour tous les
   blocs de 1.20.1 que je connais, mais ce n'est pas une preuve : il faudrait la hiérarchie
   vanilla pour l'affirmer (même limite que 2 et 3).
8. **Les 19 `canHandle` de MineColonies et les 22 de structurize** ont été lus un par un, mais
   je n'ai pas pu vérifier le comportement **runtime** du cache de `getHandler` après un
   `add(handler, override)` (le défaut est décrit dans l'en-tête de `table.rs` : `add(handler)`
   vide le cache `:146`, `add(handler, override)` non `:87-101`). C'est un fait de code, pas un
   fait mesuré.
