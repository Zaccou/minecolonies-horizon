# MANQUANT — ce que « sauver une colonie » réclame et que le port n'a pas

Écrit pour `src/wire_persistence`, dans le format de `src/persistence/MANQUANT.md` : chaque entrée dit
**ce qui manque, d'où ça vient, ce que ça coûte, et la sortie exacte** quand elle existe.

---

## 1. L'hôtel de ville n'a pas de block entity — l'ancre n'existe pas encore

**Ce qui manque.** Un block entity à la position de la mairie. `src/lib.rs:292-295` déclare le type
`minecolonies:hut` pour **un seul bloc** :

```rust
let kind = registrar.block_entity_type(hut::TYPE_ID).blocks(&[hut::BLOCK_ID]).build();
```

`hut::BLOCK_ID` est `minecolonies:blockhutbuilder` (`src/hut.rs:26`), et
`data/minecolonies/horizon/block/blockhuttownhall.json` ne déclare aucun block entity (il n'a que
`properties`, `state_properties`, `default_state`, `shapes` et `template`).

**D'où ça vient.** Le premier commit du port n'a déclaré qu'une hutte, celle qui porte la démonstration
« placer, cliquer, embaucher ». Le fichier de bloc de la mairie existe (il est dans la ménagerie de 86
blocs du mod) mais rien ne lui donne de compound.

**Ce que ça coûte.** En jeu, [`crate::wire_persistence::save`] répond
`WriteRefusal::NothingThere { at }` à la position d'une mairie réelle, et
[`crate::wire_persistence::restore`] répond `Refusal::NothingThere { at }` : il n'y a rien à lire parce
qu'il n'y a rien. C'est la bonne réponse à la mauvaise question — et c'est **aussi** le cas de
`crate::wiring`, qui ancre `colonyRecord` sur ce même block entity absent. Aucun des deux modules ne
peut réparer ça : `src/lib.rs` n'est pas dans leur dossier.

**La sortie.** Une ligne, exprès au pluriel de blocs :

```rust
let kind = registrar
    .block_entity_type(hut::TYPE_ID)
    .blocks(&[hut::BLOCK_ID, "minecolonies:blockhuttownhall"])
    .build();
```

Coût annexe à vérifier : le block entity doit être ouvert au clic de la mairie (`crate::blocks` donne
déjà `Click::TownHall` pour ce bloc), et le conteneur 3×3 déclaré par `hut::container()` n'a de sens que
pour une hutte de stockage.

---

## 2. Le refus de casser la mairie n'est pas abonné

**Ce qui manque.** `Hooks::break_block`. Le hook existe et dit tout ce qu'il faut
(`crates/horizon-mod-vocab/src/hooks/break_block.rs:1-27` : `contract = "cancel"`, `out = "canceled"`,
« Set `canceled` to keep the block: nothing is destroyed or dropped »). `src/lib.rs:207-350`
implémente `register` (`:229`), `right_click_block` (`:305`), `register_commands` (`:313`),
`run_mod_command` (`:319`) et `entity_join_level` (`:335`) — pas celui-là.

**D'où ça vient.** Le port a été taillé autour d'une hutte qu'on pose et qu'on clique ; la casse n'était
pas dans la première tranche.

**Ce que ça coûte — c'est le point le plus cher de ce module.** Un joueur casse la mairie à la pioche et
**la colonie est perdue sans un mot** : le compound du block entity *est* la sauvegarde
(`crates/horizon-mod-vocab/src/host/block_entities.rs:107-130`), il n'y a ni fichier ni copie de secours
derrière, et les huttes restent avec un lien mort (`aftermath::Link::Dangling`). En Java, la casse est
annulée par défaut (`ColonyPermissionEventHandler.java:236-238`, sur `BlockHutTownHall.getValidBreak`,
`:150-153`) et, même autorisée, elle ne retire qu'un bâtiment : le compound de la colonie est un fichier
(`api/util/constant/ColonyManagerConstants.java:21`, `colonies.dat`).

**La sortie.** Une méthode dans `src/lib.rs`, un module `wire_break` à côté de `wire_persistence`, et la
règle de Java à recopier : annuler tant que la casse n'est pas « valide » et que l'auteur n'est pas en
créatif, puis `building.destroy()` — la suppression de la colonie restant réservée au mode pvp
(`ColonyPermissionEventHandler.java:254`). Ce module-ci ne peut pas la porter : il n'expose que des
données, et une donnée ne s'abonne à rien.

---

## 3. Pas de fichier, donc pas de copie de secours

**Ce qui manque.** Un endroit où écrire la colonie ailleurs que dans le compound du bloc. Java a trois
choses que le SDK n'a pas : `colonies.dat` (`api/util/constant/ColonyManagerConstants.java:21`), un
`colony<id>.dat` par colonie (`:41`, écrit par `core/util/BackUpHelper.java:347`), et la reprise sur
copie de secours (`core/colony/IColonyManagerCapability.java:166-175` pour le manager,
`core/util/BackUpHelper.java:413-461` pour une colonie) qui reprend le fichier précédent quand le
courant ne se lit pas.

**D'où ça vient.** Un mod wasm n'a pas de `std::fs`, et `crates/horizon-mod-vocab/src/host/` n'a aucune
zone de sauvegarde du monde : les zones sont `advancements`, `block_entities`, `block_states`, …,
`levels`, `players`, `world_edit`.

**Ce que ça coûte.** Pas de retour en arrière. Une sauvegarde refusée (`Refusal`) n'a rien où retomber,
alors que Java retombe sur sa copie. Et c'est la raison pour laquelle `crate::persistence` **refuse** une
sauvegarde sans `citizenManager` ou sans `buildingManager` au lieu de la lire vide comme Java : un refus
nommé vaut mieux qu'une colonie silencieusement vidée qu'on ne pourra pas restaurer.

**La sortie la plus courte qui existe aujourd'hui**, et elle coûte cher : le même compound recopié dans
le block entity de chaque hutte de la colonie (les positions sont dans `colonySave.colony.buildingManager`,
donc rien n'est à deviner), écrit à chaque [`save`] — c'est-à-dire N écritures de compound par
sauvegarde, et une politique de « qui gagne » quand deux huttes portent deux âges différents. Ce module
ne le fait pas : il n'y a aujourd'hui aucune raison de relire ces copies (aucun hook ne se déclenche
après la pose d'une nouvelle mairie, cf. §2), et une copie que rien ne relit est un format mort de plus.

---

## 4. Un mod ne peut pas nommer la dimension d'un `LevelRef`

**Ce qui manque.** `LevelRef::dimension()` rend un `DimensionKey`, et le nom (`minecraft:overworld`) est
`dimension_id`, qui vit dans le module `#[doc(hidden)]` du vocabulaire
(`crates/horizon-mod-vocab/src/exports/registry_keys.rs:3-12`, « load-owned key resolution, used by the
game at the registry boundaries »).

**Ce que fait l'enveloppe.** Elle identifie l'ancre par sa **position** seulement, et la dimension reste
là où Java la met : dans le compound de la colonie, sous `dimension` (`Colony.java:917`).

**Ce que ça coûte.** Une sauvegarde recopiée du Nether vers l'Overworld à la même position n'est pas
refusée par l'enveloppe ; c'est `crate::colony` qui répondra pour la dimension qu'elle porte. En pratique
il faut deux copies à la même position dans deux mondes, ce qu'une structure ne fait pas.

**La sortie.** Soit `dimension_id` sort du module caché, soit `LevelRef` gagne un accesseur public au nom.
Les deux sont des lignes dans `crates/`, que ce module ne touche pas.

---

## 5. Sixième copie de la lecture d'un entier NBT

**Ce qui manque.** Une seule fonction de lecture de tag pour tout le crate. `src/colony/nbt.rs:52`,
`src/building/nbt.rs:45`, `src/research/nbt.rs:25` et `src/persistence/mod.rs:556` en gardent chacun une,
et ce module en ajoute deux (`envelope::whole`, `wire_persistence::whole`) parce qu'aucune n'est
`pub(crate)` — la cinquième et la sixième.

**La sortie.** `pub(crate) mod nbt;` dans `src/lib.rs`, et cinq fichiers qui pointent dessus. Une ligne
hors de mon dossier. (`src/persistence/MANQUANT.md` §9 dit déjà la même chose pour la quatrième.)

---

## 6. `Outcome::Unchanged` n'est pas atteignable en test

**Ce qui manque.** Un faux hôte qui réponde `Ok(false)` à `block_entity_merge_data`. Celui du port
(`src/harness/level.rs:156-162`, `merge_at`) répond toujours `true`.

**Ce que ça coûte.** Le test d'idempotence vérifie les octets (écrire deux fois laisse le même compound),
pas la variante `Outcome::Unchanged`. La variante reste nécessaire : elle est la réponse documentée de
l'hôte pour « no change, or data nested too deep, or data the entity cannot load »
(`host/block_entities.rs:111-113`), et les trois sont indiscernables depuis l'API — donc `Unchanged` n'est
jamais une preuve d'écriture, ce que la doc de [`crate::wire_persistence::Outcome`] dit.

**La sortie.** Une méthode `FakeLevel::refuse_merge` ou `merge_at` qui compare avant d'écrire, dans
`src/harness/level.rs` — un fichier qui n'est pas dans mon dossier.

---

## 7. Java écrit cinq clés sur un block entity de colonie ; ce module n'en écrit aucune

**Ce qui manque.** `core/tileentities/TileEntityColonyBuilding.java:438-450` écrit, sur le block
entity de **chaque** bâtiment d'une colonie : `colony` (l'id, un `int`, `:442`), `mirror` (un
**booléen**, `:443`), `pack` (`:444`), `path` (`:445`) et `type` (le nom de registre du bâtiment,
`:446-449`). `load` (`:362-436`) relit les cinq avec un défaut : `colony` sous un `contains`
(`:365-368`, absent vaut `0`, et un `0` relance la recherche par position, `:177-180`), `mirror` par
`getBoolean` (`:369`), `pack` / `path` par `getString` (vide), `type` sous un `contains` (`:431-434`).

Ce module-ci n'écrit que `colonySave`, et ne lit de Java que `colony` (le repli d'`anchor_id_in`, fait
le 18/11). Les quatre autres n'ont pas d'équivalent dans le port : `src/hut.rs:42-46` réutilise les
noms `style` et `mirror` avec **d'autres types** (`String` pour `mirror`, là où Java pose un booléen)
et nomme `blueprint` ce que Java appelle `path`, sans jamais écrire `pack` ni `type`.

**D'où ça vient.** Le port a taillé la hutte autour d'un état de jeu (`style`, `mirror`, `level`,
`hired`) et non autour du compound de Java ; `style` est même une clé **de lecture** chez Java, où elle
passe par `BlueprintMapping.getStyleMapping` (`:373-375`) avant de retomber sur `pack` (`:390`) — deux
sémantiques différentes sous un nom identique.

**Ce que ça coûte.** Aucun des noms que Java relit n'est réécrit au bon type : une mairie ou une hutte
convertie depuis Java se relit dans le port avec les défauts (`mirror` texte → `NONE`), et l'inverse
n'est pas vrai non plus. C'est un travail de `src/hut.rs`, hors de ce dossier, et il demande de trancher
d'abord ce que `style` doit vouloir dire dans ce port.

**La sortie.** Écrire `mirror` en booléen (ou lire les deux formes), `path` à côté de `blueprint`,
`pack` et `type`; la règle de lecture est `TileEntityColonyBuilding.java:362-436`, la règle d'écriture
`:438-450`. Une clé à la fois, chacune avec son test — pas dans la même tranche que ce module.

---

## 8. Deux refus de ce module ne sont pas atteignables en test

**Ce qui manque.** Un faux hôte qui sache dire « un block entity se tient là et son compound ne se lit
pas ». `FakeHost::block_entity` ne rend une poignée que là où `has_data` est vrai
(`src/harness/host.rs:133-136`), et `block_entity_data` rend alors toujours le compound
(`:191-197`) : `Refusal::Unreadable` (`src/wire_persistence/mod.rs`) et `WriteRefusal::Stale`
(la poignée périmée de `merge_data`) n'ont donc aucun chemin de test. Même famille que le §6.

**Ce que ça coûte.** Deux variantes sur dix-neuf — six refus de lecture, cinq d'écriture, huit d'enveloppe —
ne sont prouvées que par leur nom dans `every_read_and_write_refusal_has_its_own_name`, pas par le
comportement qui les produit. Les deux viennent de la même phrase du SDK — « Stale handles read as `None` ;
Result-returning methods report `Stale` » (`crates/horizon-mod-vocab/src/block/types.rs:267-270`) — et le
jour où cette phrase change, rien ici ne le signale.

**La sortie.** `FakeLevel::drop_data(pos)` (retire le compound en laissant le bloc, ce qu'un tick en
cours fait voir) et `FakeHost::stale(entity)`, dans `src/harness/` — un dossier qui n'est pas le mien.
