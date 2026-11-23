# Ce que ce module ne peut pas encore porter

Trois manques, chacun avec ce qu'il coûterait de combler. Aucun n'est contourné par du
code fictif : ce qui n'existe pas est nommé ici et laisse une marque dans le code (une
précondition vanilla, une constante hors sources, un compte non porté).

## 1. Les règles de survie de vanilla (support de la culture)

Les treize modules de `modules/specific/` ne testent **jamais** le support de ce qu'ils
posent. `EntityAIWorkPlanter.handlePlantingAction` (`:301-327`) calcule un `BlockState` et
appelle `setBlockAndUpdate` (`:317`) ; si le bloc ne tient pas, c'est vanilla qui le casse
au tick suivant, et l'item est perdu.

| Ce que vanilla exige | Où la règle vit | Cultures |
| --- | --- | --- |
| le tag `minecraft:sand` sous le cactus | `CactusBlock.canSurvive` | cactus |
| un tronc à une face horizontale | `CocoaBlock.canSurvive` | cacao |
| de l'eau (ou de la glace givrée) à côté de la base | `SugarCaneBlock.canSurvive` | canne à sucre |
| un bloc plein à l'arrière pour une liane | `VineBlock.canSurvive` / `isAcceptableNeighbour` | vigne |
| un bloc plein au-dessus pour une culture descendante | `GrowingPlantHeadBlock` | baie lumineuse, vigne pleureuse |
| un sol du tag `minecraft:bamboo_plantable_on` | `BambooStalkBlock` | bambou |
| un sol du tag `minecraft:nylium` (ou dirt, etc.) | `NyliumBlock` / `FungusBlock` | écarlate, biscornue |
| de l'eau au-dessus pour l'herbe marine et la pickle | `SeagrassBlock`, `SeaPickleBlock` | herbe marine, pickle, vareg |

Les sources fournies ne contiennent **aucune** de ces classes vanilla : elles vivent dans
le jar du jeu (`net.minecraft.world.level.block`), pas dans `minecolonies-src`. Ce qui est
porté l'est comme précondition assumée du port :

- `SpecificModule::precondition` (`ai_work_09`) refuse le cactus hors du sable
  (`Refusal::SoilNotSand`) et le cacao sans tronc (`Refusal::NoJungleLog`) — les deux
  seules cultures pour lesquelles `ai_work_09` a écrit la vérification ;
- [`crate::plantation_specific::Cause::Soil`] et
  [`crate::plantation_specific::Cause::Support`] sont les deux raisons correspondantes ;
- les six autres supports ne sont **pas** vérifiés, et une plantation de canne loin de
  l'eau est donc plantée puis cassée, exactement comme en Java.

Pour combler : extraire du jar de ressources les tags (`data/minecraft/tags/blocks/`) et
écrire un prédicat `can_survive(state, below, around) -> bool` par famille de bloc, puis
l'appeler avant `plant`. C'est du contenu de jeu, pas du code MineColonies.

## 2. Le butin récolté (rendement)

Java n'écrit nulle part combien un champ produit. La récolte casse le bloc et laisse
`Block.dropResources` faire (`EntityAIWorkPlanter.java:371`), donc le compte vient de la
table de butin vanilla de chaque bloc, avec sa fortune, ses conditions de silktouch et son
`random`. Ce dépôt ne contient pas ces tables.

Ce que le port sait, et qui est dans [`crate::plantation_specific::field::required_item`] :

- l'item qu'un champ plante et récolte (`getItem()`) ;
- le compte qu'il **demande** pour se réensemencer (`getPlantsToRequest`, un quart de
  pile : 16 pour les treize) ;
- le nombre de blocs qu'il traite par action (`getActionLimit`).

Pour combler : les tables de butin sont des JSON d'assets, à traiter comme du contenu
(copier verbatim, vérifier par `diff`) et non comme une règle ; il faudrait aussi porter le
tirage, donc un `Draw` par récolte — c'est le même objet que `Scripted` de `ai_work_09`,
déjà injectable.

## 3. Les constantes vanilla de hauteur

Quatre cultures lisent un plafond qui n'est pas dans les sources MineColonies :

| Constante du port | Valeur | Lue par |
| --- | ---: | --- |
| `BAMBOO_MAX_HEIGHT` | 16 | `BambooPlantModule.java:35` (`BambooStalkBlock.MAX_HEIGHT`) |
| `HEAD_MAX_AGE` | 25 | `KelpPlantModule.java:38`, `TwistingVinesPlantModule.java:36`, `WeepingVinesPlantModule.java:45` (`GrowingPlantHeadBlock.MAX_AGE`) |
| `MAX_PICKLES` | 4 | `SeapicklePlantModule.java:82` (`SeaPickleBlock.MAX_PICKLES`) |
| `COCOA_RIPE_AGE` | 2 | `CocoaPlantModule.java:77-86` (`isRandomlyTicking` est faux au dernier âge) |

Les valeurs sont celles de Minecraft 1.20.1, versions que MineColonies 1.20.1 cible. Le
Java les lit dans la classe du bloc ; les citer « fichier.java:ligne » demanderait le
source vanilla.

Pour combler : ajouter les trois classes de bloc vanilla au corpus de référence, ou lire
les valeurs dans un rapport de `javap` sur le jar — puis remplacer les constantes par des
citations.

## 4. Le temps de pousse, qui n'existe pas dans ces fichiers

Le brief demande de porter « le temps de pousse ». Il n'y en a aucun : les treize fichiers
ne portent ni compteur, ni `tick`, ni probabilité de croissance. La pousse est
entièrement vanilla :

- colonnes (canne, cactus, bambou, vareg, vignes) : `randomTick` du bloc, un bloc de
  hauteur par tick réussi ;
- champs bonemealés (herbe marine, pickle, écarlate, biscornue) : `BoneMealItem`, appliqué
  par `applyBonemeal` (`AbstractPlantationModule.java:137-143`) ;
- vigne : propagation aléatoire de `VineBlock` ;
- cacao : `randomTick` de `CocoaBlock` jusqu'à l'âge 2.

Le seul nombre de croissance écrit par les modules est le **seuil de récolte**
(`getMinimumPlantLength`) et le **plafond de colonne** (`getMaximumPlantLength`), tous deux
dans [`crate::plantation_specific::Growth`]. Un « temps de pousse » affichable dans une
fenêtre est donc une mesure du jeu (le tick vanilla), pas une donnée du mod.
