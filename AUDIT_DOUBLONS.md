# AUDIT — règles portées deux fois avec des valeurs divergentes

**Portée.** `src/ai_work_01` … `src/ai_work_12`, avec les modules qu'ils empruntent
(`crate::ai`, `crate::ai_build`, `crate::ai_gather`, `crate::ai_work_09::herder`).
**Java de référence.** `/workspace/minecolonies-src/src/main/java/com/minecolonies/`.
**Méthode.** Aucun build, aucun `git`. Lecture seule sous `src/`, seule écriture : ce fichier.

**Ce que je cherche.** Une règle du Java portée à deux endroits avec des valeurs qui divergent,
et — quand le Java tranche — laquelle des deux copies est fausse.

**Vocabulaire des verdicts.** `DIVERGENT` = une copie contredit le Java. `DEUX REGLES` = deux
valeurs différentes, mais deux lignes Java différentes : ce n'est pas un défaut. `A VERIFIER` =
le Java tranche mais la pièce qui manque est hors module. `IDENTIQUE` = la règle est dupliquée
sans divergence de valeur (risque d'entretien, pas de défaut) : je le marque pour que la
duplication ne se perde pas, pas pour l'accuser.

---

## 1. Tableau des paires

| # | Règle | Module A (`fichier:ligne`, valeur) | Module B (`fichier:ligne`, valeur) | Ce que le Java dit | Verdict |
| ---: | --- | --- | --- | --- | --- |
| 1 | `walkToBuilding()` — à quelle distance on est « à la hutte » | `BUILDING_REACH_DIST = 4` + test inclusif : `ai_work_06/mod.rs:131` et `:604-610` ; `ai_work_07/mod.rs:101` et `:581-583` ; `ai_work_10/facts.rs:73` et `:78-86` | `WOKR_IN_BUILDING_DIST = 7` (`ai/worker.rs:103`) + test strict : `ai_work_09/mod.rs:471`, `ai_work_09/facts.rs:632`, `ai_work_11/mod.rs:465`, `ai_work_11/facts.rs:525`, `ai_work_12/mod.rs:721`, `ai_gather/mod.rs:538`, `ai_gather/facts.rs:837`, `ai/builder.rs:484`, `ai/composter.rs:263`, `ai/worker.rs:796`, `ai/worker.rs:1217` | `EntityNavigationUtils.java:20` `BUILDING_REACH_DIST = 4` ; `:123` `walkToBuilding → walkToPosInBuilding(…, BUILDING_REACH_DIST)` ; `:107` → `walkCloseToXNearY` ; `:72` `dist <= distToDesired` | **DIVERGENT** — B est faux sur ses 11 sites |
| 2 | `walkToBuilding()` — frontière d'arrivée | `ai_work_07/mod.rs:583` `dist_sqr <= reach*reach` ; `ai_work_06/mod.rs:609-610` idem ; `ai_work_10/facts.rs:84-85` idem | `ai/facts.rs:59` `Pos::is_living_at_site` = `dist_sqr < range²`, employé par 09/11/12 pour cette même règle | `EntityNavigationUtils.java:72` `BlockPosUtil.dist(pos, désiré) <= distToDesired`. `isLivingAtSite` (`EntityUtils.java:301-305`) est **une autre** fonction, et c'est elle que B applique | **DIVERGENT** — B est faux à la borne (4 blocs pile) |
| 3 | Cadence de la cible `INVENTORY_FULL` | `ai_build/crafter.rs:917` → **1** | `ai_work_04/smelter.rs:852` → `TICKS_SECOND` = 20 ; `ai/worker.rs:877` → 20 | `AbstractEntityAIBasic.java:226` : `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` | **DIVERGENT** — A est faux (20× trop rapide) |
| 4 | Cadence de `GATHERING_REQUIRED_MATERIALS` | `ai_build/crafter.rs:925` → **1** | `ai_work_04/smelter.rs:862` → 20 | `AbstractEntityAIBasic.java:242` : `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)` | **DIVERGENT** — A est faux |
| 5 | XP d'une extraction de four (`BASE_XP_GAIN = 5`) | payé : `ai_work_02/smelter.rs:66` lu à `:340` ; `ai_work_11/cook.rs:116` (= 2,0, autre classe, voir #12) lu à `:568` | **déclaré, jamais lu** : `ai_work_03/smelter.rs:62`, `ai_work_04/smelter.rs:73`, `ai_work_05/crafting_shop.rs:98` ; **absent** : `ai_work_01` (aucune déclaration) | `AbstractEntityAIRequestSmelter.java:56` (= 5) lu à `:622` `addExperience(BASE_XP_GAIN)` ; `EntityAIWorkSmelter.java:54` lu à `:144` | **DIVERGENT** — l'XP n'est payée que dans 2 copies sur 6 |
| 6 | XP d'une action de métier (minerai cassé, crible) | rien à comparer côté A : `ai_work_02` ne porte que `BASE_XP_GAIN` | `ai_work_04/smelter.rs:77` `ORE_BREAK_XP_GAIN = 0.2`, `ai_work_04/sifter.rs:80` `SIFT_XP_GAIN = 0.2` — **jamais lus** (aucun `xp:` ni `Effect::Xp` dans `ai_work_04`) | `EntityAIWorkSmelter.java:109` `addExperience(0.2)` ; `EntityAIWorkSifter.java:211` `addExperience(0.2)` | **DIVERGENT** — règle déclarée, non branchée |
| 7 | `AVERAGE_SATURATION` (seuil où l'on mange) | lu : `ai_work_11/cook.rs:103` → `:172` `saturation <= AVERAGE_SATURATION` | **jamais lu** : `ai_work_07/nether.rs:120` (seul le commentaire `:119` nomme l'usage) | `CitizenConstants.java:43` = 10 ; lu par `EntityAIWorkNether.java:469` (`saturation < AVERAGE_SATURATION` → `attemptToEat()`) et `EntityAIWorkCook.java:423` | **DIVERGENT** — la copie nether n'est pas branchée |
| 8 | `TEMPER` (tempérament rendu en nourrissant une monture) | lu : `ai_work_10/stablemaster.rs:92` `HEAL_PERCENTAGE` → `:571` | **jamais lu** : `ai_work_10/stablemaster.rs:94` `TEMPER = 3` ; `feed_horse` (`:565-572`) ne rend qu'un booléen | `EntityAIWorkStablemaster.java:524` `final int temper = 3;` lu à `:535-538` `setTemper(getTemper() + temper)` | **DIVERGENT** — la doc du port (`:562-564`) annonce l'effet, le code ne le produit pas |
| 9 | `LIMIT_TO_FEED_CHILDREN` (nourrir un petit le fait grandir) | déclaré : `ai_work_09/herder.rs:113` = 10 | aucun évaluateur : `feed_animal` (`:521-557`) cite la ligne en commentaire (`:551`) puis passe directement à `record_fed` (`:555`) | `AbstractEntityAIHerder.java:88` = 10, lu à `:548-551` `toFeed.ageUp(...)` | **DIVERGENT** — règle citée, jamais évaluée |
| 10 | `BUILDING_LEVEL_MULTIPLIER` (quota journalier) | `ai_work_02/facts.rs:660` → **16** | `ai_work_04/sifter.rs:75` → **64** | `BuildingCrusher.java:33` = 16 ; `BuildingSifter.java:22` = 64 (même formule `level² × k`, `:95` / `:87`) | **DEUX REGLES** |
| 11 | `acceleration_ticks = (skill/10)*2` — quelle compétence | **secondaire** : `ai_work_01/furnace.rs:28-30`, `ai_work_02/facts.rs:486`, `ai_work_03/furnace.rs:116` | **primaire** : `ai_work_04/smelter.rs:101` (appelé aussi par `ai_work_11/cook.rs:892`) | `AbstractEntityAIRequestSmelter.java:122` (surcharge) = `getSecondarySkill()` ; `AbstractEntityAIUsesFurnace.java:285` = `getPrimarySkill()`. Deux méthodes, deux compétences | **DEUX REGLES** |
| 12 | `BASE_XP_GAIN` d'une sortie de four | `ai_work_11/cook.rs:116` → **2,0** (lu à `:568`) | `ai_work_02/smelter.rs:66`, `ai_work_03:62`, `ai_work_04:73`, `ai_work_05:98` → **5,0** | `AbstractEntityAIUsesFurnace.java:55` = 2 (le cuisinier hérite) ; `AbstractEntityAIRequestSmelter.java:56` = 5 | **DEUX REGLES** |
| 13 | `DECIDING_DELAY` | `ai_work_07/beekeeper.rs:74` → **40** (cible `DECIDE` à **1**, `:553-560`, correct) | `ai_work_09/herder.rs:106` → **80** (cible `DECIDE` à 80) | `EntityAIWorkBeekeeper.java:89` = 40, mais ses cibles sont des littéraux **1** (`:111-113`) ; `AbstractEntityAIHerder.java:82` = 80, cible `:143` = `DECIDING_DELAY` | **DEUX REGLES** |
| 14 | `IDLE_RATE` | `ai_work_02/crusher.rs:53` → **1** | `ai_work_12/undertaker.rs:104` → `REQUEST_DELAY` = **60** | `EntityAIWorkCrusher.java:50` = 1 ; `EntityAIWorkUndertaker.java:90` = `REQUEST_DELAY` | **DEUX REGLES** |
| 15 | `WORK_RATE` (états de travail du service) | `ai_work_12/healer.rs:102` → **20** | `ai_work_12/undertaker.rs:101` → `STANDARD_DELAY` = **5** | `EntityAIWorkHealer.java:88-93` = 20 ; `EntityAIWorkUndertaker.java:91-96` = `STANDARD_DELAY` | **DEUX REGLES** |
| 16 | `MAX_PROGRESS_TICKS` | `ai_work_12/healer.rs:73` → `FREE_CURE_PROGRESS_TICKS` = **30** | `ai_work_12/enchanter.rs:61` → **60** | `EntityAIWorkHealer.java:63` = 30 ; `EntityAIWorkEnchanter.java:73` = 60 | **DEUX REGLES** |
| 17 | `ACTIONS_UNTIL_DUMPING` | 1 : `ai_work_12/enchanter.rs:83`, `ai_work_02/crusher.rs:60`, `ai_work_01/smith.rs:40` ; 32 : `ai_work_09/planter.rs:89` | 5 : `ai_work_07/beekeeper.rs:94` ; 50 : `ai_work_06/teacher.rs:66` | `AbstractEntityAICrafting.java:726` = 1 ; `CitizenConstants.java` `ACTIONS_UNTIL_DUMP` = 32 ; `EntityAIWorkBeekeeper.java:121` = 5 ; `EntityAIWorkTeacher.java:203` = 50 | **DEUX REGLES** (quatre métiers, quatre lignes) |
| 18 | Minimum de la requête de carburant (`StackList(…, size, 1)`) | porté : `ai_work_03/furnace.rs:263` `FUEL_REQUEST_MIN = 1`, passé à `:99` | **perdu** : `ai_work_01/furnace.rs:143-149` (`Asked { amount }`) et `ai_work_02/smelter.rs:202-207` + `state.rs:203-208` (`Need { item, count }` : pas de `min`) ; `crate::requests::Request` a bien un `min_count` (`requests/request.rs:126-181`) | `AbstractEntityAIRequestSmelter.java:111` : `new StackList(possibleFuels, …, STACKSIZE * furnaces.size(), 1)` | **A VERIFIER** — la moitié manquante est chez l'appelant, pas dans ces modules |
| 19 | Taille d'une demande de fleurs / rayon de recherche des abeilles | déclarés : `ai_work_07/beekeeper.rs:62` `NUM_OF_WANTED_FLOWERS = 16`, `:71` `HIVE_BEE_RADIUS = 22` | aucun lecteur : `Breeding::FlowersRequested` (`:289`) ne porte pas de quantité, et `facts.rs` n'a aucun rayon | `EntityAIWorkBeekeeper.java:69` et `:84` ; la requête est créée à `:461-467`, la recherche à `:144-154` | **A VERIFIER** — l'appelant peut les recevoir par un autre canal, je ne l'ai pas trouvé |
| 20 | `DISTANCE_TO_BREED` | `ai_work_07/beekeeper.rs:68` → `i64` **10** | `ai_work_09/herder.rs:99` → `f64` **10.0** | `EntityAIWorkBeekeeper.java:79` = 10 ; `AbstractEntityAIHerder.java:76` = 10 | **IDENTIQUE** (types différents, valeurs d'accord) |
| 21 | Slots du four (`SMELTABLE_SLOT` / `FUEL_SLOT` / `RESULT_SLOT`) | `ai_work_01/facts.rs:30-36`, `ai_work_02/facts.rs:35-39`, `ai_work_03/facts.rs:32-36` → `usize` 0/1/2 | `ai_work_04/smelter.rs:88-92` → `u32` 2/0/1 (**jamais lus dans le module**) | `Constants.java` : `RESULT_SLOT` 2 (`:118`), `SMELTABLE_SLOT` 0 (`:123`), `FUEL_SLOT` 1 (`:128`) | **IDENTIQUE** (mêmes valeurs ; la copie de `ai_work_04` est morte, cf. §2) |
| 22 | `STACKSIZE = 64` | `ai_work_01/mod.rs:134`, `ai_work_02/facts.rs:33`, `ai_work_03/facts.rs:39`, `ai_work_04/smelter.rs:86`, `ai_work_05/crafting_shop.rs:94`, `ai_work_11/mod.rs:125` | `ai/composter.rs:66`, `ai_build/materials.rs:53`, `ai_gather/farmer.rs:73` | `Constants.java:23` | **IDENTIQUE** (aucun domicile unique) |
| 23 | `TICKS_SECOND = 20` | dix modules `ai_work_*` (`01:125`, `02:30/95`, `03:110`, `04:121`, `05:110`, `06:116`, `07:86`, `09:122`, `11:120`, `12:98`) | `ai_gather/mod.rs:93` ; `crate::ai::worker` ne l'expose pas | `Constants.java:21` | **IDENTIQUE** |
| 24 | `ONE_HUNDRED_PERCENT = 100` | `ai_work_04/sifter.rs:72` | `ai_work_09/herder.rs:148` (commentaire `ai_work_10/shepherd.rs:56` en a une troisième, `HUNDRED_PERCENT_CHANCE`) | `Constants.java:50` | **IDENTIQUE** |

**Bilan.** 24 paires examinées : **9 DIVERGENT**, 8 DEUX REGLES, 2 A VERIFIER, 5 IDENTIQUE.

### Les trois plus graves

1. **`walkToBuilding()` : 4 blocs inclusifs, ou 7 blocs stricts ?** (#1 et #2)
   Trois modules (`ai_work_06`, `ai_work_07`, `ai_work_10`) portent `BUILDING_REACH_DIST = 4`
   avec un test inclusif, et deux d'entre eux **racontent dans leur propre rapport qu'ils ont
   corrigé** cette erreur (`ai_work_07/RAPPORT_RELECTURE.md:188-206`,
   `ai_work_10/RAPPORT_FIDELITE.md:156-172`). Onze autres endroits ont gardé la copie dérivée,
   dans les modules **et** dans la couche de base : `ai_work_09` (`mod.rs:471`, `facts.rs:632`),
   `ai_work_11` (`mod.rs:465`, `facts.rs:525`), `ai_work_12` (`mod.rs:721`), `ai_gather`
   (`mod.rs:538`, `facts.rs:837`), `ai/builder.rs:484`, `ai/composter.rs:263`,
   `ai/worker.rs:796` et `:1217`.
   Le Java est sans ambiguïté : `BUILDING_REACH_DIST = 4` pour `walkToBuilding`, `7` pour
   `walkToWorkPos`, et l'arrivée est `dist <= 4`. Effet concret : un planteur, un éleveur de
   porcs, un guérisseur, un croque-mort, un livreur, un ramasseur, un bâtisseur et un
   composteur commencent à travailler jusqu'à 7 blocs de leur hutte (et refusent à 4 blocs
   pile), là où un fermier, un mineur du Nether et un palefrenier exigent 4 blocs ou moins.
   `ai_gather/facts.rs:832` va jusqu'à écrire `isLivingAtSite(building, WOKR_IN_BUILDING_DIST)`
   dans sa doc en citant `walkToBuilding` : la mauvaise fonction Java est nommée.

2. **`ai_build/crafter.rs` : les deux cibles d'inventaire à 1 tick au lieu de 20.** (#3, #4)
   Même règle dans trois copies : `ai/worker.rs:877` (20, juste), `ai_work_04/smelter.rs:852`
   (20, juste, avec un commentaire qui dit « the rate is Java's `:226`, not an invented 1 ») et
   `ai_build/crafter.rs:917`/`:925` (**1**). Tous les métiers d'atelier qui prennent la table du
   crafter héritent de la copie fausse : le vidage et la reprise de matériaux sont regardés
   vingt fois plus souvent que Java ne le dit. `ai_work_03/RAPPORT_AUDIT.md` l'avait déjà
   signalé (§9) sans le corriger — hors de son dossier.

3. **L'XP d'une extraction de four est déclarée dans six copies et payée dans deux.** (#5, #6)
   `BASE_XP_GAIN = 5` est écrit dans `ai_work_02`, `03`, `04`, `05` (`ai_work_01` ne l'écrit
   même pas) ; seule la copie `ai_work_02` l'ajoute (`smelter.rs:340`). `ai_work_03`,
   `ai_work_04` et `ai_work_05` n'émettent aucune expérience : `grep -rn "xp:\|experience"
   src/ai_work_03/*.rs src/ai_work_04/*.rs` ne rend rien. Un souffleur de verre, un mécanicien,
   un fabricant de flèches, un mineur et un tailleur de pierre ne gagnent donc rien là où le
   cuisinier et le teinturier gagnent 5 points — alors que le code porte la valeur, la ligne
   Java et souvent un test qui compare la constante à 5,0 sans vérifier qu'elle est dépensée.

---

## 2. Règles déclarées mais jamais lues

Méthode : pour chaque constante et chaque fonction `pub` des douze modules, comptage des
occurrences **dans son propre module**, commentaires de documentation exclus, puis vérification
qu'aucun autre module ne l'importe par `module::NOM`.

### 2.1 Constantes

| Constante | Déclaration | `grep` exact qui le montre | La règle est-elle branchée autrement ? |
| --- | --- | --- | --- |
| `TEMPER = 3` | `ai_work_10/stablemaster.rs:94` | `grep -n "TEMPER" src/ai_work_10/stablemaster.rs` → **1 ligne** (la déclaration) | Non. `feed_horse` (`:565-572`) rend `health < max_health` et rien d'autre ; aucun `Effect` ne porte le tempérament. La doc `:562-564` affirme l'inverse. **Faux.** |
| `LIMIT_TO_FEED_CHILDREN = 10` | `ai_work_09/herder.rs:113` | `grep -n "LIMIT_TO_FEED_CHILDREN" src/ai_work_09/herder.rs` → déclaration + **un commentaire** `:551` | Non. `feed_animal` cite la condition puis saute directement à `record_fed` (`:555`) ; aucun « age up » n'est demandé. **Faux.** |
| `AVERAGE_SATURATION = 10.0` | `ai_work_07/nether.rs:120` | `grep -n "AVERAGE_SATURATION" src/ai_work_07/nether.rs` → déclaration + commentaire `:119` | Non. `check_heal` (`:666-680`) lit `LOW_SATURATION` et `FULL_SATURATION`, jamais celle-ci ; `attemptToEat` n'existe pas. **Faux.** |
| `BASE_XP_GAIN = 5.0` | `ai_work_03/smelter.rs:62`, `ai_work_04/smelter.rs:73`, `ai_work_05/crafting_shop.rs:98` | `grep -rn "BASE_XP_GAIN" src/ai_work_03/*.rs` → déclaration + réexport `mod.rs:104`, **aucun calcul** | Non. Seul `ai_work_05` en fait une assertion de test (`:1060`), ce qui ne dépense rien. **Faux** (voir §1 #5). |
| `ORE_BREAK_XP_GAIN = 0.2` | `ai_work_04/smelter.rs:77` | `grep -rn "ORE_BREAK_XP_GAIN" src/ai_work_04/*.rs` → **1 ligne** | Non, aucune XP nulle part dans `ai_work_04`. **Faux.** |
| `SIFT_XP_GAIN = 0.2` | `ai_work_04/sifter.rs:80` | `grep -rn "SIFT_XP_GAIN" src/ai_work_04/*.rs` → **1 ligne** | Non. **Faux.** |
| `FUEL_SLOT` / `SMELTABLE_SLOT` / `RESULT_SLOT` | `ai_work_04/smelter.rs:88-92` | `grep -rn "::FUEL_SLOT" src/` → seuls `ai_work_02` et les tests ; rien pour `ai_work_04` | Oui, partiellement : `ai_work_04` lit des champs `Furnace { smeltable, fuel, result }` et n'a pas besoin des trois constantes. Duplication morte, pas règle perdue. |
| `ORE_LIST = "ores"` | `ai_work_04/smelter.rs:74` | `grep -rn "ORE_LIST" src/*.rs src/*/*.rs` → **1 ligne** | Non branchée : l'id du module de minerai n'est lu par personne. |
| `SCHOOL_MAX_LEVEL = 5` | `ai_work_05/mod.rs:120` | `grep -rn "SCHOOL_MAX_LEVEL" src/` → **1 ligne** | Non : aucun plafond de niveau d'école dans `crate::building`. `BuildingSchool.java:37` + `:71`. **Faux.** |
| `PAST_TIME = 6000` | `ai_work_12/enchanter.rs:80` | `grep -rn "PAST_TIME" src/ai_work_12/*.rs` → **1 ligne** | **Oui** : la règle passe par le fait `trade.past_six_thousand` (`enchanter.rs:112`, `facts.rs:84`). Constante morte, règle branchée — je ne l'accuse pas. |
| `LEASH_RESTRICT_RANGE = 3` | `ai_work_10/stablemaster.rs:108` | `grep -rn "LEASH_RESTRICT_RANGE" src/` → **1 ligne** | Non, mais c'est **déjà écrit** comme tel dans `ai_work_10/RAPPORT_FIDELITE.md:62` (« constante jamais consommée »). Absence de l'effet `restrictTo`, pas une divergence de valeur. |
| `STACKLIST_REQUEST_COUNT = 8` / `STACKLIST_REQUEST_MIN = 4` | `ai_work_10/stablemaster.rs:112`, `:114` | `grep -rn "STACKLIST_REQUEST" src/` → 2 lignes, les déclarations | Idem : noté « jamais consommées » dans `RAPPORT_FIDELITE.md:63`. |
| `NUM_OF_WANTED_FLOWERS = 16` / `HIVE_BEE_RADIUS = 22` | `ai_work_07/beekeeper.rs:62`, `:71` | `grep -rn "NUM_OF_WANTED_FLOWERS" src/ai_work_07/` → déclaration + **un commentaire** `:289` | Non retrouvé : la demande de fleurs sort sans quantité. **A VERIFIER** (l'appelant peut la reconstruire). |
| `EXP_PER_HARVEST = 5.0` / `XP_PER_LOOT` | `ai_work_07/beekeeper.rs:65`, `ai_work_07/nether.rs:106` | `grep -rn "EXP_PER_HARVEST" src/` → **1 ligne** ; idem `XP_PER_LOOT` | Partiellement : `ai_work_07` ne porte **aucun montant** d'XP (elle est déléguée, `nether.rs:432` « an xp grant the caller makes »), là où `ai_work_02/11/12` la portent dans leurs effets. Incohérence de famille plus que valeur fausse. |
| `EXPECTED_BUILDING` | `ai_work_10/rabbit.rs:169` | `grep -rn "EXPECTED_BUILDING" src/` → **1 ligne** | Ce n'est pas une règle mais une chaîne `fichier:ligne` de citation. Rien à brancher. |

### 2.2 Fonctions `pub` jamais appelées

Trois seulement sur 401 fonctions `pub` des douze modules :

| Fonction | Déclaration | `grep` | Ce que c'est |
| --- | --- | --- | --- |
| `arrived_at` | `ai_work_10/facts.rs:59` | `grep -rn "arrived_at" src/` → **1 ligne** | Enveloppe de `arrived` (`:56`, appelée) sur une scène. Doublon mort, pas une règle perdue. |
| `craft_ticks_for` | `ai_work_03/mod.rs:178` | `grep -rn "craft_ticks_for" src/` → **1 ligne** | Enveloppe de `work_time::craft_ticks`. `craft_hits_for` (même fichier, `:175`) est utilisée, celle-ci non. |
| `experience_per_action` | `ai_work_10/shepherd.rs:60` | `grep -rn "experience_per_action" src/` → **1 ligne** | `herder::XP_PER_ACTION` sous un autre nom ; le berger ne s'en sert pas (il ne paie pas d'XP, voir §2.1 `EXP_PER_HARVEST`). |

### 2.3 Refus dont la condition n'est jamais évaluée

Mesuré, **négatif** : pour les quatorze enums `*Refusal` des modules (`ai_work_01/state.rs:181`,
`02:233`, `03:139`, `04/states.rs:188`, `05/crafting_shop.rs:402` et `:485`, `05/state.rs:156`,
`06:148`, `07:187`, `08:378`, `09:212`, `10:324`, `11:212`, `12:200`), chaque variante est
référencée (`Enum::Variante`) au moins deux fois dans l'arbre. **Aucune variante orpheline.**
Réserve honnête : ce comptage couvre les constructions **et** les `match`, pas seulement les
constructions ; je n'ai donc pas prouvé que chaque message est atteignable, seulement qu'aucune
variante n'est du code mort.
`grep -o "::[A-Z][A-Za-z0-9_]*"` sur tout `src/`, comptage, puis comparaison aux variantes
déclarées : zéro variante à usage unique. Je n'ai donc pas reproduit ici la forme du bug
`ai_work_03` sur les fours non chargés — mais j'ai trouvé la même **forme** sur des règles, pas
sur des refus (§1 #7, #8, #9, #6).

---

## 3. Ce que je n'ai pas établi

- **Rien de compilé, rien de testé.** Aucun `cargo`, aucun `git`. Les neuf divergences sont des
  lectures de source, pas des comportements observés en jeu.
- **`walkToBuilding` : les 10 sites hors modules sont recensés, la correction n'est pas faite.**
  `grep -rn "is_living_at_site"` sur `ai/`, `ai_gather/`, `entity_ai/` rend 13 lignes : une
  définition (`ai/facts.rs:59`), deux tests (`ai/facts.rs:864-865`) et 10 appels. Six d'entre
  eux sont des `walkToBuilding` et devraient passer à 4 : `ai/worker.rs:796` (Java
  `:1093` `checkForToolOrWeapon`), `ai/worker.rs:1217` (Java `:637-640`),
  `ai/builder.rs:484` (`EntityAIStructureBuilder.java:146-149`), `ai/composter.rs:263`
  (`EntityAIWorkComposter.java:141` et `:207`), `ai_gather/mod.rs:538` et
  `ai_gather/facts.rs:837` (les deux `at_hut`). Quatre sont des `walkToWorkPos` et sont
  **justes à 7** : `ai/worker.rs:1116` (Java `:1232`), `ai/worker.rs:1239` (Java `:300`),
  `ai/composter.rs:328` et `:356` (Java `:269` et `:303`). C'est le nom de la fonction Java
  appelée qui tranche, jamais le chiffre.
- **Frontière `<=` vs `<` : je ne sais pas si elle est observable.** Sur des positions de bloc
  entières, `dist_sqr <= 16` et `dist <= 4` coïncident ; c'est à la borne exacte que les deux
  copies divergent, et je n'ai pas de test qui montre un citoyen à exactement 4,0 blocs.
- **`FUEL_REQUEST_MIN` (#18) et la taille de la demande de fleurs (#19)** : la pièce manquante
  est dans `crate::requests` / l'appelant, que je n'ai pas audité au-delà de la présence de
  `min_count` (`requests/request.rs:126-181`). Un `min` par défaut à 1 dans le constructeur
  rendrait les deux copies correctes ; un défaut à `count` les rendrait fausses.
- **Je n'ai pas comparé les tables de cibles métier par métier** (une ligne Java ↔ une ligne du
  port) pour les douze modules : je n'ai suivi que les constantes homonymes, les fonctions de
  règle homonymes et les cibles dont la cadence apparaît dans plusieurs modules. Une cible
  écrite en littéral dans un seul module (`ai_work_07/nether.rs:58` `TICK_DELAY = 40`,
  `ai_work_02/crusher.rs:46` `TICK_DELAY = 40`) n'a pas été confrontée à sa ligne Java ; les
  deux valent 40 mais je n'ai pas prouvé que c'est la même règle.
- **`ai_work_08/florist.rs:72` `BASE_XP_GAIN = 0.5`** est déclaré et non lu **exprès** : le port
  documente que Java le déclare et ne le lit pas non plus. Je l'ai laissé hors du tableau des
  défauts ; je ne l'ai pas vérifié ligne par ligne dans `EntityAIWorkFlorist.java` au-delà du
  `grep`, qui ne montre que la déclaration `:65`.
- **Aucune correction appliquée**, comme demandé. Les seules écritures de cette mission sont
  `AUDIT_DOUBLONS.md` (ce fichier) et deux fichiers de travail dans `/tmp/audit/`
  (`consts.txt`, `wc2.txt`) — rien sous `src/`.

---

## 4. Reproductibilité

Les comptages de §2 se refont avec un dictionnaire d'occurrences construit une fois, pas avec
682 `grep -r` imbriqués (le premier essai a dépassé le timeout) :

```sh
cd /workspace/port-minecolonies/src
find . -name '*.rs' > /tmp/audit/files.txt
cat $(cat /tmp/audit/files.txt) | tr -c 'A-Za-z0-9_\n' ' ' | tr ' ' '\n' \
  | grep -E '^[A-Za-z_][A-Za-z0-9_]*$' | sort | uniq -c > /tmp/audit/wc2.txt
# puis, pour un nom donné : awk -v n=NOM '$2==n{print $1}' /tmp/audit/wc2.txt
```

Attention : un nom déclaré dans **plusieurs** modules (c'est le cas de `BASE_XP_GAIN`) est
masqué par un comptage global — `ai_work_03::BASE_XP_GAIN` paraît vivant parce que
`ai_work_02::BASE_XP_GAIN` l'est. Le comptage doit se faire **par module**, ce que fait §2.1.
