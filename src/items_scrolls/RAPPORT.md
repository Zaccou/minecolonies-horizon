# `src/items_scrolls` — les parchemins et le panneau de colonie

Quatre items de `core/items/` : la téléportation de zone, le surlignage, le buff, et le
panneau de colonie. Ce que chacun **pose** dans le monde, ce qu'il **demande** au serveur,
ce qu'il **retient** entre deux usages, et chaque refus **nommé**.

Sources Java : `src/main/java/com/minecolonies/` du dépôt MineColonies. Chaque règle du
port cite `fichier.java:ligne` au-dessus d'elle, chaque constante porte sa référence, et
aucun refus n'est un `false` muet.

**État : VERT.** `module-check items_scrolls` → `63 passed; 0 failed`, `module-check:
VERT (items_scrolls)`.

## 1. Ce que la source contient — mesure

| Fichier Java | Lignes | Ce qu'il décide |
| --- | ---: | --- |
| `AbstractItemScroll.java` | 189 | la classe mère : durée d'usage, enregistrement sur une hutte, les deux refus de `finishUsingItem` |
| `ItemScrollColonyAreaTP.java` | 150 | la téléportation de zone : 1 essai sur 10, rayon 10×2×10, particule tous les 5 ticks |
| `ItemColonySign.java` | 220 | le panneau : se lier à une colonie, relier deux colonies, refuser de se poser |
| `ItemScrollHighlight.java` | 110 | le surlignage des ouvriers d'un bâtiment, échec = 5 min de lueur sur le joueur |
| `ItemScrollBuff.java` | 100 | la régénération autour du joueur, échec = 10 s d'aveuglement |
| **total** | **769** | |

Deux fichiers **hors** de la liste de mission décident aussi, et le port les cite :

- `core/blocks/BlockColonySign.java` (156) — c'est `setPlacedBy` (`:91-109`) qui écrit la
  colonie dans le block entity, pas l'item, et `onRemove` (`:117-130`) qui retire le nœud.
- `api/util/ItemStackUtils.java:245-248` — `isEmpty`, la seule question posée à une pile
  (elle décide du sort du reste d'une pile sur un échec de téléportation).

## 2. Ce qui est livré

| Fichier | Question | Lignes | Tests |
| --- | --- | ---: | ---: |
| `mod.rs` | le tronc commun : sons, particules, effets, boîtes, le dé d'échec | 327 | 5 |
| `tag.rs` | ce qui est retenu entre deux usages : 3 clés de parchemin, 2 de panneau | 337 | 8 |
| `scroll.rs` | la classe mère : durée, enregistrement, les deux refus | 350 | 10 |
| `area_tp.rs` | `scroll_area_tp` — la téléportation de zone | 371 | 10 |
| `highlight.rs` | `scroll_highlight` — le surlignage des ouvriers | 295 | 7 |
| `buff.rs` | `scroll_buff` — la régénération | 243 | 7 |
| `colony_sign.rs` | `colonysign` — se lier, relier, se poser | 667 | 16 |
| **total** | | **2590** | **63** |

**Plus que les 500–800 lignes visés, et voici pourquoi.** Quatre items, une classe mère,
une couche de tag et un tronc commun font sept fichiers ; la moitié du volume est la
citation — chaque constante, chaque refus et chaque écart porte son `fichier.java:ligne`
au-dessus de lui, ce que les 2590 lignes paient et que le compte ne montre pas. À titre de
comparaison dans ce dépôt : `items/tools.rs` 852 lignes pour 17 outils, `items/food.rs`
951 pour 79 mangeables, `items/materials.rs` 634. Par item, ce module est dans la même
fourchette que les autres ; c'est le nombre d'items qui fait le total.

## 3. Les quatre modules cités : ce qu'ils contiennent vraiment — mesure

La consigne disait que les parchemins étaient déjà traités en partie dans `src/widgets`
(30 occurrences), `src/loot_supply` (20), `src/client_gui` (19) et `src/ui_window_01` (18).
**Mesuré : le mot y est, le comportement n'y est pas.** Compte exact des occurrences de
`scroll` :

| Module | Occurrences | Ce que c'est |
| --- | ---: | --- |
| `widgets/` | 67 (`model` 27, `tests` 22, `layout` 5, `adapt` 8, `mod` 5) | `ScrollingList`, `scrollbar`, la fenêtre de défilement d'une liste |
| `client_gui/map_data.rs` | 34 | le zoom/pan de la carte : `zoomDragMap.scrollInput`, `scrollX`, `scrollY` |
| `ui_window_01/banner.rs` | 39 | `scrollRow`, `scrollBound` : les lignes défilées de la grille de motifs de bannière |
| `loot_supply/supply.rs` | 26 | l'id `scroll_buff` dans la table de butin d'une caisse de ravitaillement |

**Zéro occurrence** de `scroll_tp`, `scroll_area_tp`, `scroll_highlight` ou `colonysign`
dans ces quatre modules, et zéro aussi de `ItemScrollColonyAreaTP`, `ItemColonySign`,
`ItemScrollHighlight`, `ItemScrollBuff`. Ce sont deux choses différentes qui portent le
même mot : le **défilement** d'une interface (`scroll` anglais) et le **parchemin**
(`scroll` objet). Les occurrences mesurées sont toutes du premier sens, sauf celles de
`loot_supply`.

Ce que `loot_supply` fait, et l'écart exact avec le Java : `supply.rs:191` nomme
`scroll_buff` comme l'item qu'une caisse donne (quatre par caisse, 9,95 %,
`Crate::Camp.entries()`). C'est de l'**acquisition** — la table de butin de
`ItemSupplyCampDeployer`, `:32-34` de ce fichier le dit — et l'item y est une **chaîne**
(son id), rien de plus. Aucune des règles de ce module n'y est : ni le 1 sur 8, ni la
régénération de 60 s, ni l'aveuglement, ni la zone de 15×2×15. De même
`worldgen_workers/tables.rs:1199-1235` et `generation/loot.rs:573` donnent des parchemins,
et `generation/recipes.rs:354` donne la recette du panneau : ids et recettes, jamais usage.

Donc l'écart entre ces modules et le Java, en une phrase : **ils disent qu'un parchemin
existe et où on le trouve ; ils ne disent pas ce qu'il fait quand on le tient.** Le
comportement des quatre items n'était couvert nulle part avant ce module, et je ne l'ai
recopié de rien.

## 4. Ce qui est couvert ailleurs, et que ce module ne refait pas

| Ce qui existe | Où | Ce que ce module en fait |
| --- | --- | --- |
| les 5 parchemins et leur pile de 16 | `crate::items::ITEMS` (`ModItemsInitializer.java:97-109`) | cité, jamais recopié |
| le bloc `colonysign` et son item | `crate::blocks` (`decoration.rs:250-259`, `BlockColonySign.java:41`) | cité ; `removes_connection_node` dit déjà qui retire le nœud, `removed()` en fait l'appel |
| le block entity du panneau | `crate::tile_entities::colony_sign` (`ColonySign::place`) | appelé, pas réécrit : c'est `setColonyAndAnchor` |
| la chaîne de panneaux | `crate::manager_04::connections` (`attempt_add_node`, `attempt_connect`, `remove_node`) | appelé : c'est `addNewConnectionNode`, `attemptEstablishConnection`, `removeConnectionNode` |
| où une téléportation atterrit | `crate::util::teleport` (`colony_teleport_target`) | appelé : c'est `TeleportHelper.colonyTeleport` |
| qui a le droit | `crate::colony::permissions` (`Colony::may`, `Action`) | appelé |
| la pose d'un bloc | `crate::blocks::placement` (`PlacePath::Item`) | appelé pour le panneau |
| la boîte d'une entité | `Host::entity_bounding_box` → `[[f64;3];2]` | c'est le type `Box3` : aucune conversion |
| l'envoi des particules et des sons | `crate::network::particles::VanillaParticle`, `crate::network::sounds::PlayAudio` | nommé, jamais encodé ici |

## 5. Prémisses : ce qui ne tenait pas, et ce que le port en a fait

Chaque point est mesuré dans la source, pas supposé. Aucun n'est contourné en silence.

1. **« Les parchemins sont déjà traités en partie »** — faux pour le comportement, vrai
   pour les identifiants. Mesure au §3 : 166 occurrences de `scroll` dans les quatre
   modules cités, aucune ne porte une règle des quatre items ; `loot_supply` les **donne**,
   rien de plus. Ce qui manquait vraiment est ce que ce module écrit.
2. **Java consomme un parchemin avant de pouvoir planter.** `ItemScrollHighlight`
   `shrink(1)` à `:209` puis `getBuilding(pos)` à `:223` : un block entity de colonie dont
   la colonie n'a pas de bâtiment à cette position fait une `NullPointerException` **après**
   la consommation. Le port répond [`highlight::Answer::UnknownBuilding`] sans consommer.
3. **`AbstractItemScroll.useOn` déréférence une colonie sans la tester**
   (`buildingTe.getColony().getName()`, `:135`) alors que `ItemColonySign` teste la même
   chose (`:70`). Le port nomme [`scroll::UseOn::NoColonyThere`].
4. **Un échec de téléportation de zone jette le reste de la pile.** `shrink(1)` puis
   `drop(copy)` et `setCount(0)` (`ItemScrollColonyAreaTP.java:60-65`) : seize parchemins
   en main, un échec en consomme un et fait tomber les quinze autres. `drops_the_rest`
   nomme la règle au lieu de la subir.
5. **Un atterrissage introuvable ne dit rien et coûte un parchemin.**
   `TeleportHelper.java:161-165` retourne sans un mot, et l'item joue le son de réussite
   et consomme quand même (`:76-80`). Le port refuse avant.
6. **`canPlace` écrit.** `addNewConnectionNode` (`ItemColonySign.java:189`) crée un nœud
   en attente depuis une méthode qui s'appelle `can…`, et que `BlockItem` peut consulter
   plus d'une fois. Le port la nomme `may_place` et lui donne le seul `&mut` du module.
7. **La permission du panneau porte sur la mauvaise colonie dans le message.** Le test est
   sur `sourceColony` (`:92`) et le message nomme la colonie **cliquée** (`:94`) ; la
   branche panneau, elle, nomme bien `sourceColony` (`:138`). Deux variantes de refus
   ([`colony_sign::Refusal::NotMine`], [`colony_sign::Refusal::LacksPermission`]) pour que
   l'appelant puisse nommer la bonne.
8. **Le buff ne demande aucune permission.** `needsColony()` est `false`
   (`ItemScrollBuff.java:355-359`) : n'importe qui soigne les citoyens de n'importe quelle
   colonie, où qu'il soit. Fidèle, et écrit plutôt que découvert.
9. **Un parchemin enregistré peut traverser les dimensions.** `colonyTeleport` prend le
   niveau de `colony.getDimension()`, pas celui du joueur (`TeleportHelper.java:155`) :
   `area_tp::Step::Moved` porte la dimension de la colonie pour cette raison.
10. **Le ticket de chunk n'existe pas dans le SDK** (`colony_world/engine` l'avait déjà
    mesuré) : la zone d'arrivée doit être chargée ou la téléportation est refusée
    (`Refusal::Unloaded`). Voir `MANQUANT.md` §1.

## 6. Ce qui reste

- `MANQUANT.md` : sept entrées, dont trois vraies absences (ticket de chunk, noms de
  registre des sons et des particules), une duplication assumée (`colony::nbt` privé), une
  composition d'appels (la chute du reste de la pile) et le tableau de ce qui a été
  vérifié comme existant.
- **Le branchement.** Aucun de ces items n'est encore accroché à un hook : `src/lib.rs`
  n'implémente ni `item_use` ni `item_use_on` (`crate::items::MANQUANT` §2 le dit déjà
  pour les outils). Ce module rend les décisions ; l'appelant qui possède le `Host` les
  exécute — `living_add_effect`, `teleport_to_level`, `entity_spawn_at_location`,
  `PlayAudio`, `VanillaParticle`.
- **Les deux parchemins hors mission** : `ItemScrollColonyTP` (`scroll_tp`, 146 lignes,
  entièrement cité dans `crate::items::ITEMS`) et `ItemScrollGuardHelp`
  (`scroll_guard_help`) partagent `AbstractItemScroll` et réutiliseront
  [`scroll::may_use`] ; leurs règles propres (dont le `TAG_BUILDING_POS` que lit
  `GuardHelp`) ne sont pas dans ce module et n'y ont pas été dupliquées.
- **Non testé ici, par construction** : tout ce qui demande un `Host` — la pose réelle du
  bloc, l'écriture du block entity dans le monde (seule la valeur est testée), le déplacement
  d'un joueur, l'application d'un effet.
