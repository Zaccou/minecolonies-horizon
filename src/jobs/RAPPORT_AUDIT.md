# `src/jobs` — relecture de fidélité contre le Java

Ce que je n'ai pas fait : porter quoi que ce soit de neuf. Ce que j'ai fait : relire chaque
règle de `src/jobs` contre la ligne Java qu'elle cite, re-dériver la règle depuis le Java **avant**
de relire le Rust, et corriger les endroits où une ligne Java dit autre chose.

Périmètre : `src/jobs/{mod,job,employment,experience,tool,nbt}.rs` et `src/jobs/kinds/*.rs`.
Rien n'a été écrit hors de `src/jobs`. Aucune compilation lancée (consigne) et aucun test réécrit
pour faire passer une implémentation : les **deux** attentes de test que j'ai changées étaient
**fausses au regard du Java** (la capacité d'une tour de garde, `quality(6)`), et la ligne qui les
contredit est citée à chaque fois.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le commentaire `fichier.java:ligne` du Rust **puis** le Java à cette ligne ;
2. re-dériver la règle depuis le Java — borne, ordre de parcours, refus nommé, constante, cas
   vide, valeur de retour — sans regarder le Rust ;
3. comparer, et corriger seulement là où une ligne Java contredit ;
4. quand un test portait l'attente fausse, corriger **le test** et citer la ligne.

Trois contrôles mécaniques, par script (`/tmp/audit/{cit,values,consts,shared,service}.py`), pour
que la vérification ne soit pas « à l'œil » :

| script | ce qu'il fait | résultat |
| --- | --- | --- |
| `cit.py` | toutes les références `X.java:ligne[-ligne]` du dossier, résolues contre l'arbre Java | **1 016** références, **163** fichiers distincts, **0** fichier inexistant, **0** ligne au-delà de la fin du fichier |
| `values.py` | pour chaque `constant("NOM", valeur, …)` et `xp(valeur, "NOM", …)` littéral, la déclaration de `NOM` dans le fichier cité | 48 lignes à valeur littérale, **13** noms non déclarés (tous des noms d'état ou des noms du port, voir §5) |
| `shared.py` / `service.py` | les 47 constantes partagées et les ~60 citations du service, imprimées depuis le Java | **1** fausse ligne (`Constants.java:30`), corrigée |

Avant l'audit, le même `cit.py` donnait 964 références, **17** fichiers inexistants (16 fois
`EntityAIWorkStableMaster.java` — une casse fausse — et un `x.java` de test) et **3** plages
au-delà de la fin du fichier.

Où sont ces 1 016 références, et combien de tests chaque fichier porte :

| fichier | références | tests |
| --- | ---: | ---: |
| `kinds/militaire.rs` | 190 | 13 |
| `kinds/ferme.rs` | 145 | 10 |
| `kinds/service.rs` | 139 | 12 |
| `kinds/artisanat.rs` | 118 | 9 |
| `kinds/mine.rs` | 112 | 9 |
| `kinds/mod.rs` | 106 | 27 |
| `kinds/bois.rs` | 70 | 7 |
| `employment.rs` | 34 | 11 |
| `tool.rs` | 31 | 5 |
| `nbt.rs` (nouveau) | 26 | 9 |
| `job.rs` | 24 | 5 |
| `experience.rs` | 18 | 11 |
| `mod.rs` | 3 | 0 |
| **total** | **1 016** | **128** |

Une note sur ce que la machine ne peut pas trancher : un nom peut exister à la ligne citée et la
valeur être fausse. C'est pourquoi `values.py` compare **la valeur** déclarée, et pourquoi la
lecture manuelle des 49 lignes de `kinds/` est restée nécessaire pour les durées, les seuils de
vidage et les formules.

**Bilan des citations, après correction : 1 016 références, 0 morte** (aucun fichier inexistant,
aucune ligne au-delà de la fin du fichier) — contre 17 fichiers inexistants et 3 plages hors
fichier avant. Les 13 « noms non déclarés » que `values.py` signale encore ne sont pas des erreurs
de ligne, ils tombent en trois familles :

- **des noms d'état** dont la ligne citée porte bien le littéral : `HERDER_TRAIN`,
  `HERDER_READY_FOR_COMBAT`, `HERDER_GATHER_MOUNTS`, `COWBOY_MILK`, `COWBOY_STEW`,
  `SHEPHERD_SHEAR`, `CHECK_SHOT_DELAY`, `TRAININGS_DELAY`, `CONCRETE_MIXER_PLACING`,
  `CONCRETE_MIXER_HARVESTING`, `DECIDE_DELAY` (§5, ligne 7) ;
- **un nom déclaré dans une classe parente** : `BASE_XP_GAIN` du cuisinier, dont la ligne citée
  (`EntityAIWorkCook.java:244`) est le *grant* et la déclaration est
  `AbstractEntityAIUsesFurnace.java:55` ;
- **un littéral composé** : `MAX_ENCHANTMENT_TICKS = 60 * 5` (`EntityAIWorkEnchanter.java:78`),
  que la regex de `values.py` ne sait pas évaluer — la valeur 300 est juste, vérifiée à la main.

Deux grants portent aussi une expression comme nom (`addXpToSkill(Intelligence, 10)` et
`addXpToSkill(Intelligence, 50 * (1 + TEACHING))`) : Java ne leur donne aucun nom de constante, et
c'est l'expression qui dit *quand* et *combien*.

---

## 2. Le tableau

`#` numérote pour être cité ; « Rust » est le symbole d'ici ; « Java » la ligne qui tranche.

| # | Rust | Java | verdict |
| --- | --- | --- | --- |
| 1 | `Job::ALL` = 50 variantes | `ModJobs.java:13-65` (51 ids) + `ModJobsInitializer.java:28-332` (51 entrées) | fidèle — `cookassistant` n'est pas une variante, 50 classes |
| 2 | `Job::path` | `ModJobs.java:14-62` | fidèle — 50 chemins, un seul jeu |
| 3 | `Job::display` | `lang/manual_en_us.json:2272-2318`, `:2792` (chef) | fidèle — 49 lignes, pas de clé pour `placeholder` |
| 4 | `Job::translation_key` | `JobEntry.java:129` | fidèle |
| 5 | `Job::from_path("cookassistant") == None` | `ModJobsInitializer.java:298-302` (`JobChef::new`) | **divergent-corrigé** → `from_saved_path` / `from_saved_key` |
| 6 | `Job::tools()` — 21 métiers, 29 sans | `checkForToolOrWeapon` par IA (`EntityAIWorkFarmer:256`, `:295` du bûcheron, `EntityAIWorkNether:248-252`, …) | fidèle — 21 listes vérifiées une à une |
| 7 | `experience::xp_needed_for_next_level` | `ExperienceUtils.java:68-77` | fidèle — `max(1, 1 + 5·L + 0.005·L³)`, 5 paliers recalculés |
| 8 | `experience::gain` (boucle, pas de plafond interne) | `CitizenSkillHandler.java:196-210` | fidèle ; le **motif** du refus `inf` était faux, doc corrigée (§3.3) |
| 9 | `experience::skill_cap` | `CitizenSkillHandler.java:184-193` | fidèle — deux branches, `(n+1)·10` et 99 |
| 10 | `experience::lose` | `CitizenSkillHandler.java:220-240` | **absent → ajouté** (§3.4) |
| 11 | `MAX_CITIZEN_LEVEL = 99` | `CitizenConstants.java:181` | fidèle |
| 12 | `tool::TOOL_LEVEL_*` (4 constantes) | `EquipmentLevelConstants.java:14`, `:20`, `:26`, `:68` | fidèle |
| 13 | `ToolKind::ALL` = 14, ordre | `ModEquipmentTypes.java:54-168` | fidèle — ordre d'enregistrement exact, `crossbow` entre `bow` et `rod` |
| 14 | `ToolKind::name` | `ModEquipmentTypes.java:110` (`rod`), `:152` (`flintandsteel`) | fidèle — deux pièges de nommage respectés |
| 15 | `ToolKind::min_level` (`-1` pour lead et spear) | `EntityAIWorkStablemaster.java:158-160`, `AbstractEntityAIFight.java:129` | fidèle |
| 16 | `ToolKind::accepts` | `ItemStackUtils.java:264-271` (+ `:279-300` pour l'enchantement) | **partiel → doc corrigée** (§3.6) |
| 17 | `max_equipment_level` | `IBuilding.java:447-458` | fidèle — trois branches dans l'ordre |
| 18 | `request` (`min`, `hut_max.max(min)`) | `AbstractEntityAIBasic.java:997` | fidèle |
| 19 | `quality` | `Compatibility.java:51-54` (l'indexation est un **clamp**) | **divergent-corrigé** (§3.2) |
| 20 | `EMPLOYMENTS` = 58 lignes, 47 huttes | `BuildingModules.java` (56 `ModuleProducer` embaucheurs) + `ModBuildingsInitializer.java` (54 entrées, 47 embaucheuses) | fidèle — 47/54, 7 huttes sans module, table recoupée par script |
| 21 | clé de module par ligne | `BuildingModules.java:113-623` | fidèle — y compris `warehouse_couriers` vs NBT `warehouse` (`CourierAssignmentModule.java:109-112`) |
| 22 | `Worker::{primary,secondary}` des 58 lignes | `BuildingModules.java` + `ModGuardTypesInitializer.java:25-89` pour les 6 gardes | fidèle — 58 lignes relues |
| 23 | `Worker::rain` (drapeau) | `WorkerBuildingModule.java:55` | fidèle **comme drapeau** |
| 24 | `works_in_rain()` comme réponse | `WorkerBuildingModule.java:263-266` | **divergent-corrigé** → `works_in_rain_at` (§3.1) |
| 25 | `Capacity::at` (4 formes) | `WorkerBuildingModule.java:60`, `:229-232` | fidèle |
| 26 | `GuardTower` = `PerLevel` (4 lignes) | `BuildingModules.java:570-578` (`(b) -> 1`) | **divergent-corrigé** (§3.1 bis) |
| 27 | saturation `1.2` sur 11 métiers | `AbstractJobGuard.java:85-89` + 5 `Job*.java` | **divergent-corrigé (citation)** — `AbstractJob.java:86-90` n'existe pas (§3.5) |
| 28 | `block_mining_ticks` | `AbstractEntityAIInteract.java:315-343` | fidèle — troncature `(int)`, `level/2.0`, `pvp` court-circuité |
| 29 | `crafting_hits` / `crafting_ticks` | `AbstractEntityAICrafting.java:734-737`, `:169` | fidèle — division entière, effondrement à 20, plancher à 1 touche (ajout nommé) |
| 30 | `xp_grant` (5 termes) | `CitizenExperienceHandler.java:73-128` | fidèle ; la part est maintenant une **division** comme en Java (§3.7) |
| 31 | `RuleRefusal::{Unemployed,NoSaturation,…}` | `:78-82`, `:92-95` | fidèle — l'ordre des refus suit celui de Java |
| 32 | seuils de vidage des 49 lignes | `getActionsDoneUntilDumping` sur 18 classes | fidèle — 18 surcharges relues (32, 5, 10×niveau, 64×niveau, 128×niveau, 4096, 50, 1…) |
| 33 | `DumpScale::HutOwned` (planteur, bétonnier) | `EntityAIWorkPlanter.java:445-457`, `EntityAIConcreteMixer.java:183-186` | partiel **assumé** — deux branches d'état, pas un nombre |
| 34 | `nbt::{write,read}` | `AbstractJob.java:188-228`, `BlockPosUtil.java:88-96`, `:190-197` | **absent → ajouté** (§3.8) |
| 35 | `AbstractJob.assignTo` | `AbstractJob.java:155-179` | absent — hors dossier (§4) |
| 36 | `AbstractJob.onRemoval` | `AbstractJob.java:426-467` | absent — hors dossier (§4) |
| 37 | l'IA d'un métier (état, cible, chemin) | 29 780 lignes de `core/entity/ai/workers/` | absent, dit dans `mod.rs` — pas de tick par citoyen |
| 38 | `isFull` au niveau du **bâtiment** | `GuardBuildingModule.java:77-80`, `MinerBuildingModule.java:28-32` | partiel — `StaffPool::Building` ailleurs (§4) |
| 39 | `serializeToView` (paquet client) | `AbstractJob.java:230-240` | absent, volontaire — c'est un paquet, pas une règle |
| 40 | `xp_grant` → `lose` sur la branche adverse | `CitizenExperienceHandler.java:111`, `:123` | **raccordé** grâce à §3.4 |

---

## 3. Divergences corrigées

### 3.1 La pluie : le drapeau n'est pas la règle

Java ne lit pas le champ du module, il lit une **méthode qui l'élargit** :

```java
public boolean canWorkDuringTheRain()
{
    return building.getBuildingLevel() >= building.getMaxBuildingLevel() || canWorkingDuringRain;
}
```

`core/colony/buildings/modules/WorkerBuildingModule.java:263-266`, et c'est cette méthode que
l'IA appelle (`core/entity/ai/workers/CitizenAI.java:322`).

- **Avant** : `Employment::works_in_rain() -> Option<bool>` répondait le drapeau, présenté comme
  « may work in the rain ». Une ferme de niveau 5 dont le module dit `false` répondait donc
  `false` là où Java répond `true`.
- **Après** : le drapeau garde son nom de champ et son accesseur (`works_in_rain`, doc corrigée :
  c'est la valeur *déclarée*), et la règle entière est
  `works_in_rain_at(building_level, max_building_level)`.
- **Test ajouté** : `a_hut_at_its_top_level_works_in_the_rain_whatever_its_module_declares`.

### 3.1 bis Une tour de garde tient **un** garde, pas un par niveau

```java
new BuildingEntry.ModuleProducer<>("knight_tower_work", () -> new GuardBuildingModule(ModGuardTypes.knight.get(), true, (b) -> 1), …)
```

`core/colony/buildings/modules/BuildingModules.java:570-578` — les quatre modules d'une tour sont
`(b) -> 1` ; le per-niveau est la **caserne** (`:549-563`, `ICommonBuilding::getBuildingLevel`).
Et `GuardBuildingModule.isFull` compte les citoyens du **bâtiment**
(`GuardBuildingModule.java:77-80`).

- **Avant** : `GuardTower: "knight_tower_work" … PerLevel` (×4), et un test qui affirmait
  `capacity_at(4) == 4`.
- **Après** : `One` (×4), test corrigé à `1` avec la ligne Java en commentaire, plus une
  assertion symétrique sur `BarracksTower` (`capacity_at(4) == 4`) pour que la forme per-niveau
  reste couverte.
- **Conséquence hors dossier** : trois attentes d'autres dossiers portaient la même prémisse ;
  voir §4, elles sont corrigées et validées.

### 3.2 `quality(6)` : Java borne l'indice, il ne le refuse pas

```java
private static Tiers tierForLevel(final int level)
{
    return LEVEL_TO_TIER[Math.min(Math.max(level, 0), LEVEL_TO_TIER.length - 1)];
}
```

`api/compatibility/Compatibility.java:51-54`.

- **Avant** : `NAMES.get(level)` → `None` pour 6 et au-delà, et un test qui disait « il n'y a pas
  de septième ».
- **Après** : clamp sur le dernier indice → `Some("netherite")` pour 6, 99 et `i32::MAX`. Le
  `None` sous `0` reste : c'est la main (`EquipmentLevelConstants.java:14`), un niveau que Java
  ne donne jamais à cette fonction.
- **Test corrigé** : `a_level_names_a_tier_up_to_six_slots_and_hand_names_none`.

### 3.3 Le refus de l'infini reposait sur une prémisse fausse

Le commentaire de `gain` affirmait que « Java soustrairait un coût fini de `inf` pour toujours ».
C'est faux : Java borne la somme avant la boucle,

```java
double xpToLevelUp = Math.min(Double.MAX_VALUE, skillData.experience + xp);
```

`core/entity/citizen/citizenhandlers/CitizenSkillHandler.java:196` — donc `+inf` devient
`Double.MAX_VALUE` (et la boucle tourne ~`10^77` fois : ça bloque, mais pas pour la raison
écrite), et `NaN` devient `NaN`, ce qui **sort** de `while (xpToLevelUp > 0)` sans rien changer.
Le refus nommé du port reste (ne pas bloquer un thread), mais la justification est maintenant la
vraie. Aucun changement de code : `+inf` et `NaN` répondent toujours l'état inchangé, et `NaN`
est même exactement ce que Java fait.

### 3.4 `removeXpFromSkill` manquait, et la moitié adverse de `xp_grant` n'avait pas de consommateur

`XpGrant` portait `primary_adverse: Option<(Skill, f64)>` avec la mention « perd » — et aucune
fonction du dossier ne savait faire perdre de l'XP. La règle existe pourtant, et elle n'est pas
`gain` nié : `CitizenSkillHandler.java:220-240`.

Ajouté `experience::lose(level, into_level, xp) -> Progress`, fidèle aux quatre points qui
comptent :

- **aucun plafond et aucune porte de maison** — Java ne teste ni l'un ni l'autre ici ;
- **arrêt au niveau 1**, pas 0 (`skillData.level <= 1` prend la première branche) ;
- **le reliquat est le coût du niveau *précédent***, lu **avant** la décrémentation
  (`:236-237`) : descendre de 5 avec 0 XP rend `21.32` (coût du niveau 4) et non `16.135` ;
- l'expérience est planchée à `0`.

Deux tests l'encadrent, dont un aller-retour `gain` puis `lose` de la même quantité.

### 3.5 La saturation `1.2` n'est pas dans `AbstractJob`

`kinds/mod.rs` citait `AbstractJob.java:86-90` pour les gardes. Ces lignes sont
`protected BlockPos workBuildingPos = null;` — `AbstractJob` n'a **aucune** `getSaturationFactor`.
Les sept vraies déclarations sont `AbstractJobGuard.java:85-89` (tous les gardes, par héritage :
`JobHuscarl extends JobKnight`, `JobMarksman extends JobRanger`), `JobFarmer.java:42-44`,
`JobLumberjack.java:124-126`, `JobMiner.java:65-67`, `JobQuarrier.java:114-116`,
`JobDeliveryman.java:603-605`. Doc et table `SHARED` corrigées.

### 3.6 `accepts` ignore le bonus d'enchantement — et le disait mal

`hasEquipmentLevel` ne compare pas le niveau brut : `verifyEquipmentLevel` ajoute le meilleur
enchantement moins un, planché à zéro, avant les deux bornes
(`api/util/ItemStackUtils.java:264-271`, `:279-300`). Le port n'a pas de pile, donc il ne peut pas
calculer ce terme — mais le contrat est maintenant écrit : **`level` doit être le niveau
effectif**, pas le palier nu. Aucune signature changée.

### 3.7 La part « un dixième » était une multiplication, Java écrit une division

```java
data.getCitizenSkillHandler().addXpToSkill(primary.getComplimentary(), localXp / (100.0 / PRIMARY_DEPENDENCY_SHARE), data);
```

`CitizenExperienceHandler.java:111` (et `:123` pour la secondaire). Le port faisait
`local * (10.0/100.0)` : même intention, pas les mêmes bits (× 0,1 et ÷ 10 diffèrent d'un ulp sur
beaucoup de valeurs). Le code divise maintenant par `100.0 / part`, comme Java.

### 3.8 `AbstractJob` sauvegardait quatre choses et le port n'en sauvegardait aucune

`serializeNBT` (`AbstractJob.java:188-206`) écrit `type` (la clé du registre), `asyncRequests`
(toujours, même vide), `actionsDone` (un `Int`) et `workPos` (un compound `{x,y,z}`, **seulement**
si la hutte est connue) ; `deserializeNBT` (`:208-228`) **efface** la liste des requêtes avant de
la relire. Rien de tout cela n'existait ici.

Ajouté `src/jobs/nbt.rs` avec `SavedJob`, `write`, `read`, `read_job` et sept refus nommés. Il
n'invente aucune API : `Compound` et `Tag` viennent du SDK
(`horizon-core/src/nbt.rs:35`, réexportés par la crate `mod_api`, le nom de bibliothèque de
`horizon-mod-api`), et le seul codec absent — celui
d'un jeton de requête — laisse le jeton **opaque** (`MANQUANT.md` §1). Le `cookassistant` d'une
vieille sauvegarde se relit en `Chef`, ce que Java fait (`ModJobsInitializer.java:298-302`) : c'est
`Job::from_saved_path`, ajouté pour que la phrase du doc de `job.rs` soit du code et non un
commentaire.

### 3.9 Références mortes, et ce qu'elles citent maintenant

| avant | après | preuve |
| --- | --- | --- |
| `Constants.java:30` (×4) | `Constants.java:21` | `TICKS_SECOND = 20` est à `:21` |
| `EntityAIWorkStableMaster.java:…` (16 fois) | `EntityAIWorkStablemaster.java:…` | le fichier réel n'a pas de `M` majuscule |
| `TileEntityBarrel.java:316-327` (×2), `JobPlaceholder.java:31-34` | `:316-325`, `:29-32` | ces fichiers font 326 et 33 lignes |
| `EntityAIWorkStablemaster.java:738` (×2) | `:737` | le `radius = 30.0` est à 737, 738 est son carré |
| `DefaultCrusherCraftingProvider.java:42,44,46,48,50,52,54,54` | `:45,47,49,52,55,57,59,61` | les huit `crush(…)` d'entrée ; les deux derniers ne peuvent pas partager une ligne |
| `DefaultSifterCraftingProvider.java:57,123,167` | `:52,113,161` | les `inputs.put(Items.{DIRT,GRAVEL,SAND}…)` |

---

## 4. Hors de mon dossier — vu ici, corrigé ailleurs

**Une assertion d'un autre dossier portait la même prémisse fausse que la tour de garde** (§3.1
bis). Je l'avais signalée sans y toucher ; l'orchestrateur l'a corrigée et a validé la ligne Java :

| fichier, hors `src/jobs` | avant | après |
| --- | --- | --- |
| `src/building/behaviour/modules.rs:680` | `capacity_at(Kind::GuardTower, "knight_tower_work", 3) == Some(3)` | `Some(1)` — `BuildingModules.java:570`, la limite `(b) -> 1` |
| `src/building/behaviour/amelioration.rs` (test de la tour) | un plafond de 3 têtes à suivre par niveau | `Census { max: 0, potential: 1 }`, puis `{ max: 1, potential: 1 }` : une tête, pleine dès qu'elle est prise |
| `src/colony_buildings/mod.rs:302` | 88 lignes portant une formule de niveau | **86** : la tour de garde et la porte ne sont pas « une tête par niveau » (`BuildingModules.java:570`, `:583`) |

Ces trois attentes sont les seules que la correction déplaçait ; elles ne doivent pas revenir à 3
ni à 88.

Deux autres points que je n'ai pas corrigés parce qu'ils vivent dans `src/citizens/` :

- **`AbstractJob.assignTo`** (`:155-179`) : refuse si la clé de l'entrée du module n'est pas celle
  du métier, retire le citoyen de **tous** les modules `IAssignsJob` de l'ancienne hutte, puis
  fixe `workBuilding`, `workBuildingPos` et `workModule`. `crate::citizens::employment::assign`
  couvre déjà les trois refus d'`assignCitizen` (`WorkerBuildingModule.java:101`,
  `AbstractAssignedCitizenModule.java:106-109`) mais pas le déménagement d'un module à l'autre.
- **`AbstractJob.onRemoval`** (`:426-467`) : `citizen.setJob(null)`, retrait de tous les modules
  de la hutte, puis **six** emplacements remis dans l'inventaire (`MAINHAND`, `OFFHAND`, `HEAD`,
  `CHEST`, `LEGS`, `FEET`) et vidés sur l'entité. C'est du citoyen et de l'inventaire, pas du
  métier.

Et un partage que je nomme sans le corriger : `GuardBuildingModule.isFull` et
`MinerBuildingModule.isFull` comparent au total du **bâtiment**, pas à la liste du module
(`:77-80`, `:28-32`). `Employment::capacity_at` répond la taille du module — c'est ce que la
lambda de `BuildingModules.java` déclare — et l'agrégat est modélisé dans
`crate::colony_buildings::rules::StaffPool::Building`, chez un autre agent.

Dernier point, une **conséquence** de §3.1 hors de mon dossier : `src/citizens/priority.rs:153`
porte un champ `works_in_rain` dont le doc cite les trois bonnes sources (config serveur,
recherche `WORKING_IN_RAIN`, drapeau du module — `CitizenAI.java:305-327`). Ce champ est donc
juste, mais celui qui le remplit doit lire `Employment::works_in_rain_at(niveau, niveau max)` et
**non** `works_in_rain()`, sinon la ferme de niveau 5 repart en `Rung::Rain` que Java ne prend pas
(`WorkerBuildingModule.java:263-266`). Ce fichier n'est pas le mien.

---

## 5. Divergences gardées, et pourquoi

| # | divergence | pourquoi elle reste |
| --- | --- | --- |
| 1 | `crafting_hits` plancher à `1` | Java renvoie `0` au-delà du niveau 20 ; la recette se termine alors à la **première** touche (`:528`). Le nombre de touches diffère, le comportement non — et `0` touche n'a pas de sens pour un appelant. C'est écrit dans le doc de la fonction. |
| 2 | `gain` refuse `+inf` et `NaN` | Java les traite par `Math.min` (`:196`) : `NaN` ne change rien (le port aussi), `+inf` bloque le thread. Refus nommé, motif maintenant exact (§3.3). |
| 3 | `gain` refuse un `xp` négatif | Une perte n'est pas une « expérience négative » : c'est `lose`, ajouté (§3.4). Java, lui, l'aurait avalée en ne faisant rien. |
| 4 | `quality(-1) == None` | Java ne donne jamais `-1` à `tierForLevel` ; le `None` du port dit « une main n'est pas une qualité » et non « Java renvoie autre chose ». |
| 5 | `Employment::works_in_rain_at` répond `None` pour les 3 modules sans travailleur | Ces modules ne sont pas des `WorkerBuildingModule` : Java ne leur pose pas la question. `None` plutôt qu'un `false` inventé. |
| 6 | `DumpScale::HutOwned` pour le planteur et le bétonnier | Le seuil dépend de l'**état** (`:445-457`, `:183-186`) : deux branches, pas un nombre. `None` + le commentaire qui donne les deux. |
| 7 | les noms de `Constant` quand Java écrit un littéral | `DECIDE_DELAY` (floriste), `COWBOY_MILK`/`COWBOY_STEW`, `SHEPHERD_SHEAR`, `CONCRETE_MIXER_PLACING`/`HARVESTING`, `CHECK_SHOT_DELAY`/`TRAININGS_DELAY`, `HERDER_TRAIN`/`HERDER_READY_FOR_COMBAT`/`HERDER_GATHER_MOUNTS` : le **nom** est un état ou un nom du port, la **valeur** est celle du littéral cité, et le doc de `Constant` le dit maintenant. Les renommer en `AITarget(DECIDE, 200)` rendrait la table illisible. |
| 8 | `Constants.java` est ambigu | Deux fichiers portent ce nom (`api/util/constant/Constants.java` et `core/client/gui/questlog/Constants.java`). Les citations visent le premier (vérifié : `TICKS_SECOND` à `:21`, `BREWING_MIN_FUEL_COUNT` à `:158`). Le renommer en chemin complet casserait la convention `fichier.java:ligne` du dossier. |
| 9 | `JOB_NAMESPACE` en dur | `Constants.MOD_ID` vaut `"minecolonies"` ; le port n'a pas de constante de mod-id. Une valeur, pas une règle. |
| 10 | `XpGrant` ne calcule pas les niveaux | Il donne les six montants ; `experience::{gain,lose}` les appliquent. Java fait les deux dans `CitizenExperienceHandler` parce qu'il a le citoyen ; ici la séparation est ce qui rend les deux testables. |
| 11 | le doc de `mod.rs` dit « 29 780 lignes d'IA » | Chiffre non re-vérifié cette fois (hors périmètre du dossier) : `a verifier`. |
| 12 | `asyncRequests` d'un type mixte → **refus** | Java, `getList(key, 10)`, répond une liste **vide** quand le type déclaré de la liste n'est pas 10 ; le `Tag` du SDK ne porte pas de type déclaré (`crates/horizon-core/src/nbt.rs:41-56`), donc une liste mixte est indistinguable d'une liste de compounds et le port refuse par un nom au lieu de vider en silence. Le choix est le même que `crate::manager_07::nbt`, qui garde l'index (`list`) précisément pour cette raison. |

Deux mots sur une duplication que je n'ai pas évitée : `crate::manager_07::nbt` (autre dossier)
porte déjà `has`, `int`, `long`, `compound`, `compounds`, `list` et `compound_list`, avec la même
tolérance de largeur entière (`Int`, `Byte`, `Short`, ce dernier point étant la lecture de vanilla
retenue par cet agent). Ce module est **privé** et son doc explique pourquoi il duplique déjà
`crate::requests::nbt` et `crate::persistence::nbt` ; mes quatre tags de métier ne partagent aucune
clé avec les siens, et je ne lis que ce qu'`AbstractJob` écrit. Le seul helper ici est
`coordinate`.

---

## 6. Ce que je n'ai pas pu vérifier

- **Je n'ai lancé aucune compilation ni aucun test** (consigne). Ce que je sais du résultat ne
  vient pas de moi : l'orchestrateur a compilé et testé l'arbre après `33ea4f8f` et rend
  **6 263 verts, 0 rouge, 1 ignoré**. Les 128 tests de `src/jobs` sont donc verts, mais je ne les
  ai pas vus s'exécuter — et c'est l'orchestrateur, pas moi, qui a corrigé l'import
  `horizon_mod_api` → `mod_api` dans `nbt.rs` (le paquet s'appelle `horizon-mod-api`, sa
  `[lib] name` est `mod_api`).
- **`CompoundTag` (vanilla)** n'est pas dans cet arbre : la coercition de `getInt` sur un `Short`
  ou un `Long`, et le `getList(key, 10)` qui rend une liste vide pour un autre type, sont marqués
  `a verifier` dans `nbt.rs`. Le port refuse par un nom au lieu de deviner.
- **`Disease.cureItems()`** : les sept remèdes du soignant viennent des trois fichiers de maladie
  (`data/minecolonies/colony/diseases/*.json`, 2+3+2 items), pas d'une ligne Java ; la citation
  `:296` de la rangée est la **requête**, et le commentaire le dit maintenant.
- **Les données de recette** (`data/minecolonies/recipe/*`) n'ont pas été relues : une ligne
  `Output::Recipe` dit « ce que la recette nomme », et la fidélité de la recette elle-même est
  l'affaire du format de recette, pas de ce dossier.
- **Les sept lignes `material(…, "EntityAIWorkHealer.java:296")`** — les sept items partagent la
  même ligne de requête ; c'est volontairement grossier et signalé ci-dessus.
- **`AbstractEntityAIGuard` : tâche `GUARD_MINE`** et les autres valeurs de `GuardTaskSetting`
  tombent dans le `default:` de `getPersecutionDistance` (`:770-771`) ; je n'ai pas énuméré
  `GuardTaskSetting` pour savoir combien de valeurs y arrivent. Le port répond 10 + 20 pour un
  chevalier, ce qui est ce que la ligne fait, mais la liste des tâches n'est pas vérifiée.

---

## 7. Ce que la relecture a changé, en une ligne chacun

| fichier | changement |
| --- | --- |
| `employment.rs` | `works_in_rain_at` (règle de pluie entière) ; 4 lignes de tour de garde `PerLevel` → `One` ; citation de saturation ; doc des trois colonnes ; 1 test corrigé, 1 ajouté |
| `experience.rs` | `lose` (la règle `removeXpFromSkill`) ; justification du refus de `inf` corrigée ; 3 tests ajoutés ; `Progress::gained` signé dans son doc |
| `tool.rs` | `quality` borne au lieu de refuser ; `accepts` documente le bonus d'enchantement ; 1 test corrigé |
| `job.rs` | `from_saved_path` / `from_saved_key` (`cookassistant` → chef) ; plage du fichier de langue corrigée ; `JobPlaceholder` recadré ; 1 test étendu |
| `nbt.rs` | **nouveau** : les quatre tags d'`AbstractJob`, écriture et lecture, 7 refus nommés, 9 tests |
| `mod.rs` | `pub mod nbt`, réexports (`lose`, `SavedJob`, `NbtRefusal`) |
| `kinds/mod.rs` | `TICKS_SECOND` `:30` → `:21` ; `SATURATION_HEAVY` → `AbstractJobGuard.java:85-89` ; doc de `Constant.name` ; la part d'XP devient une division ; liens vers `lose` |
| `kinds/ferme.rs` | 15 citations `StableMaster` → `Stablemaster` ; `TileEntityBarrel` recadré ; rayon du palefrenier à `:737` |
| `kinds/mine.rs` | 8 citations du broyeur et 3 du tamiseur recadrées sur leur `crush(…)` / `inputs.put(…)` |
| `kinds/militaire.rs` | `MAX_GUARD_DERIVATION` appartient à `AbstractEntityAIGuard`, pas à `GuardConstants` ; `GUARD_BONUS_RANGE` cité |
| `kinds/service.rs` | `MIN_OPEN_SLOTS` est lu dans `AbstractEntityAIStructure`, pas dans le builder ; les remèdes sont des données |
| `kinds/*` (tests) | les **deux** attentes changées sont la capacité de la tour (`employment.rs`) et `quality(6)` (`tool.rs`) ; aucune autre |
