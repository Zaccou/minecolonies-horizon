# Audit de fidélité de `src/building` contre le Java

Agent : relecture de fidélité, dossier `src/building` uniquement (`src/jobs/**` non touché).
Aucune compilation lancée : la machine a gelé deux fois sur deux builds simultanés, l'orchestrateur
compile. Toutes les corrections ci-dessous sont donc relues à la main, pas validées par `cargo`.

Source Java : `workspace/minecolonies-src/src/main/java/com/minecolonies/` (MineColonies 1.20.1).

## 1. Méthode

Pour chaque règle : j'ai ouvert le commentaire `fichier.java:ligne` du Rust, puis le Java à cette
ligne, **re-dérivé la règle depuis le Java** (borne, ordre, refus nommé, constante, cas vide,
valeur de retour), puis comparé au Rust. Une divergence n'est corrigée que si une ligne Java la
contredit ; une attente de test fausse au regard du Java est corrigée dans le test, avec la ligne
citée.

Deux vérifications mécaniques complètent la lecture :

- **table des modules** : extraction par script des 157 `ModuleProducer` de
  `core/colony/buildings/modules/BuildingModules.java` et des 279 `addBuildingModuleProducer` de
  `apiimp/initializer/ModBuildingsInitializer.java`, puis comparaison aux tables `CATALOGUE` et
  `ATTACHED` de `behaviour/modules.rs`. Résultat : **0 différence**, ordre compris (157 clés dans
  l'ordre de déclaration, 54 lignes, 279 attaches).
- **citations** : extraction par grep de tous les `fichier.java:ligne` du dossier, résolution du
  fichier dans l'arbre Java, contrôle de la borne, puis lecture de la ligne pointée (voir §2).

## 2. Mesure des citations (script, pas à l'œil)

| Mesure | Avant | Après |
| --- | ---: | ---: |
| références `fichier.java:ligne` | 231 | **293** |
| dont fichier introuvable dans le Java | 1 | 0 |
| dont ligne hors bornes du fichier | 1 | 0 |
| fichiers Java distincts cités | 42 | **52** |
| citations distinctes (fichier, ligne) | 143 | 175 |

Le contrôle de borne ne suffit pas : une ligne peut exister et pointer sur **une autre
instruction**. J'ai donc lu la ligne pointée de chaque citation du domaine audité. Avant l'audit,
**36 références sur 231 (22 citations distinctes) désignaient une autre instruction** — soit 15,6 %.
Chacune est corrigée, avec la bonne ligne :

| Citation fausse | Devient | Ce qu'il y avait réellement à la ligne |
| --- | --- | --- |
| `BlockHutBarracksTower.java:88-92` ×1 | `BuildingBarracksTower.java:88-92` | le fichier `BlockHutBarracksTower` fait 42 lignes ; `canDeconstruct` est dans `workerbuildings/BuildingBarracksTower.java:89` |
| `AbstractSchematicProvider.java:64` ×4 | `:52` | `:64` = `private String path = ""` ; le niveau initial 0 est `:52` (`private int buildingLevel = 0`) |
| `AbstractBuilding.java:845-849` ×3 | `:833-836` | refus de ramassage d'une hutte imbriquée (`if (hasParent())`) |
| `AbstractBuilding.java:850-853` ×1 | `:839-843` | écriture des tags `colony` / `otherLevel` sur le bloc |
| `AbstractBuilding.java:851` ×1 | `:839` | `new ItemStack(world.getBlockState(...).getBlock(), 1)` |
| `AbstractBuilding.java:852` ×1 | `:842` | `putInt(TAG_OTHER_LEVEL, …)` |
| `AbstractBuilding.java:855-859` ×2 | `:849-852` | `WARNING_BUILDING_PICKUP_PLAYER_INVENTORY_FULL` |
| `AbstractBuilding.java:349-355` ×1 | `:340-343` | relecture de `customName` |
| `AbstractBuilding.java:473-486` ×1 | `:474-485` | bornes de hauteur du monde |
| `AbstractBuilding.java:975-990` ×1 | `:979-991` | `calculatePrestige` |
| `AbstractBuilding.java:262-272` ×1 | `api/colony/modules/IModuleContainer.java:91-130` | `getFirstModuleOccurance` est une méthode par défaut d'`IModuleContainer`, pas d'`AbstractBuilding` |
| `CitizenManager.java:120-155` ×2 | `:424-459` | `calculateMaxCitizens` |
| `CitizenManager.java:133-140` ×5 | `:433-438` | la branche `bed && WorkAtHomeBuildingModule` |
| `CitizenManager.java:145-148` ×2 | `:442-450` | la branche `HiringMode.LOCKED` |
| `BuildingEntry.java:204-220` ×2 | `:216-233` | le constructeur qui enregistre la clé (`public final String key` est à `:229`) |
| `ModBuildings.java:63` ×1 | `:37` | `:63` = `GATE_HOUSE_ID` ; l'identifiant de la mairie est `TOWNHALL_ID` à `:37` |
| `ConstructionTapeHelper.java:66-70` ×1 et `:66-110` ×1 | `:192-202` | `removeConstructionTape` (les `:66-110` sont `placeConstructionTape`) |
| `RegisteredStructureManager.java:564` ×1 | `:769` | l'insertion dans la map est dans `addBuilding` |
| `RegisteredStructureManager.java:573` ×1 | `:767-787` | `addBuilding` (map + mairie + entrepôt + site mystique) |
| `RegisteredStructureManager.java:571` ×1 | `:573` | `upgradeBuildingLevelToSchematicData` |
| `RegisteredStructureManager.java:606` ×1 | `:600` | `onProviderAddedToColony` |
| `RegisteredStructureManager.java:611` ×1 | `:602` | `setMaxChunk` |
| `RegisteredStructureManager.java:734-745` ×1 | `:847-856` | `onBuildingUpgradeComplete` |
| `RegisteredStructureManager.java:736-741` ×1 | `:851` | `calculateMaxCitizens()` dans ce même méthode |
| `BlockPosUtil.java:219-226` ×1 | `:88-94` | `:219` est `writeToListNBT` (une liste) ; l'écriture d'un compound est à `:88` |

Cinq références **abrégées** (`:571`, `:611`, `:729-748`, `:219-226`, `:128` après un
`fichier.java:NNN` complet) échappent au grep par construction ; je les ai relues et corrigées
aussi. Le chiffre de 36 est donc un **minorant**.

Le même script, relancé sur le dossier avec ce rapport, compte 441 références (dont 148 dans ce
rapport), 439 dans les bornes : la seule « hors bornes » est la citation de l'ancienne erreur
`BlockHutBarracksTower.java:88-92` dans le tableau ci-dessus, conservée volontairement pour montrer
ce qui était faux.

Restent 3 références que je n'ai pas pu trancher et que je laisse telles quelles, signalées en §6.

## 3. Tableau des règles vérifiées

Verdicts : **fidèle** / **divergent-corrigé** (le Rust a été corrigé) / **absent** (rien dans le
Rust) / **partiel** (une partie seulement, avec la raison).

| # | Règle | Rust | Java | Verdict |
| ---: | --- | --- | --- | --- |
| 1 | 157 `ModuleProducer`, clés et ordre | `behaviour/modules.rs:150-308` | `BuildingModules.java:43-634` | fidèle (script : 157/157, ordre identique) |
| 2 | 54 entries, 279 modules attachés, ordre d'attache | `behaviour/modules.rs:324-379` | `ModBuildingsInitializer.java:29-689` | fidèle (script : 0 différence) |
| 3 | rôle de chaque module (worker / résident / donnée / vue) | `Role`, `behaviour/modules.rs:55-67` | hiérarchie des 43 classes de `modules/` + 8 producteurs à fabrique `null` | fidèle (59 / 2 / 88 / 8) |
| 4 | `at_home` = descend de `WorkAtHomeBuildingModule` | `Module::at_home` | `WorkAtHomeBuildingModule.java:23`, `GuardBuildingModule.java:31`, `StableCavalryBuildingModule.java:16` | fidèle (archery et knight_training + 12 modules de garde : 5 caserne, 4 tour, 2 maison de garde, 1 cavalerie) |
| 5 | plafond d'un module = `sizeLimit` | `capacity_at` → `jobs::employ` | `WorkerBuildingModule.java:60`, `:229-232` | fidèle (4 formes : 1, 2, niveau, 2×niveau) |
| 6 | **une tête à tout niveau** pour `knight_tower_work` | `jobs` + `seats` | `BuildingModules.java:570-578` `(b) -> 1` | fidèle |
| 7 | **plafond partagé** des modules de garde et des deux métiers de la mine | `seats` | `GuardBuildingModule.java:77-80`, `MinerBuildingModule.java:29-32`, `AbstractBuilding.java:637-645` | **divergent-corrigé** (C2) |
| 8 | le stable repasse en comptage local | `seats` (via `staff_pool`) | `StableCavalryBuildingModule.java:34-37` | **divergent-corrigé** (C2) |
| 8b | la taverne tient **4** chambres, pas son niveau | `resident_capacity` | `TavernLivingBuildingModule.java:15-18`, `LivingBuildingModule.java:103-106` | **divergent-corrigé** (C12) |
| 9 | `druid_tower_work` déclaré, attaché à personne | `CATALOGUE` + test | `BuildingModules.java:573` et aucune attache | fidèle |
| 10 | mairie : un seul module | `ATTACHED` | `ModBuildingsInitializer.java:392` | fidèle |
| 11 | plafond de niveau par type | `behaviour::max_level` | `AbstractBuilding.java:1154`, `BuildingGateHouse.java:34`, `DefaultBuildingInstance.java:37-39`, `PostBox.java:63`, `Stash.java:54` | **divergent-corrigé** (C1 : taverne 3, carrières 1) |
| 12 | rayon de claim par niveau + 5 overrides | `claim_radius`, `claim_radius_with_towers` | `AbstractBuilding.java:654-667`, `BuildingTownHall.java:182-201`, `BuildingGuardTower.java:52-65`, `BuildingGateHouse.java:75-83`, `BuildingBarracks.java:162-183`, `BuildingBarracksTower.java:95-97` | fidèle |
| 13 | claim = carrés de chunks + boîte du schéma | `pose::Write::ClaimChunks` | `AbstractBuilding.java:307-313`, `ChunkDataHelper.java:152-162` | **divergent-corrigé** (C9) |
| 14 | `claim_box` = `getChunkAlignedBB` = couverture des gardes | `behaviour::claim_box` | `BlockPosUtil.java:591-600`, `RegisteredStructureManager.java:701` | **divergent-corrigé** (C10, doc seulement) |
| 15 | ordre de `addNewBuilding` | `pose` (7 écritures) | `RegisteredStructureManager.java:563-620` | partiel : l'étape 8 (`calculateMaxCitizens`, `:612`) est laissée à l'appelant, dit dans le doc |
| 16 | ordre de `destroy` / `onDestroyed` / enfants | `casse` | `AbstractBuilding.java:400-433`, `:407-414` | fidèle |
| 17 | ordre de `removeBuilding` | `casse::plan` | `RegisteredStructureManager.java:623-681` | fidèle |
| 18 | `requestUpgrade` : recherche → BUILD → UPGRADE → refus | `amelioration::check` | `AbstractBuilding.java:786-814` | fidèle |
| 19 | porte de recherche : 2 questions, dans cet ordre | `Refusal::ResearchLocked` / `ResearchBelow` | `AbstractBuilding.java:788-798` | fidèle |
| 20 | plafond de montée = celui du type | `check_upgrade` | `AbstractBuilding.java:807` | **divergent-corrigé** (C3) |
| 21 | « ne pas dépasser le parent » = plafond **du parent** | `check_upgrade` | `AbstractBuilding.java:807` | **divergent-corrigé** (C4) |
| 22 | un parent qui ne tient plus = pas de parent | `check_upgrade` | `:801`, `:807`, `AbstractSchematicProvider.java:309-311` | **divergent-corrigé** (C5) |
| 23 | un nid non construit attend son parent | `Refusal::ParentNotBuilt` | `AbstractBuilding.java:803-805` | partiel : Java refuse par le `else` (`WARNING_NO_UPGRADE`) ; le port nomme la condition |
| 24 | `isBuilt` absent d'une sauvegarde | `from_compound` | `AbstractBuilding.java:332-339` | **divergent-corrigé** (C6) |
| 25 | `customName` et `prestige` sauvegardés | `to/from_compound` | `AbstractBuilding.java:340-347`, `:382-383` | **divergent-corrigé** (C7, champs ajoutés) |
| 26 | modules sauvés en **un compound indexé par clé** | `to/from_compound` | `AbstractBuilding.java:385-393`, `:349-361` | fidèle (le `level` par module est un ajout du port, dit sur place) |
| 27 | tags `type`, `location`, `level`, `parent`, `deconstructed` | `instance.rs` constantes | `NbtTagConstants.java:140`, `:145`, `:150`, `:155`, `:713` | fidèle |
| 28 | blocs des huttes, 5 exceptions | `casse::hut_block` | `BlockHutCitizen.java:21-24`, `BlockPostBox.java:29-33`, `BlockStash.java:43-46`, `SimpleQuarry.java:21-24`, `MediumQuarry.java:21-24`, `AbstractColonyBlock.java:136` | fidèle |
| 29 | tags du ramassage : `colony` et `otherLevel` | `casse::KEY_COLONY` / `KEY_LEVEL` | `AbstractBuilding.java:841-842`, `NbtTagConstants.java:61`, `:77` | **divergent-corrigé** (C8 : `colonyID` → `colony`) |
| 30 | ramassage refusé si la hutte est imbriquée | `Refusal::NestedPickup` | `AbstractBuilding.java:833-836` | fidèle |
| 31 | inventaire plein | `Refusal::InventoryFull` jamais levé | `AbstractBuilding.java:849-852` | absent (MANQUANT §2 : pas de lien item↔place libre) |
| 32 | `canBeGathered` faux pour 3 types | `casse::be_gathered` | `BuildingTownHall.java:203-206`, `BuildingWareHouse.java:183-186`, `PostBox.java:77-81` | fidèle |
| 33 | `canDeconstruct` faux pour la tour de caserne | `casse::can_deconstruct` | `AbstractBuilding.java:523-527`, `BuildingBarracksTower.java:88-92` | fidèle |
| 34 | anneau du chantier : ±1 en x/z, −5/+1 en y | `casse::Tape::around` | `ConstructionTapeHelper.java:194`, `:201-202` | fidèle |
| 35 | recensement : branche `bed` + travail-à-domicile | `amelioration::census` | `CitizenManager.java:433-438` | fidèle (une tête par bâtiment, MANQUANT §4) |
| 36 | recensement : branche `living` | `census` | `CitizenManager.java:439-450` | fidèle |
| 37 | recensement : niveau 0 = rien | `census` | `CitizenManager.java:431` | fidèle |
| 38 | embauche : déjà là / plein / nul | `Building::hire` | `WorkerBuildingModule.java:98-118`, `AbstractAssignedCitizenModule.java:54-73` | partiel : `Occupied` recouvre les trois, un seul siège par enregistrement |
| 39 | renvoi : `onRemoval` libère métier, requêtes, lit | `Building::fire` | `AbstractAssignedCitizenModule.java:41-52`, `WorkerBuildingModule.java:217-226`, `WorkAtHomeBuildingModule.java:78-81` | absent (MANQUANT §11) |
| 40 | embauche automatique au tick | — | `WorkerBuildingModule.java:163-175`, `GuardBuildingModule.java:83-140` | absent (pas de tick dans ce module) |
| 41 | une seule taverne | `pose` | `BlockHutTavern.java:50-64` | fidèle |
| 42 | une seule mairie | `requirements::check_placement` | `BlockHutTownHall.java:219-234` | fidèle |
| 43 | hutte dans sa propre boîte, 1 bloc de marge | `Footprint::contains` | `AbstractSchematicProvider.java:505-521` | fidèle |
| 44 | nid : parent existant, jamais soi, jamais un parent qui a déjà un parent | `check_parent` | `AbstractSchematicProvider.java:309-321` | fidèle |
| 45 | refus nommés du modèle | `building::Refusal`, `behaviour::Refusal` | un `WARNING_*` ou un `return` silencieux chacun | fidèle, sauf les trois règles propres au port, déjà marquées comme telles |
| 46 | `setBuildingLevel` garde le plafond **du type** | `Building::set_level` | `AbstractSchematicProvider.java:480-485` | **gardé** (K1) |
| 47 | ordre du refus : plafond du type avant la branche BUILD | `amelioration::check` | `AbstractBuilding.java:803` vs `:807` | **gardé** (K2) |

## 4. Divergences corrigées — avant / après

### C1 — `max_level` : quatre types avaient le mauvais plafond

Le port ne connaissait que trois exceptions (gatehouse 3, postbox 1, stash 0). Java en a **six** :
`DefaultBuildingInstance` prend son plafond en constructeur, et l'initialiseur lui passe 3 pour la
taverne et 1 pour les deux carrières.

- Java : `DefaultBuildingInstance.java:37-39` (`return maxBuildingLevel;`), construit avec `3` à
  `ModBuildingsInitializer.java:521` (taverne), `1` à `:631` (carrière simple) et `:638` (carrière
  moyenne) ; plus `BuildingGateHouse.java:34` (`MAX_LEVEL = 3`), `PostBox.java:63-68`, `Stash.java:54`.
- Avant : `Kind::GateHouse => 3, Kind::Postbox => 1, Kind::Stash => 0, _ => 5`.
- Après :

```rust
match kind {
    Kind::GateHouse | Kind::Tavern => 3,
    Kind::Postbox | Kind::SimpleQuarry | Kind::MediumQuarry => 1,
    Kind::Stash => 0,
    _ => crate::building::MAX_BUILDING_LEVEL,
}
```

Conséquence : une taverne ne monte plus à 5, une carrière ne monte plus du tout au-delà de 1 (elle
est posée à 1 par `DefaultBuildingInstance`), et `casse::restored_level` clampe correctement les
trois. Test `behaviour::mod.rs::the_level_ceiling_is_five_except_for_six_kinds` corrigé (l'ancien
nom disait « three kinds » et l'ancienne attente listait trois types : elle était fausse au regard
du Java, c'est l'attente qui change, pas l'implémentation).

### C2 — `seats` : les modules de garde et la mine partagent un seul plafond

`GuardBuildingModule.isFull` et `MinerBuildingModule.isFull` ne comparent pas la liste du module
mais **tous les citoyens du bâtiment** :

```java
// GuardBuildingModule.java:77-80
public boolean isFull() { return building.getAllAssignedCitizen().size() >= getModuleMax(); }
```

- Java : `GuardBuildingModule.java:77-80`, `MinerBuildingModule.java:29-32`,
  `AbstractBuilding.java:637-645` (`getAllAssignedCitizen`), et l'exception
  `StableCavalryBuildingModule.java:34-37` qui repasse au comptage local.
- Avant : `seats` sommait les plafonds → tour de caserne niveau 3 = **15** places, tour de garde
  = 4, maison de garde = 4, mine = 2. Tous faux.
- Après : `seats` additionne les modules non partagés et ne prend qu'**un seul** plafond pour les
  modules partagés, en lisant `crate::colony_buildings::staff_pool` (déjà écrit et audité par un
  autre agent) au lieu d'écrire une deuxième table. Résultat : caserne = niveau (3 à 3), tour de
  garde = 1, maison de garde = 2, mine = 1, **stable = niveau + 1** (cavalerie + palefrenier).

Tests corrigés : `a_school_offers_three_seats_at_level_one_and_a_residence_one` attendait
`seats(Miner, 2) == 2` et `seats(BarracksTower, 3) == 15` — deux attentes fausses (le commentaire
« one head each » venait de la lecture par module, pas du total). L'école reste à 3 (professeur et
élèves ne partagent rien), la résidence et la taverne inchangées.

### C3 — `check_upgrade` : le plafond est celui du type, pas 5

- Java : `AbstractBuilding.java:807` — `getBuildingLevel() < getMaxBuildingLevel()`, et
  `getMaxBuildingLevel()` est surchargé par type.
- Avant : `if building.level() >= MAX_BUILDING_LEVEL { AlreadyMaxLevel }` → une taverne à 3, une
  carrière à 1 ou une maison de garde à 3 pouvaient encore « monter ».
- Après : `>= super::behaviour::max_level(building.kind())`.

### C4 — « ne pas dépasser le parent » : `parent.getMaxBuildingLevel()`

- Java : `AbstractBuilding.java:807` — `parentBuilding.getBuildingLevel() >= parentBuilding.getMaxBuildingLevel()`.
- Avant : `parent.level() < MAX_BUILDING_LEVEL` (5 en dur) → un parent dont le plafond est 3 ou 0
  bloquait son enfant pour toujours.
- Après : `parent.level() < super::behaviour::max_level(parent.kind())`. Test
  `an_upgrade_waits_for_its_parent_and_stops_at_the_kinds_ceiling` étendu (taverne 3, carrière 1,
  parent stash à 0 qui libère son enfant).

### C5 — un parent qui ne tient plus est **absent**, pas un refus

- Java : `RegisteredStructureManager.getBuilding(getParent())` rend `null` et les deux conditions
  testent `parentBuilding == null || …` (`AbstractBuilding.java:801`, `:803`, `:807`) ; de plus
  `getParent()` transforme un lien invalide en `BlockPos.ZERO`
  (`AbstractSchematicProvider.java:309-311`).
- Avant : `Err(Refusal::ParentMissing)` → une hutte dont la caserne a été détruite ne pouvait plus
  jamais monter.
- Après : on saute le test du parent (`return Ok(())`) et on continue. `ParentMissing` reste, mais
  seulement là où Java refuse vraiment : au **placement** (`check_parent`).

### C6 — `isBuilt` absent : construit **seulement si** le niveau est > 0

- Java :

```java
if (compound.contains(TAG_IS_BUILT)) { isBuilt = compound.getBoolean(TAG_IS_BUILT); }
else if (getBuildingLevel() > 0) { isBuilt = true; }
```

  (`AbstractBuilding.java:332-339`)
- Avant : `unwrap_or(true)` → une hutte de niveau 0 sans le tag se relisait « construite » (étage
  `Built` au lieu de `Unbuilt`).
- Après : `unwrap_or(building.level > 0)`. Test complété par les deux cas.

### C7 — `customName` et `prestige` n'étaient pas sauvegardés

- Java : écrits sans condition (`AbstractBuilding.java:382-383`) et relus (`:340-347`), clés
  `customName` (`NbtTagConstants.java:76`) et `prestige` (`:105`).
- Avant : absents du record ; un aller-retour perdait le nom donné par le joueur et le prestige.
- Après : deux champs (`custom_name: String`, `prestige: i32`), deux accesseurs, écriture et
  lecture, test d'aller-retour. Le prestige n'est **jamais calculé** ici : il faut
  `SchemAnalyzerUtil` (MANQUANT §3). Le nom ne se propage pas aux ordres de travaux
  (`AbstractBuilding.java:747-764`), qui sont au module `colony`.

### C8 — la clé du tag de colonie au ramassage était fausse

- Java : `compoundNBT.putInt(TAG_COLONY_ID, …)` avec
  `TAG_COLONY_ID = "colony"` (`NbtTagConstants.java:61`), à `AbstractBuilding.java:841`.
- Avant : `KEY_COLONY = "colonyID"` → une hutte ramassée puis relue par le vrai tag ne retrouvait
  pas sa colonie.
- Après : `"colony"`.

### C9 — l'écriture de claim portait la mauvaise boîte

- Java : `claimBuildingChunks(colony, add, center, range, corners)` (`ChunkDataHelper.java:152-162`) :
  les chunks du carré de rayon `range` **et** la boîte des coins du schéma. La boîte
  `getChunkAlignedBB` (3D, `y` aligné) n'est utilisée que pour la **couverture des gardes**
  (`RegisteredStructureManager.java:701`, `:715`).
- Avant : `ClaimChunks { plot: claim_box(at, radius) }` → une boîte de 16×16×16 autour de la hutte,
  qui n'est pas ce que Java réclame.
- Après : `plot: plan.site.footprint` (les coins du schéma, ce que l'appelant a fourni). Test
  renommé `the_claim_is_a_chunk_radius_and_the_box_the_schematic_covers` et corrigé.

### C10 — `claim_box` documentait une règle qui n'existe pas

La fonction est fidèle (`getChunkAlignedBB`), c'est son commentaire qui mentait : il l'appelait
« la boîte qu'un bâtiment réclame ». Doc réécrite : c'est la boîte de couverture des gardes ; le
claim d'une hutte est un carré de chunks plus la boîte du schéma. Aucun changement de code.

### C11 — 36 citations fausses (voir §2)

### C12 — la taverne tient quatre chambres, pas son niveau

`TavernLivingBuildingModule` hérite de `LivingBuildingModule` **et surcharge** `getModuleMax` :

```java
// TavernLivingBuildingModule.java:15-18
public int getModuleMax() { return building.getBuildingLevel() > 0 ? 4 : 0; }
```

- Java : `TavernLivingBuildingModule.java:15-18` (la valeur), `LivingBuildingModule.java:103-106`
  (le niveau, pour la résidence), `CitizenManager.java:441-448` (le recensement la lit).
- Avant : `Role::Resident => level` pour les deux, et la doc affirmait explicitement « le même
  nombre pour la résidence et pour les chambres de la taverne, parce que le module de la taverne est
  une sous-classe » — la sous-classe surcharge, précisément.
- Après : `capacity_at` délègue à `resident_capacity(key, level)` (`tavern_living` → 4, sinon le
  niveau). Conséquences : `seats(Tavern, n) == 4`, et le recensement d'une taverne de niveau 2 passe
  de 2 à 4 citoyens. Deux tests corrigés (ils étaient faux au regard du Java) :
  `the_residence_and_the_tavern_hold_residents_and_nobody_else_does` et
  `a_hut_nobody_built_houses_nobody`.

C'est la seule `getModuleMax` surchargée que le port n'avait pas vue : il n'y en a que cinq
(`QuarryModule` 1, `LivingBuildingModule` niveau, `WorkerBuildingModule` `sizeLimit`,
`CourierAssignmentModule` 2 × niveau, `TavernLivingBuildingModule` 4).

### C13 — `behaviour/MANQUANT.md` remis à jour
- §1 disait que `behaviour` n'était pas déclaré dans `mod.rs` : c'est faux depuis que
  `pub mod behaviour;` existe (ligne 41). Section marquée **résolu**, avec la dépendance ajoutée
  (`colony_buildings`).
- §4 citait `CitizenManager.java:133-140` et affirmait qu'une caserne compte « 5 × niveau » :
  c'est précisément l'erreur corrigée en C2 (une caserne de niveau 3 tient 3 gardes).
- §2, §5, §9 : lignes corrigées.
- §11 ajouté : ce qu'une embauche et un renvoi ne font pas.

## 5. Divergences gardées, et pourquoi

### K1 — `Building::set_level` garde le 5 constant, pas le plafond du type

Java : `AbstractSchematicProvider.java:480-485` — `if (level > getMaxBuildingLevel()) return;`.
Le vrai garde est donc par type. Le port garde `MAX_BUILDING_LEVEL`, et fait respecter le plafond du
type au **point d'entrée de la montée** (`check_upgrade`, C3), pas au stockage.

Raison : `set_level` et `complete` sont appelés depuis **plus de soixante endroits** hors de ce
dossier (`founding/placement.rs:67`, `manager_04/`, `manager_05/registry.rs`, `persistence/`,
`colony_buildings/rules.rs`, …). Appliquer le plafond du type au stockage casserait au moins les
fixtures qui posent un stash ou une carrière à un niveau non nul, et surtout `from_compound` : Java
relit le niveau **sans garde** (`:191`), donc une sauvegarde éditée d'une taverne à 5 doit rester
lisible — passer par un setter gardé la ramènerait à 0. Il faudrait une seconde voie d'écriture
pour la lecture, ce qui est un chantier de plus que cet audit. Le refus nommé existe et il est
correct là où un joueur peut le déclencher.

### K2 — une hutte de niveau 0 avec un plafond de 0 (le stash) est refusée, Java demande un BUILD

Java évalue la branche `getBuildingLevel() == 0` **avant** tout test de plafond
(`AbstractBuilding.java:803`), donc `requestUpgrade` demande un ordre BUILD pour un stash
(`getMaxBuildingLevel() == 0`, `Stash.java:54`). Le port répond `AtKindMaxLevel { level: 0, max: 0 }`.

Raison : l'ordre serait sans effet — `setBuildingLevel` refuse ensuite tout niveau > 0
(`AbstractSchematicProvider.java:482-485`), donc le stash resterait à 0 après le chantier. Nommer le
refus est plus utile qu'un ordre qui ne peut pas aboutir. C'est la seule divergence d'ordre que j'ai
trouvée entre `check` et `requestUpgrade`.

### K3 — le potentiel du recensement est plancher à 0

Java : `potentialMax += module.getModuleMax() - b.getAllAssignedCitizen().size()`
(`CitizenManager.java:437`), sans plancher. Le port fait `.max(0)`. Avec un seul travailleur par
enregistrement, `heads` ne dépasse jamais la capacité des quatre formes de `sizeLimit` : les deux
calculs ne peuvent pas différer. Documenté sur `census`.

### K4 — un module répond 0 à un niveau 0

Java répondrait `1` pour un `(b) -> 1` même à niveau 0 (rien n'interdit de *demander*), et c'est
`canAssignCitizens` (`IBuilding.java:464-467`) qui empêche l'embauche. Le port répond `Some(0)`,
parce qu'un appelant qui poserait la question plus tôt ne doit pas se voir offrir un siège. Déjà
documenté et testé.

### K5 — un travailleur par bâtiment

Java compte par module (`IAssignsCitizen.getModuleMax`, `:36-46`). Le record n'a qu'un champ
`worker`. C'est la limite du modèle, documentée dans `instance.rs`, `MANQUANT.md` §4 et §11 ;
`seats` donne le vrai total, `worker` ne donne qu'une présence. Ne pas confondre les deux.

### K6 — le nom `ParentNotBuilt`

Pour une hutte de niveau 0 dont le nid n'est pas construit, Java tombe dans le `else` et affiche
`WARNING_NO_UPGRADE` (`AbstractBuilding.java:811-814`) : il ne dit pas *pourquoi*. Le port nomme la
condition (`:803-805`, le côté refus). Le nom est plus précis que Java, il ne contredit aucune ligne.

### K7 — les trois règles propres au port

`ColonyLevelTooLow` (aucune porte de niveau de colonie dans Java), `ModuleAboveBuilding` et
`LevelBelowModule` (les modules de Java n'ont pas de niveau). Déjà marquées « règle de ce port »
dans le code ; je n'y ai pas touché.

### K8 — la clé `parent` n'est pas écrite quand il n'y a pas de parent

Java l'écrit toujours, avec trois zéros (`AbstractSchematicProvider.java:184`). Les deux formes se
relisent à l'identique des deux côtés (zéro = pas de parent,
`AbstractSchematicProvider.java:303-306`), et le test d'aller-retour documente le choix. Laissé.

## 6. Ce que je n'ai pas pu vérifier

1. **Aucune compilation.** Toutes les corrections sont relues, aucune n'a été compilée : c'est la
   règle de la mission. Les points sensibles à surveiller au premier build : le nouveau champ
   `custom_name`/`prestige` (constructeurs littéraux dans `instance.rs` uniquement), la dépendance
   `crate::colony_buildings::{ModuleKey, staff_pool, StaffPool}` dans `behaviour/modules.rs`, et
   `super::behaviour::max_level` depuis `requirements.rs`.
2. **`getMaxBuildingLevel` de `DefaultBuildingInstance` à l'exécution** : j'ai lu le constructeur et
   les quatre appels de l'initialiseur (`:247`, `:521`, `:631`, `:638`). Je n'ai pas vérifié qu'un
   pack de données ne remplace pas la valeur (le `todo` de la classe parle d'un futur cache).
3. **Trois citations que je laisse sans certitude** : `AbstractBuilding.java:952-966` (l'annulation
   des requêtes d'outil : la boucle est à `:957-965`, la plage englobe la bonne instruction),
   `AbstractBuilding.java:940-951` (début de `onUpgradeComplete`, la méthode va jusqu'à `:976`) et
   `RegisteredStructureManager.java:713-726` (`guardBuildingChangedAt`, lu en partie). Elles sont
   dans les bornes et pointent le bon voisinage, mais je ne les ai pas recoupées ligne à ligne.
4. **Le sens exact de `getModules()`** pour l'ordre du recensement (`IModuleContainer.java:91-130`) :
   j'ai lu la boucle `for (final T module : getModules())` et l'ajout en fin de liste
   (`AbstractBuilding.java:218`), mais pas l'implémentation de `getModules()` dans toutes les
   sous-classes.
5. **`Stable.java`/`BuildingStable.java`** : le plafond de la cavalerie est `ICommonBuilding::getBuildingLevel`
  (`BuildingModules.java:565-567`) ; je n'ai pas vérifié qu'aucune surcharge de `getModuleMax`
  n'existe dans la classe du stable.
6. **Le module `colony_buildings`** (autre agent) : je ne l'ai pas audité, seulement lu pour savoir
   où vivait déjà la règle du pool d'embauche. Voir §7.

## 7. Notes hors dossier (à traiter par l'orchestrateur)

1. **Le même modèle existe deux fois.** `src/building/behaviour/modules.rs` (table des modules et
   `seats`) et `src/colony_buildings/` (catalogue, `capacity`, `Hut::seats`, `staff_pool`) portent la
   même matière. L'audit de `colony_buildings` (`src/colony_buildings/RAPPORT_AUDIT.md`) a déjà
   corrigé le pool d'embauche de son côté ; j'ai raccordé `seats` à `staff_pool` plutôt que d'écrire
   une troisième table, mais **les deux modules restent à fusionner** — décision d'architecture, pas
   de fidélité.
2. **Bug de fidélité dans l'autre module** : `src/colony_buildings/catalog.rs:123` donne
   `GateHouse: 5`. Java dit **3** (`BuildingGateHouse.java:34`, `MAX_LEVEL = 3`). Le test du même
   fichier (`:353-355`) liste d'ailleurs les types « pas 5 » sans la maison de garde. À corriger là-bas.
3. **`src/jobs/employment.rs` est cohérent avec le Java, mesuré.** J'ai extrait par script les 58
   lignes de la table et les 157 producteurs de `BuildingModules.java`, puis comparé : compétence
   primaire, secondaire et drapeau de pluie — **0 écart** sur les 55 lignes à constructeur
   `WorkerBuildingModule`-like, et les 3 lignes sans compétence sont bien `QuarryModule` /
   `CourierAssignmentModule`. Les deux compétences des gardes ne sont pas dans le constructeur mais
   dans le `GuardType` (`ModGuardTypesInitializer.java:25-70`) : knight et huscarl
   (Adaptability, Stamina), ranger et marksman (Agility, Adaptability), druid (Mana, Focus),
   cavalry (Adaptability, Stamina) — les six concordent. Les plafonds y sont **par module**, ce qui
   est juste : le total du bâtiment est l'affaire de `seats`, pas de la table des embauches. Rien à y
   changer de mon côté.
