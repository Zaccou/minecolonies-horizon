# MANQUANT — `src/ai_work_09/plantation_specific`

Ce que ce dossier ne peut pas écrire avec ce qu'il a, **pourquoi**, et ce qu'il fait à la
place. Chaque entrée dit la ligne Java concernée et l'étage du port qui la remplace.

Contrairement à `crate::ai_work_09` (trois buts d'IA qui *décident*), ce dossier ne
**agit** pas du tout : il répond une action et une position. Les manques sont donc peu
nombreux, et les trois premiers ne sont pas des manques de l'API mais des sources.

---

## 1. Les sources vanilla 1.20.1 ne sont pas dans le dépôt

Six règles que ces modules **appellent** vivent dans Minecraft, pas dans MineColonies, et
ce dépôt ne contient aucune source de Minecraft. Elles sont donc portées **sans citation
`fichier:ligne` possible**, et le code dit à chaque fois d'où vient le nombre.

| Ce que le Java appelle | Où le Java l'appelle | Valeur portée | Ce que le port cite |
| --- | --- | ---: | --- |
| `BambooStalkBlock.MAX_HEIGHT` | `BambooPlantModule.java:35` | `16` | la ligne qui l'appelle, `world.rs`/`crops/bamboo.rs` |
| `GrowingPlantHeadBlock.MAX_AGE` | `KelpPlantModule.java:41`, `TwistingVinesPlantModule.java:35`, `WeepingVinesPlantModule.java:35` | `25` | idem |
| `SeaPickleBlock.MAX_PICKLES` | `SeapicklePlantModule.java:81`, `:92` | `4` | idem |
| `CocoaBlock` mûr (`isRandomlyTicking` faux) | `CocoaPlantModule.java:83` | âge `2` | idem |
| `CactusBlock.canSurvive` (tag `minecraft:sand`) | **nulle part** : ni le module ni `EntityAIWorkPlanter.handlePlantingAction` (`:301-327`) ne la consulte | le tag est déclaré (`crops::cactus::SOIL_TAG`) | `vanilla:` dans `Refusal::java` |
| `MultifaceBlock.canAttachTo` (`isFaceSturdy`) | `VinePlantModule.java:55-59` | réduit à « plein et non fluide » | voir §2 |

**Ce qu'il faudrait** : une copie des sources 1.20.1 (ou d'un décompilé) dans le dépôt,
comme `minecolonies-src` l'est pour le mod. Sans elle, ces six valeurs restent des
constantes **assermentées mais non citées**, et le rapport le dit plutôt que de fabriquer
une ligne.

**Conséquence mesurable** : si `MAX_HEIGHT` de 1.20.1 n'est pas 16, le test
`crops::bamboo::tests::the_column_is_measured_up_to_sixteen` passera quand même — il teste
le port contre lui-même. C'est la seule catégorie de test de ce dossier qui ne peut pas
trancher contre sa source.

---

## 2. Ce que le port simplifie alors que l'API sait le dire

L'API a ces trois requêtes ; ce dossier ne les appelle pas **par choix** (il ne dépend pas
de `mod_api`, comme `crate::ai_work_09`), et la simplification est signalée dans le code.

| Requête de l'API | Fichier de l'API | Ce que le port met à la place | Ce que ça perd |
| --- | --- | --- | --- |
| `level_block_face_sturdy(level, pos, face, support)` | `crates/horizon-mod-vocab/src/host/levels.rs:463` | `BlockState::is_sturdy_support`, « ni air ni fluide » (`world.rs`) | une dalle, une clôture, une liane voisine : Java dit non, le port dit oui. Les cinq faces de `VinePlantModule.java:55-59` peuvent donc être posées de trop |
| `max_stack_size(item)` | `host/items.rs:12` | `ItemId::max_stack_size`, constant `64` | un item non empilable par 64 demanderait `ceil(n/4)` faux. Les treize items de culture de cette tranche sont tous à 64 |
| `level_block_state` / `level_block_property` / `level_fluid_state` | `host/levels.rs:304`, `:331`, `:627` | `FieldWorld`, rempli par l'appelant | rien pour la décision : c'est exactement ce que ces trois requêtes rendent. Le pont est à écrire une fois, côté raccordement |

Le pont en question, pour mémoire : `FieldWorld::set(pos, BlockState)` reçoit
`level_block` + `level_block_property("age")` + `level_block_property("pickles")` +
`level_block_property("facing")` + `level_fluid_state` ; les cinq faces de la vigne
demandent `level_block_face_sturdy` et non `is_sturdy_support`.

---

## 3. Ce que `FieldWorld` ne peut pas représenter

- **Un chunk déchargé.** `FieldWorld::at` rend de l'air pour une position inconnue, et
  `level_block_state` rend `None` pour la même position dans un chunk déchargé. La
  différence compte : `BlockPlantationField.setPlacedBy` avertit quand un blueprint n'a
  aucune position valide (`:207-213`), et un champ dont les positions sont dans un chunk
  déchargé n'est pas un champ vide. Le port n'a pas d'état « pas chargé ».
- **Les trois aires de vanilla.** `BlockState.isAir()` est vrai pour `AIR`, `CAVE_AIR` et
  `VOID_AIR` ; `BlockId::is_air` ne reconnaît que `minecraft:air`. Toutes les règles qui
  testent « de l'air » en dépendent — `isValidPlantingBlock` (`UpwardsGrowingPlantModule.
  java:113-116`), `isValidHarvestBlock` (`BoneMealedPlantModule.java:101-104`),
  `isValidBonemealLocation` (`:113-116`), `getPositionToWalkTo` (`:225-226`) — et une
  `CAVE_AIR` posée dans `FieldWorld` serait lue comme un obstacle, donc `CLEAR`. En jeu une
  position de champ marquée est de l'air normal, d'où l'absence de traitement ; un pont qui
  lit un blueprint en grotte doit ramener `CAVE_AIR` sur `AIR` avant de remplir le monde.
- **Une forme dynamique.** `level_block_face_sturdy` lit les formes des entités de bloc
  (`levels.rs:455-465`) ; `is_sturdy_support` ne lit rien. Même conséquence que §2.
- **Un bloc qui n'existe pas dans le vocabulaire.** `BlockId` ne porte que des
  `&'static str` : un bloc moddé inconnu du port ne peut pas entrer dans `FieldWorld`. Pour
  la sélection c'est ce qu'on veut (`Refusal::NoModuleForBlock`), pour la lecture du monde
  c'est une limite.

---

## 4. Ce que l'API a, que ce dossier n'appelle pas — et qui l'appelle

Aucun de ces points n'est un manque : c'est la frontière du dossier, et chaque ligne dit
quel module possède la règle.

| Besoin | Où c'est porté |
| --- | --- |
| poser un bloc (`world.setBlockAndUpdate`, `EntityAIWorkPlanter.java:317`) | `level_set_block` (`host/levels.rs:902`), appelé par le hook du planteur ; le port rend `FieldWork`, le planteur l'exécute |
| casser un bloc (`mineBlock`, `:371`) | `level_destroy_block` (`host/levels.rs:943`), même chemin |
| appliquer le bonemeal (`:352`) | le port rend `PlantAction::Bonemeal` et la position ; l'écriture reste dehors |
| demander un item (`checkIfRequestForItemExistOrCreateAsync`, `:403`) | `crate::requests` ; le port rend `plants_to_request()` = `ceil(pile/4)` |
| la liste d'items que le module exige pour opérer (`getRequiredItemsForOperation`, `BoneMealedPlantModule.java:175-178`, `UpwardsGrowingPlantModule.java:216-220`) | pas portée : c'est la demande qui la construit (`crate::requests`). Le port rend `valid_bonemeal()` pour l'action `BONEMEAL` et `item()` pour les autres, ce qui suffit à la composer |
| vérifier une recherche (`getRequiredResearchEffect`, `:87-91`) | `crate::research` ; le port rend l'identifiant de l'effet |
| marcher vers une position (`getPositionToWalkTo`, `:223-229`) | `crate::entity_pathfinding` ; le port rend la position |
| lire les positions de travail du champ (`PlantationField.getWorkingPositions`) | l'appelant les passe à `next_working_position` / `valid_working_positions` |

---

## 5. Deux refus que le port ajoute et que Java ne peut pas rendre

Ce ne sont pas des manques d'API, mais ils doivent être comptés avec eux parce qu'ils
changent ce qui se passe (`PLANTATION_SPECIFIC.md` §4 les détaille) :

- `Refusal::SoilNotSand` — le cactus. Java pose, vanilla casse, l'item est perdu
  (`EntityAIWorkPlanter.java:318-322`).
- `Refusal::NoJungleLog` — le cacao. `CocoaPlantModule.java:62` rend un état sans face,
  Java le pose.
