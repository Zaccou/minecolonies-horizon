# T-0299 — Les quatorze types de block entity : un seul enregistré, treize muets

**Base mesurée** : `d5bbf7f9d91cf7c3544949d1c417a3a7650aefcc` (arbre d'intégration).
**Question** : pour chaque variante de `Kind` (`src/tile_entities/mod.rs:113-128`, table `ALL`
`src/tile_entities/mod.rs:132-147`), son type est-il enregistré ? Si non, quels blocs Java
devrait-il couvrir, ces blocs existent-ils dans le pack, et quelle règle portées/testée/
consommée est donc morte en jeu ?

## Méthode (mesurée le jour du ticket, pas recopiée)

- **Enregistrement** : recherche de chaque constante `<module>::TYPE_ID` sur tout `src/`
  (pas seulement `src/lib.rs`), plus `block_entity_type` / `block_entity_part` en code de
  production, plus un éventuel enregistrement délégué par `Kind::ALL` / `Kind::type_id()`
  dans `register` (aucun : `grep` de `Kind::ALL` et `type_id()` dans `src/lib.rs` = 0 appel
  d'enregistrement ; les seules occurrences de production de `block_entity_type` /
  `block_entity_part` sont `src/lib.rs:394` et `src/lib.rs:398`, avec l'`expect` à
  `src/lib.rs:399`).
- **Blocs Java** : `TileEntityInitializer.java:17-46` (association type → blocs), résolus
  jusqu'à l'identifiant de registre (`BLOCK_NAME` / `REGISTRY_NAME` / `getHutName()` du
  bloc, lignes citées par ligne du tableau).
- **Présence dans le pack** : le registre de blocs du pack est déclaré par
  `data/minecolonies/horizon/block/<id>.json` (86 fichiers comptés). « Présent » ci-dessous
  signifie : ce fichier existe. Cherché dans ce seul répertoire, exhaustivement.
- **Règle / test / consommateur** : fonction de règle du module port (`pub fn`), premier
  test qui l'exerce, et recherche du consommateur de production sur tout `src/`
  (un consommateur cité sans appelant de production est dit tel quel).

Résultat d'enregistrement, en une phrase : **un seul type est enregistré, et ce n'est même
pas l'un des quatorze `Kind`** — c'est le type propre au port `minecolonies:hut`
(`src/hut.rs:94`), déclaré sur les 48 blocs de `hut::BLOCK_IDS` (`src/hut.rs:42`, tableau
de 48 identifiants) par `src/lib.rs:394-399`, porté par `HutBlockEntity`
(`src/lib.rs:811`, `impl BlockEntityPart` `src/lib.rs:817`). Les quatorze `TYPE_ID` de
`Kind` n'apparaissent en production que dans la table `src/tile_entities/mod.rs:152-165`,
plus trois usages isolés qui ne sont pas des enregistrements : `barrel::TYPE_ID` employé
comme identifiant de bloc dans un test de hutte (`src/hut.rs:477`) et comparé dans
`rule_for` (`src/tile_entities/tick.rs:55`), `grave::TYPE_ID` comparé dans le slot
(`src/loops/hut_tick.rs:168`). Aucun des treize autres n'est jamais passé à
`block_entity_type`. Le dispatch confirme la conséquence : `rule_for`
(`src/tile_entities/tick.rs:51-59`) ne rend une règle que pour `hut::TYPE_ID`
(`src/tile_entities/tick.rs:52`) et `barrel::TYPE_ID` (`src/tile_entities/tick.rs:55`) ;
tout autre type enregistré retournerait `None` et serait laissé au jeu sans écriture
(commentaire `src/tile_entities/tick.rs:46-50`). Un bloc sans type déclaré n'est jamais
un `BlockEntity::Mod` : ni tick, ni compound sauvé, ni `container_changed`.

## Le tableau — une ligne par variante de `Kind`

| type + identifiant complet | déclaration `TYPE_ID` | enregistré ? (mesuré) | blocs Java (`fichier:ligne`) | blocs dans le pack | règle morte + son test + consommateur qui la lirait | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `Kind::Barrel` — `minecolonies:barrel` | `src/tile_entities/barrel.rs:35` | **non** — 0 occurrence dans `src/lib.rs` ; occurrences `src/` : table `src/tile_entities/mod.rs:152`, comparaison `src/tile_entities/tick.rs:55`, valeur de test `src/hut.rs:477` | `minecolonies:barrel_block` — `TileEntityInitializer.java:21` → `ModBlocks.blockBarrel`, nom `BlockBarrel.java:42` (`barrel_block`) | **présent** : `data/minecolonies/horizon/block/barrel_block.json` (déclare déjà la propriété `variant` dont `done`, requise par la resynchronisation) | Règle : `Barrel::advance_sample` `src/tile_entities/barrel.rs:165` (+ `feed` `:185`, `harvest` `:208`), bouclée par `barrel_tick` dans `src/tile_entities/tick.rs` (appel `:119`). Test : `le_tick_du_tonneau_lit_et_reecrit_le_compound` `src/tile_entities/tick.rs:192` (et `le_tick_du_tonneau_mene_la_fermentation_au_bout` `:218`). Consommateur déjà présent : le slot applique `Outcome::Wrote` et sa resynchronisation `variant=done` (`src/loops/hut_tick.rs:320-344`, bloc `Outcome::Wrote { resync: Some(..) }` `:332-344`) — mais `rule_for` ne voit jamais ce type faute d'enregistrement. | `prêt à enregistrer` |
| `Kind::Building` — `minecolonies:colonybuilding` | `src/tile_entities/building.rs:37` | **non** — 0 occurrence dans `src/lib.rs` ; seule occurrence `src/` : table `src/tile_entities/mod.rs:153` | les 54 huttes de `ModBlocks.getHuts()` — `TileEntityInitializer.java:23` → `getHuts()` défini `ModBlocks.java:127` (54 champs entre `:127` et la fin de la méthode ; détail des identifiants ci-dessous) | **présents** : les 54 identifiants ont leur fichier dans `data/minecolonies/horizon/block/` (le répertoire en compte 86 au total) | Règle : `BuildingEntity::steps` `src/tile_entities/building.rs:243` (+ `access` `:216`). Test : `le_tick_d_un_bloc_sans_colonie_l_adopte_et_ne_rafraichit_rien` `src/tile_entities/building.rs:403`. Consommateur : **vivant par le type hutte** pour 48 blocs — `rule_for` rend `Rule::Hut` sur `hut::TYPE_ID` (`src/tile_entities/tick.rs:52`), le tick rend `Outcome::NeedsWorld`, routé par `src/wire_tick/hut.rs` (usage de `BuildingEntity` `:38`). Mort pour les 6 blocs Java absents de `hut::BLOCK_IDS` (voir § Building ci-dessous). | `couvert par le type hutte` (48/54 ; l'identifiant `minecolonies:colonybuilding` lui-même n'est jamais enregistré ni utilisé) |
| `Kind::ColonyFlag` — `minecolonies:colony_flag` | `src/tile_entities/colony_flag.rs:33` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:154` | `minecolonies:colony_banner` + `minecolonies:colony_wall_banner` — `TileEntityInitializer.java:44` → `blockColonyBanner`, `blockColonyWallBanner` ; noms `AbstractColonyFlagBanner.java:32` (`colony_banner`) et `:33` (`colony_wall_banner`) | **présents** : `colony_banner.json` et `colony_wall_banner.json` dans `data/minecolonies/horizon/block/` | Règle : `ColonyFlag::sync_from_colony` `src/tile_entities/colony_flag.rs:170` (+ `adopt` `:149`). Test : `le_cache_suit_la_colonie_meme_quand_elle_n_a_aucun_motif` `src/tile_entities/colony_flag.rs:275`. Consommateur qui la lirait : `shield_banner` (`src/jobs/guard_shield.rs:116`, lit `flag.layers()`) — mais ce consommateur n'a **aucun appelant de production** (seul son test l'appelle, `src/jobs/guard_shield.rs:205`). Enregistrer le type ne suffirait donc pas seul. | `mort en jeu` |
| `Kind::ColonySign` — `minecolonies:colonysign` | `src/tile_entities/colony_sign.rs:39` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:155` | `minecolonies:colonysign` — `TileEntityInitializer.java:46` → `blockColonySign`, nom `BlockColonySign.java:56` | **présent** : `data/minecolonies/horizon/block/colonysign.json` | Règle : `ColonySign::refresh` `src/tile_entities/colony_sign.rs:343` (cadence `due` `:59`). Test : `le_tick_adopte_le_panneau_au_dessus_et_le_nom_de_sa_colonie` `src/tile_entities/colony_sign.rs:486`. Consommateur qui la lirait : `placed` (`src/items_scrolls/colony_sign.rs:350`, appelle `ColonySign::place` `:321`, invocation interne `:352`) — mais `placed` n'a **aucun appelant de production** trouvé (recherche `colony_sign::placed` et `items_scrolls::colony_sign` sur `src/` : 0 appelant). | `mort en jeu` |
| `Kind::CompostedDirt` — `minecolonies:composteddirt` | `src/tile_entities/composted_dirt.rs:27` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:156` | `minecolonies:composted_dirt` — `TileEntityInitializer.java:37-38` → `blockCompostedDirt`, nom `BlockCompostedDirt.java:28` | **présent** : `data/minecolonies/horizon/block/composted_dirt.json` | Règle : `CompostedDirt::advance` `src/tile_entities/composted_dirt.rs:123` (+ `compost` `:108`, clés sauvées `saved_keys` `:173`). Test : `le_travail_se_fait_un_tick_sur_vingt_et_le_compteur_avance_toujours` `src/tile_entities/composted_dirt.rs:240`. Consommateur : **aucun** hors son propre fichier (seules mentions externes : commentaires/doc dans `src/blocks/ressource.rs:9`, `:166-169` et `src/jobs/kinds/bois.rs:133`). | `mort en jeu` |
| `Kind::DecorationController` — `minecolonies:decorationcontroller` | `src/tile_entities/decoration.rs:34` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:157` | `minecolonies:decorationcontroller` — `TileEntityInitializer.java:25-27` → `blockDecorationPlaceholder`, nom `BlockDecorationController.java:61` | **présent** : `data/minecolonies/horizon/block/decorationcontroller.json` | Règle : `DecorationController::corners_world` `src/tile_entities/decoration.rs:150` (+ `rotation` `:168`). Test : `la_rotation_se_calcule_une_fois_puis_se_oublie_a_la_rotation` `src/tile_entities/decoration.rs:258`. Consommateur : **aucun externe** ; seul usage croisé : ce module lit les `PositionedTags` de `plantation` (`src/tile_entities/decoration.rs:29`, `:45`, `:94`) — un consommateur *de* plantation, pas *du* contrôleur. | `mort en jeu` |
| `Kind::Enchanter` — `minecolonies:enchanter` | `src/tile_entities/enchanter.rs:21` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:158` | `minecolonies:blockhutenchanter` — `TileEntityInitializer.java:40` → `blockHutEnchanter`, `getHutName()` `BlockHutEnchanter.java:17-20` ; **aussi** dans `getHuts()` (`ModBlocks.java:164`) et `newBlockEntity` propre (`BlockHutEnchanter.java:30`) | **présent** : `data/minecolonies/horizon/block/blockhutenchanter.json` ; et ce bloc est déjà dans les 48 de `hut::BLOCK_IDS` (`src/hut.rs:42`) | Règle : `Book::tick` `src/tile_entities/enchanter.rs:82` — animation **client seulement** (en-tête du module : `TileEntityEnchanter` étend `TileEntityColonyBuilding`, le serveur est la hutte). Test : `sans_joueur_le_livre_tourne_lentement_et_se_referme` `src/tile_entities/enchanter.rs:154`. Consommateur : **aucun** (`enchanter::Book` hors de son fichier : seule la ré-exportation `src/tile_entities/mod.rs:80`). Le côté serveur du bloc est déjà couvert par le type hutte. | `couvert par le type hutte` (serveur seul ; l'animation client reste morte, et le double rattachement Java est **non mesurable** ici, voir § final) |
| `Kind::Grave` — `minecolonies:grave` | `src/tile_entities/grave.rs:34` | **non** — 0 dans `src/lib.rs` ; occurrences `src/` : table `src/tile_entities/mod.rs:159` et comparaison du slot `src/loops/hut_tick.rs:168` | `minecolonies:blockminecoloniesgrave` — `TileEntityInitializer.java:31` → `blockGrave`, nom `BlockMinecoloniesGrave.java:54` | **présent** : `data/minecolonies/horizon/block/blockminecoloniesgrave.json` | Règle : `Grave::on_colony_tick` `src/tile_entities/grave.rs:134`. Test : `le_compteur_se_decompose_une_fois_puis_supprime_le_bloc` `src/tile_entities/grave.rs:207`. Consommateur **déjà écrit** : le tick lent `tick_grave` (`src/tile_entities/slow.rs:303`, appelle `on_colony_tick` `:306`, invoqué `:500` dans `tick_slow_with`), alimenté par la collecte du slot par identifiant de type (`src/loops/hut_tick.rs:168-170`, `graves.push(...)`) — collecte qui ne peut jamais rien rendre aujourd'hui, faute de type enregistré. Note : `rule_for` rend `None` pour la tombe, donc même enregistré, c'est le tick lent (et non un tick par bloc entity) qui la ferait vivre. | `prêt à enregistrer` |
| `Kind::NamedGrave` — `minecolonies:namedgrave` | `src/tile_entities/named_grave.rs:24` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:160` | `minecolonies:blockminecoloniesnamedgrave` — `TileEntityInitializer.java:33` → `blockNamedGrave`, nom `BlockMinecoloniesNamedGrave.java:42` | **présent** : `data/minecolonies/horizon/block/blockminecoloniesnamedgrave.json` | Règle : `NamedGrave::set_lines` `src/tile_entities/named_grave.rs:75` (+ `from_compound` `:58`). Test : `les_lignes_font_un_aller_retour_dans_l_ordre` `src/tile_entities/named_grave.rs:102`. Consommateur : **aucun** — le `Handler::NamedGrave` de `src/placement/` est un homonyme (placement), pas ce struct ; aucune lecture de compound de tombe nommée hors du fichier. | `mort en jeu` |
| `Kind::PlantationField` — `minecolonies:plantationfield` | `src/tile_entities/plantation.rs:40` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:161` | `minecolonies:blockhutplantationfield` — `TileEntityInitializer.java:19` → `blockPlantationField`, nom `BlockPlantationField.java:61` | **présent** : `data/minecolonies/horizon/block/blockhutplantationfield.json` | Règle : `PositionedTags::working_positions` `src/tile_entities/plantation.rs:205` (+ aller-retour blueprint `:229`/`:257`). Test : `les_positions_de_travail_sont_absolues_distinctes_et_triees` `src/tile_entities/plantation.rs:445`. Consommateur : seul `decoration.rs` lit `PositionedTags` (`src/tile_entities/decoration.rs:94`) — aucun appelant de production du struct `Plantation` lui-même (recherche `Plantation::` hors fichier : 0). | `mort en jeu` |
| `Kind::Rack` — `minecolonies:rack` | `src/tile_entities/rack.rs:32` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:162` | `minecolonies:blockminecoloniesrack` — `TileEntityInitializer.java:29` → `blockRack`, nom `BlockMinecoloniesRack.java:71` | **présent** : `data/minecolonies/horizon/block/blockminecoloniesrack.json` | Règle : `Content::from_slots` `src/tile_entities/rack.rs:136` (+ `Rack::upgrade` `:307`, `other_chest` `:319`). Test : `une_etagere_simple_a_27_slots_et_un_cran_ajoute_neuf_slots` `src/tile_entities/rack.rs:374`. Consommateur qui la lirait : l'agrégation de contenu d'entrepôt/tombe — mais aucun chemin slot/registration ne lit une block entity de rack (recherche `Rack::` hors `rack.rs` : seul un commentaire, `src/tile_entities/warehouse.rs:90`). | `mort en jeu` |
| `Kind::Scarecrow` — `minecolonies:scarecrow` | `src/tile_entities/scarecrow.rs:27` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:163` | `minecolonies:blockhutfield` — `TileEntityInitializer.java:17` → `blockScarecrow` ; `BlockScarecrow` hérite `REGISTRY_NAME` de `AbstractBlockMinecoloniesDefault.java:44` (`blockhutfield`), rendu par `BlockScarecrow.java:68-71` | **présent** : `data/minecolonies/horizon/block/blockhutfield.json` | Règle : `FieldSize::set` `src/tile_entities/scarecrow.rs:138` (+ `from_compound` `:114`). Test : `un_epouvantail_neuf_couvre_cinq_blocs_dans_les_quatre_sens` `src/tile_entities/scarecrow.rs:189`. Consommateur : **aucun** — `FieldSize` hors fichier n'apparaît que dans la ré-exportation `src/tile_entities/mod.rs:85` (l'écran champ de `src/ui_window_09/plot.rs` recalcule les largeurs lui-même et n'importe rien de ce module). | `mort en jeu` |
| `Kind::Stash` — `minecolonies:stash` | `src/tile_entities/stash.rs:23` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:164` | `minecolonies:blockstash` — `TileEntityInitializer.java:42` → `blockStash`, `getHutName()` `BlockStash.java:43-46` ; **aussi** dans `getHuts()` (`ModBlocks.java:176`) et `newBlockEntity` propre (`BlockStash.java:49`) | **présent** : `data/minecolonies/horizon/block/blockstash.json` ; mais `blockstash` n'est **pas** dans les 48 de `hut::BLOCK_IDS` (`src/hut.rs:42`) — donc non couvert par le type hutte dans le port | Règle : `Stash::on_change` `src/tile_entities/stash.rs:122` (boucle interne via `Pickup::on_contents_changed` `:83`, appelée `:129`). Test : `un_depot_dans_une_colonie_avec_un_batiment_reclame_un_ramassage` `src/tile_entities/stash.rs:138`. Consommateur : **aucun** hors le fichier (recherche `on_contents_changed` sur `src/` : uniquement `stash.rs`). Le clic `blockstash` existant (`stash_click`, `src/blocks/mod.rs:973`) relève du chemin hutte, pas de ce type. | `mort en jeu` |
| `Kind::Warehouse` — `minecolonies:warehouse` | `src/tile_entities/warehouse.rs:32` | **non** — 0 dans `src/lib.rs` ; seule occurrence : `src/tile_entities/mod.rs:165` | `minecolonies:blockhutwarehouse` — `TileEntityInitializer.java:35` → `blockHutWareHouse`, `getHutName()` `BlockHutWareHouse.java:28-31` ; **aussi** dans `getHuts()` (`ModBlocks.java:135`) et `newBlockEntity` propre (`BlockHutWareHouse.java:35`) | **présent** : `data/minecolonies/horizon/block/blockhutwarehouse.json` ; et ce bloc est déjà dans les 48 de `hut::BLOCK_IDS` (`src/hut.rs:42`) | Règle : `Warehouse::can_supply` `src/tile_entities/warehouse.rs:148` (+ `rack_for` `:179`, `most_empty` `:192`). Test : `un_entrepot_tient_un_objet_si_assez_de_racks_en_ont` `src/tile_entities/warehouse.rs:228`. Consommateur : **aucun** — les quatre fonctions ne sont appelées que dans `warehouse.rs` (recherche `Warehouse::` hors fichier : 0 ; `rs_management` travaille sur ses propres abstractions, pas sur ce struct). Le *bâtiment* entrepôt est couvert comme hutte ; la logique d'entrepôt proprement dite ne tourne pas. | `couvert par le type hutte` (bâtiment seul ; struct morte, double rattachement **non mesurable** ici) |

### Building : les 54 blocs Java, les 48 couverts, les 6 qui manquent

`getHuts()` (`ModBlocks.java:127`) associe 54 blocs au type `colonybuilding`
(`TileEntityInitializer.java:23`). Le port couvre 48 d'entre eux par son type propre
`minecolonies:hut` (`hut::BLOCK_IDS`, `src/hut.rs:42-91` : 48 identifiants, tous présents
dans le pack). Les **6 blocs Java absents** de `BLOCK_IDS` — donc jamais `BlockEntity::Mod`,
jamais tickés, alors même que le slot sait les reconnaître — sont :
`minecolonies:blockhutcitizen`, `minecolonies:blockhuttavern` (`BlockHutTavern.java:27`),
`minecolonies:blockhutbarracks`, `minecolonies:blockhutmysticalsite`,
`minecolonies:blockpostbox`, `minecolonies:blockstash`. Conséquence mesurée : la collecte
de la taverne et des casernes du tick lent (`src/loops/hut_tick.rs:176-180`, par la chaîne
`building_type()` du compound) ne peut jamais voir ces blocs comme entités du mod, et le
test de hutte affirme explicitement que la taverne ne ticke pas (`src/hut.rs:500`,
`block: "minecolonies:blockhuttavern"`). Enregistrer `minecolonies:colonybuilding` ne
changerait rien à ce tableau, puisque tout ce qui vit déjà passe par `minecolonies:hut` ;
la décision utile est d'étendre `BLOCK_IDS` (ou non) aux 6 blocs ci-dessus — décision de
câblage, hors de cette mesure. Les 54 identifiants Java résolus (tous préfixés
`minecolonies:`, tous présents dans `data/minecolonies/horizon/block/`) : townhall,
citizen, tavern, builder, lumberjack, warehouse, stonesmeltery, stonemason, guardtower,
archery, baker, barracks, barrackstower, blacksmith, chickenherder, combatacademy,
composter, cook, cowboy, crusher, deliveryman, farmer, fisherman, library, miner, sawmill,
sifter, shepherd, smeltery, stable, swineherder, university, hospital, school, enchanter,
glassblower, dyer, fletcher, mechanic, plantation, rabbithutch, concretemixer, beekeeper,
mysticalsite, florist, postbox, stash, graveyard, netherworker, alchemist, kitchen,
gatehouse, simplequarry, mediumquarry (préfixe de bloc `blockhut` sauf `blockpostbox`,
`blockstash`, `simplequarry`, `mediumquarry` ; noms attestés par `getHutName()` de chaque
classe, ex. `BlockHutStable.java:14` = `blockhutstable`, `ModBuildings.java:58-59` = les
deux carrières). Le type hutte du port ajoute en propre `blockhutstable`, `simplequarry`,
`mediumquarry`, qui sont bien dans les 54 Java ci-dessus : les « 48 couverts » sont un
sous-ensemble strict des 54, pas un autre ensemble.

## Le danger du câblage

Le seul patron d'enregistrement présent dans le code est
`registrar.block_entity_type(hut::TYPE_ID).blocks(&hut::BLOCK_IDS).build()`
(`src/lib.rs:394-397`, suivi de `block_entity_part(...).expect(...)` `:398-399`). Le
commentaire de `src/lib.rs:349` explique déjà la politique du fichier sur ce genre
d'échec : un `expect` plutôt qu'un refus, parce qu'une déclaration refusée écarterait
aussi toutes les autres déclarations du mod. Autrement dit, câbler un type sur un
identifiant de bloc que le pack ne déclare pas n'est pas un échec local et silencieux :
c'est un risque de faire échouer l'enregistrement du mod entier. D'où la règle du ticket,
appliquée ici type par type : un type n'est « prêt à enregistrer » que si **chaque** bloc
Java associé est prouvé présent dans le pack.

- **Prouvés présents** (fichier `data/minecolonies/horizon/block/<id>.json` existant) :
  *tous* les blocs des quatorze types mesurés ci-dessus — `barrel_block`,
  `blockhutfield`, `blockhutplantationfield`, `blockminecoloniesrack`,
  `blockminecoloniesgrave`, `blockminecoloniesnamedgrave`, `composted_dirt`,
  `decorationcontroller`, `colony_banner`, `colony_wall_banner`, `colonysign`,
  `blockhutwarehouse`, `blockhutenchanter`, `blockstash`, et les 54 huttes de
  `getHuts()`. Aucun type n'est bloqué par un bloc absent du pack sur cette preuve.
  Limite honnête : la présence du fichier JSON prouve la déclaration dans le pack, pas
  qu'un appel réel à `block_entity_type(...).blocks(...)` sera accepté par le SDK au
  chargement — cet essai est interdit par le ticket (« ne rien enregistrer ») et n'a pas
  été exécuté.
- **Restant à vérifier avant câblage**, par type : (1) `Warehouse`, `Enchanter`, `Stash` —
  en Java ces trois blocs sont à la fois dans `getHuts()` (type `Building`) **et** dotés
  de leur type propre (`newBlockEntity` surchargé : `BlockHutWareHouse.java:35`,
  `BlockHutEnchanter.java:30`, `BlockStash.java:49`). Si Horizon refuse un bloc sous deux
  types, enregistrer l'un des deux casserait l'autre rattachement déjà vivant (pour
  warehouse/enchanter, déjà couverts par `hut`). (2) `Grave` : le bloc est prouvé, mais
  `rule_for` rend `None` — enregistrer sans brancher la tombe au tick lent ne ferait
  rien vivre de plus que la collecte du slot. (3) `ColonyFlag` et `ColonySign` : les
  blocs sont prouvés, mais leurs consommateurs (`shield_banner`, `placed`) n'ont aucun
  appelant de production ; enregistrer avant de les appeler ne débloque rien.

## Ce qu'un seul enregistrement rendrait vivant — classement

Ordre de ce que le prochain ticket de câblage devrait enregistrer en premier, mesuré par
« règle déjà écrite et testée + persistance déjà écrite + consommateur déjà présent » :

1. **`minecolonies:barrel`** — le seul enregistrement qui rend vivant *tout* ce qui est
   déjà écrit : règle complète et testée (`advance_sample` `barrel.rs:165`, test
   `tick.rs:192`), persistance (les trois clés relues/rewritten), dispatch déjà présent
   (`rule_for` `tick.rs:55`, `barrel_tick`), et réapplication complète dans le slot
   (compound réécrit + `container_changed` + resynchronisation `variant=done`
   `src/loops/hut_tick.rs:320-344`), le bloc du pack déclarant déjà la propriété cible
   (`data/minecolonies/horizon/block/barrel_block.json`, enum `variant` incluant `done`).
   Il ne manque littéralement que la ligne d'enregistrement.
2. **`minecolonies:grave`** — consommateur déjà écrit des deux côtés : collecte du slot
   par type (`src/loops/hut_tick.rs:168`) et tick lent de décomposition
   (`src/tile_entities/slow.rs:303`, `:500`) avec règle testée
   (`grave.rs:134`, test `:207`). Enregistrer rend la collecte réelle ; reste à décider
   si `rule_for` doit aussi apprendre la tombe pour un tick par block entity.
3. **Les 6 huttes Java manquantes de `hut::BLOCK_IDS`** (`blockhutcitizen`,
   `blockhuttavern`, `blockhutbarracks`, `blockhutmysticalsite`, `blockpostbox`,
   `blockstash`) — pas un nouvel enregistrement de type, mais l'extension du seul type
   déjà enregistré : rendrait visitables la taverne et les casernes que le tick lent
   sait déjà reconnaître (`src/loops/hut_tick.rs:176-180`). `blockstash` y est sous la
   réserve du double rattachement ci-dessous.
4. **`minecolonies:colonysign`** puis **`minecolonies:colony_flag`** — règles et tests
   écrits, consommateurs écrits mais orphelins (`placed` `items_scrolls/colony_sign.rs:350`,
   `shield_banner` `jobs/guard_shield.rs:116`, aucun appelant de production pour les
   deux). L'enregistrement doit suivre le câblage de l'appelant, pas le précéder.
5. **`minecolonies:rack` / `minecolonies:warehouse`** — contenu et logique d'approvisionnement
   écrits et testés (`rack.rs:136`, `warehouse.rs:148`), mais aucun consommateur ne lit
   une block entity de rack ; l'enregistrement seul ne débloque rien sans le chemin
   d'entrepôt qui lirait ces compounds.
6. **`minecolonies:composted_dirt`, `minecolonies:plantationfield`, `minecolonies:scarecrow`,
   `minecolonies:decorationcontroller`, `minecolonies:namedgrave`** — règles, persistance
   et tests écrits, **aucun consommateur** : enregistrer rendrait un compound sauvegardé
   là où il n'y en a pas, sans lecteur. À câbler quand un consommateur (fermier, schéma,
   UI champ) apparaîtra.
7. **`minecolonies:enchanter`, `minecolonies:stash`, `minecolonies:warehouse` (type propre)**
   — en dernier et sous réserve : leurs blocs sont déjà (warehouse, enchanter) ou
   pourraient être (stash) couverts par le type hutte, et le double rattachement Java
   n'a pas pu être tranché dans Horizon (voir § final). L'animation client de l'enchanter
   (`enchanter.rs:82`) est la seule pièce proprement morte de ce groupe.

## Ce qui n'a pas pu être mesuré

- **Le double rattachement d'un même bloc sous deux types.** En Java,
  `blockhutwarehouse`, `blockhutenchanter` et `blockstash` figurent dans `getHuts()`
  (`ModBlocks.java:135`, `:164`, `:176`) **et** déclarent leur propre type
  (`BlockHutWareHouse.java:35`, `BlockHutEnchanter.java:30`, `BlockStash.java:49` —
  `newBlockEntity` surchargé). Le port couvre déjà les deux premiers via le type hutte.
  Savoir si `block_entity_type(...).blocks(...)` dans Horizon accepte un bloc déjà
  déclaré sous un autre type exigerait un essai d'enregistrement — interdit par ce
  ticket. En conséquence, `Warehouse`, `Enchanter` et `Stash` ne sont **pas** déclarés
  « prêts à enregistrer » malgré des blocs prouvés présents.
- **L'acceptation réelle des identifiants par le SDK à l'exécution.** « Présent dans le
  pack » ci-dessus = fichier `data/minecolonies/horizon/block/<id>.json` existant
  (86 fichiers). Qu'un tel fichier suffise à faire accepter l'identifiant par
  `block_entity_type(...).blocks(&[...]).build()` (`src/lib.rs:394`) sans refus ni
  `expect` (`src/lib.rs:399`) n'a pas été exécuté. Aucun des quatorze types n'a donc été
  testé en conditions réelles d'enregistrement ; seuls Barrel et Grave sont « prêts »
  au sens du patron déjà en place pour la hutte.
- **Les identifiants Java résolus par héritage ou constantes indirectes** ont tous été
  résolus (épouvantail par `AbstractBlockMinecoloniesDefault.java:44`, taverne
  `BlockHutTavern.java:27`, stable `BlockHutStable.java:14`, carrières
  `ModBuildings.java:58-59`) : aucun identifiant introuvable. En revanche, pour les 54
  huttes, la preuve de présence repose sur l'énumération ci-dessus croisée avec les
  86 fichiers du répertoire du pack, non sur une relecture unitaire des 54
  `getHutName()` — les quatre cas non littéraux sont cités, les cinquante autres suivent
  le patron `blockhut<slug>` vérifié sur les classes lues.
- **`Kind::Building` n'a pas de blocs « propres » au-delà des huttes** : son association
  Java est exactement `getHuts()` (`TileEntityInitializer.java:23`). Le verdict
  « couvert par le type hutte » vaut pour 48 blocs sur 54 ; les 6 restants sont listés
  dans la section Building et ne sont mesurés ni morts ni vivants — ils sont absents du
  seul type enregistré.
