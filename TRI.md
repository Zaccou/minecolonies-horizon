# TRI — les 86 blocs de MineColonies, contenu ou code ?

Source unique : `src/main/java/com/minecolonies/apiimp/initializer/ModBlocksInitializer.java`
(`init(IForgeRegistry<Block>)`, lignes 58-152). C'est le seul endroit où le mod enregistre un bloc :
**86 appels à `registerBlock(registry)`**, `blockLargeQuarry` étant commenté (ligne 151) alors qu'il
garde son `blockstate`, sa texture et son entrée `ModBuildings`.

Contrôle de recoupement : `assets/minecolonies/blockstates/` contient **95 fichiers**, dont **9 orphelins**
qui ne correspondent à aucun bloc enregistré (`caliper`, `compost`, `cotton`, `supplycamp`,
`supplychest`, `sceptergold`, `scepterpermission`, `sceptersteel`, `largequarry`) — les huit premiers
sont des objets ou du legacy, `largequarry` est le bloc désenregistré. **95 − 9 = 86.**

## Ce que veut dire chaque verdict

- **contenu pur** — le bloc se reproduit avec un template vanilla + ses états + son modèle + sa
  texture + son butin. Aucune ligne de Rust n'est nécessaire : ni block entity, ni tick propre, ni
  rendu custom, ni logique de colonie.
- **à code** — il manque quelque chose que le schéma de contenu de l'API 0.2 ne porte pas : un block
  entity, une tile entity tickée, un `getRenderShape`, une forme/état recalculé au voisinage, une
  interaction, une émission de fluide, ou la logique de colonie du mod.

## Comptes

| verdict | blocs | part |
|---|---|---|
| **contenu pur** | **2** | **2,3 %** |
| à code | 84 | 97,7 % |
| total enregistré | 86 | 100 % |

Les 84 « à code » se regroupent en cinq causes, et **une seule cause couvre 56 blocs** :

| cause | blocs | détail |
|---|---|---|
| block entity de colonie (hut, quarry, postbox, stash, field, scarecrow) | 56 | 50 `blockhut*` + `simplequarry` + `mediumquarry` + `blockpostbox` + `blockstash` + `blockhutplantationfield` + `blockhutfield` ; tous passent par `AbstractColonyBlock` → `TileEntityColonyBuilding`, `ITickableBlockMinecolonies`, `IBuilderUndestroyable`, `IAnchorBlock` |
| block entity simple (inventaire, tombe, drapeau, panneau, décor) | 9 | `blockminecoloniesrack`, `barrel_block`, `blockminecoloniesgrave`, `blockminecoloniesnamedgrave`, `colony_banner`, `colony_wall_banner`, `colonysign`, `composted_dirt`, `decorationcontroller` |
| classe de bloc inventée (aucun template vanilla) | 17 | 15 cultures (`MinecoloniesCropBlock`, `age` 0-6) + `floodedfarmland` (eau posée) + `blockconstructiontape` (falling + 4 connexions) |
| porte à double bloc | 2 | `gate_iron`, `gate_wood` (`DoorBlock` + `LiquidBlockContainer` + ouverture propre) |
| **contenu pur** | 2 | `blockwaypoint`, `farmland` |

> **Une exception à ce tableau, datée du 15/11/2026.** `blockhutbuilder` (ligne 19) est **fait dans la
> tranche** : `src/` lui donne un block entity de mod, une déclaration de conteneur et son menu, et
> `right_click_block` répond au clic. Ce n'est **pas** `TileEntityColonyBuilding` : ni colonie, ni
> niveau, ni blueprint, ni ouvrier — la tranche montre le contrat observable (le bloc se pose, garde
> ses données, s'ouvre, et on embauche un citoyen par commande), pas la logique de colonie. Les 55
> autres blocs de la ligne « block entity de colonie » restent à code.

## Pourquoi il n'y a presque rien à porter

1. **Le mod n'a pas de blocs décoratifs.** Tout ce qu'il enregistre est fonctionnel : une hut est une
   ancre de blueprint, un rack est un inventaire, une tombe garde son butin, un drapeau connaît sa
   colonie. Le décor de MineColonies vit dans **Domum Ornamentum** (déjà porté, 53 blocs), pas ici.
2. **Un seul template vanilla a suffi pour deux blocs.** `blockwaypoint` est un `Block` nu
   (`Properties.of()` + `noCollission()`), `farmland` est un `FarmBlock` vanilla avec sa propre
   texture. Horizon implémente déjà `Class::Farmland` (`crates/horizon-world/src/level/classes.rs`,
   `farmland_random_tick`), donc le template fait le travail.
3. **Les cultures sont le vrai mur.** `MinecoloniesCropBlock` déclare `age` **0 à 6**, soit 7 états.
   Aucune culture vanilla n'a 7 âges (`wheat`/`carrots`/`potatoes` en ont 8, `beetroots`/`nether_wart`
   4, `pitcher_crop` 5, `sweet_berry_bush` 4) : un template `minecraft:wheat` ajouterait un huitième
   état atteignable par le tick vanilla et changerait la hauteur de la plante. Il faut une classe.

## Le tri, bloc par bloc

Les états sont ceux que le Java déclare (`createBlockStateDefinition`) et que le `blockstate`
confirme ; les variantes comptées sont celles du fichier `assets/minecolonies/blockstates/<id>.json`.

| # | id `minecolonies:` | classe Java | états (propriétés) | verdict | raison |
|---|---|---|---|---|---|
| 1 | `blockwaypoint` | `BlockWaypoint` | aucun | **contenu pur** | cube sans collision, aucun code |
| 2 | `farmland` | `MinecoloniesFarmland` | `moisture` 0-7 | **contenu pur** | bloc farmland vanilla, rien de plus |
| 3 | `barrel_block` | `BlockBarrel` | `facing` ×4, `variant` 8 valeurs 0perc→done (32 variantes) | **à code** | block entity, usage clic droit |
| 4 | `colony_banner` | `BlockColonyFlagBanner` | `rotation` 0-15 | **à code** | block entity, drapeau de colonie |
| 5 | `colony_wall_banner` | `BlockColonyFlagWallBanner` | `facing` north/east/south/west | **à code** | block entity, drapeau de colonie |
| 6 | `colonysign` | `BlockColonySign` | `connected` false/true | **à code** | block entity, rendu custom |
| 7 | `composted_dirt` | `BlockCompostedDirt` | aucun (bloc plein) | **à code** | block entity tickée, pousse |
| 8 | `blockconstructiontape` | `BlockConstructionTape` | `facing` ×4, `north/east/south/west`, `corner`, `waterlogged` | **à code** | falling block + 4 connexions |
| 9 | `decorationcontroller` | `BlockDecorationController` | `facing` ×6, `mirror` false/true, `waterlogged` | **à code** | block entity, rendu custom, waterlogged |
| 10 | `gate_iron` | `BlockGate` | DoorBlock + `waterlogged` | **à code** | porte double, fluide, ouverture |
| 11 | `gate_wood` | `BlockGate` | DoorBlock + `waterlogged` | **à code** | porte double, fluide, ouverture |
| 12 | `blockhutalchemist` | `BlockHutAlchemist` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 13 | `blockhutarchery` | `BlockHutArchery` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 14 | `blockhutbaker` | `BlockHutBaker` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 15 | `blockhutbarracks` | `BlockHutBarracks` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 16 | `blockhutbarrackstower` | `BlockHutBarracksTower` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 17 | `blockhutbeekeeper` | `BlockHutBeekeeper` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 18 | `blockhutblacksmith` | `BlockHutBlacksmith` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 19 | `blockhutbuilder` | `BlockHutBuilder` | `facing` north/east/south/west | **à code, fait dans la tranche** | block entity de colonie, tickée |
| 20 | `blockhutchickenherder` | `BlockHutChickenHerder` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 21 | `blockhutcitizen` | `BlockHutCitizen` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 22 | `blockhutcombatacademy` | `BlockHutCombatAcademy` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 23 | `blockhutcomposter` | `BlockHutComposter` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 24 | `blockhutconcretemixer` | `BlockHutConcreteMixer` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 25 | `blockhutcook` | `BlockHutCook` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 26 | `blockhutcowboy` | `BlockHutCowboy` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 27 | `blockhutcrusher` | `BlockHutCrusher` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 28 | `blockhutdeliveryman` | `BlockHutDeliveryman` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 29 | `blockhutdyer` | `BlockHutDyer` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 30 | `blockhutenchanter` | `BlockHutEnchanter` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 31 | `blockhutfarmer` | `BlockHutFarmer` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 32 | `blockhutfisherman` | `BlockHutFisherman` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 33 | `blockhutfletcher` | `BlockHutFletcher` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 34 | `blockhutflorist` | `BlockHutFlorist` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 35 | `blockhutgatehouse` | `BlockHutGateHouse` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 36 | `blockhutglassblower` | `BlockHutGlassblower` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 37 | `blockhutgraveyard` | `BlockHutGraveyard` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 38 | `blockhutguardtower` | `BlockHutGuardTower` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 39 | `blockhuthospital` | `BlockHutHospital` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 40 | `blockhutkitchen` | `BlockHutKitchen` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 41 | `blockhutlibrary` | `BlockHutLibrary` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 42 | `blockhutlumberjack` | `BlockHutLumberjack` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 43 | `blockhutmechanic` | `BlockHutMechanic` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 44 | `blockhutminer` | `BlockHutMiner` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 45 | `blockhutmysticalsite` | `BlockHutMysticalSite` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 46 | `blockhutnetherworker` | `BlockHutNetherWorker` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 47 | `blockhutplantation` | `BlockHutPlantation` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 48 | `blockhutrabbithutch` | `BlockHutRabbitHutch` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 49 | `blockhutsawmill` | `BlockHutSawmill` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 50 | `blockhutschool` | `BlockHutSchool` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 51 | `blockhutshepherd` | `BlockHutShepherd` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 52 | `blockhutsifter` | `BlockHutSifter` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 53 | `blockhutsmeltery` | `BlockHutSmeltery` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 54 | `blockhutstable` | `BlockHutStable` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 55 | `blockhutstonesmeltery` | `BlockHutStoneSmeltery` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 56 | `blockhutstonemason` | `BlockHutStonemason` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 57 | `blockhutswineherder` | `BlockHutSwineHerder` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 58 | `blockhuttavern` | `BlockHutTavern` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 59 | `blockhuttownhall` | `BlockHutTownHall` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 60 | `blockhutuniversity` | `BlockHutUniversity` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 61 | `blockhutwarehouse` | `BlockHutWareHouse` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 62 | `blockminecoloniesgrave` | `BlockMinecoloniesGrave` | `facing` ×4, `variant` default/decayed (8 variantes) | **à code** | block entity, butin de tombe |
| 63 | `blockminecoloniesnamedgrave` | `BlockMinecoloniesNamedGrave` | `facing` ×4 | **à code** | block entity, nom en NBT |
| 64 | `blockminecoloniesrack` | `BlockMinecoloniesRack` | `facing` ×4, `variant` 5 valeurs (20 variantes) | **à code** | block entity d'inventaire |
| 65 | `blockhutplantationfield` | `BlockPlantationField` | `facing` ×4, `mirror` false/true | **à code** | block entity, interaction, miroir |
| 66 | `blockpostbox` | `BlockPostBox` | `facing` north/east/south/west | **à code** | block entity tickée, inventaire |
| 67 | `blockhutfield` | `BlockScarecrow` | `facing` ×4, `half` lower/upper, `lantern` false/true | **à code** | block entity, double bloc, rendu |
| 68 | `blockstash` | `BlockStash` | `facing` north/east/south/west | **à code** | block entity tickée, inventaire |
| 69 | `mediumquarry` | `MediumQuarry` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
| 70 | `bell_pepper` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 71 | `butternut_squash` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 72 | `cabbage` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 73 | `chickpea` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 74 | `corn` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 75 | `durum` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 76 | `eggplant` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 77 | `garlic` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 78 | `mint` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 79 | `nether_pepper` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 80 | `onion` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 81 | `peas` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 82 | `rice` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 83 | `soybean` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 84 | `tomato` | `MinecoloniesCropBlock` | `age` 0-6 (7 variantes) | **à code** | 7 âges, récolte à la houe |
| 85 | `floodedfarmland` | `MinecoloniesFarmland` | `moisture` 0-7 (+`waterlogged` toujours vrai) | **à code** | eau posée, forme 13/16 |
| 86 | `simplequarry` | `SimpleQuarry` | `facing` north/east/south/west | **à code** | block entity de colonie, tickée |
