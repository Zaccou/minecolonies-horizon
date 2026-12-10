# AUDIT — règles portées deux fois avec des valeurs divergentes

**mesure du 10/12/2026 sur bureau/integration, commit 95b2f7835fd586268e8c43a55f2db64c88374054**
**Portée.** `src/ai_work_01` … `src/ai_work_12`, avec les modules qu'ils empruntent
(`crate::ai`, `crate::ai_build`, `crate::ai_gather`, `crate::ai_work_09::herder`).
`ai_work_13` existe aujourd'hui mais reste hors portée d'origine ; ses copies sont signalées
comme telles quand elles apparaissent (#22, #23), pas auditées.
**Java de référence.** `/workspace/minecolonies-src/src/main/java/com/minecolonies/`, relu
ligne par ligne pour chaque ligne du tableau §1.
**Méthode.** Aucun build. Lecture seule sur l'arbre fusionné (ce worktree, dont le HEAD est
le commit ci-dessus, vérifié par `git rev-parse HEAD` via `ssh deb`) ; seule écriture dans le
dépôt : ce fichier. La commande qui produit chaque ligne du tableau est celle de §4 appliquée
au nom de la règle (`grep -rn` dans le module, puis dans `src/` entier), et chaque case
Module A / Module B porte le `fichier:ligne` d'aujourd'hui, pas celui du 23/11.

**Ce que je cherche.** Une règle du Java portée à deux endroits avec des valeurs qui divergent,
et — quand le Java tranche — laquelle des deux copies est fausse.

**Vocabulaire des verdicts.** `DIVERGENT` = une copie contredit le Java. `CORRIGE` = la
divergence mesurée le 23/11 n'existe plus dans l'arbre du jour : copie payée, supprimée ou
alignée, avec le ticket fusionné qui l'a fait quand `bureau show` le nomme ; le résidu
éventuel (effet en jeu non branché) est écrit dans la ligne et en §3, pas caché sous le
verdict. `DEUX REGLES` = deux valeurs différentes, mais deux lignes Java différentes : ce
n'est pas un défaut. `A VERIFIER` = le Java tranche mais la pièce qui manque est hors module.
`IDENTIQUE` = la règle est dupliquée sans divergence de valeur (risque d'entretien, pas de
défaut) : je le marque pour que la duplication ne se perde pas, pas pour l'accuser.

---

## 1. Tableau des paires

| # | Règle | Module A (`fichier:ligne`, valeur) | Module B (`fichier:ligne`, valeur) | Ce que le Java dit | Verdict |
| ---: | --- | --- | --- | --- | --- |
| 1 | `walkToBuilding()` — à quelle distance on est « à la hutte » | `BUILDING_REACH_DIST = 4` canonique : `ai/worker.rs:108` ; alias + sites : `ai_work_06/mod.rs:131` et `:552`, `ai_work_07/mod.rs:101` et `:537`, `ai_work_10/facts.rs:73` et `:83` | Les 11 anciens sites à 7 passent à 4 inclusif : `ai_work_09/mod.rs:421-423`, `ai_work_09/facts.rs:643-645`, `ai_work_11/mod.rs:464-466`, `ai_work_11/facts.rs:524-526`, `ai_work_12/mod.rs:667`, `ai_gather/mod.rs:490`, `ai_gather/facts.rs:834-836`, `ai/builder.rs:501`, `ai/composter.rs:263`, `ai/worker.rs:2104` et `:2528`. Les usages restants de `WOKR_IN_BUILDING_DIST = 7` (`ai/worker.rs:114`) sont des `walkToWorkPos` : `ai/worker.rs:2426`, `:2555`, `ai/composter.rs:328`, `:356`, `ai_work_07/mod.rs:545`, `ai_work_11/facts.rs:538` | `EntityNavigationUtils.java:20` `BUILDING_REACH_DIST = 4` ; `:123` `walkToBuilding → walkToPosInBuilding(…, BUILDING_REACH_DIST)` ; `AbstractEntityAIBasic.java:800-808` `walkToWorkPos → WOKR_IN_BUILDING_DIST` (7, `EntityNavigationUtils.java:25`) | **CORRIGE** — T-0107 (une seule distance) + T-0118 (les deux derniers sites, builder/composter). Les sites à 7 restants sont la portée de travail, pas la hutte |
| 2 | `walkToBuilding()` — frontière d'arrivée | `ai_work_06/mod.rs:552`, `ai_work_07/mod.rs:537`, `ai_work_10/facts.rs:83`, tous via `is_within_reach` inclusif | `ai/facts.rs:67-68` `Pos::is_within_reach` = `dist_sqr <= range²`, employé par les sites du #1 ; `is_living_at_site` strict subsiste en `ai/facts.rs:58-59` mais hors `walkToBuilding` (animaux/objets : `ai_work_09/herder.rs:171`, `:182`). Test de borne : accepté à 4 pile (`ai/facts.rs:1025`), refusé en strict (`:1021`) | `EntityNavigationUtils.java:72` (et `:168`) `BlockPosUtil.dist(pos, désiré) <= distToDesired`. `isLivingAtSite` (`EntityUtils.java:301-305`) est **une autre** fonction, que le port garde en `ai/facts.rs:58-59` pour ses usages propres | **CORRIGE** — T-0107 (une seule borne inclusif) ; T-0130 pour les deux `walkToWorkPos` du composteur à 7 inclusif (`ai/composter.rs:328`, `:356`) |
| 3 | Cadence de la cible `INVENTORY_FULL` | `ai_build/crafter.rs:935` → **20** (commentaire `:926-929`, « the rate is Java's (`:226`), not 1 ») | `ai_work_04/smelter.rs:850` → `TICKS_SECOND` ; `ai/worker.rs:2185` → **20** | `AbstractEntityAIBasic.java:226` : `new AITarget(INVENTORY_FULL, this::dumpInventory, 20)` | **CORRIGE** — T-0108. Test croisé des trois tables à 20 : `ai_build/crafter.rs:1553-1621` |
| 4 | Cadence de `GATHERING_REQUIRED_MATERIALS` | `ai_build/crafter.rs:946` → **20** (commentaire `:937-940`) | `ai_work_04/smelter.rs:860` → `TICKS_SECOND` ; `ai/worker.rs:2221` → **20** | `AbstractEntityAIBasic.java:242` : `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)` | **CORRIGE** — T-0108, même test (`ai_build/crafter.rs:1553-1621`) |
| 5 | XP d'une extraction de four (`BASE_XP_GAIN = 5`) | payé : `ai_work_02/smelter.rs:66` (= 5,0) lu à `:340` `experience += BASE_XP_GAIN` ; `ai_work_11/cook.rs:116` (= 2,0, autre classe, voir #12) lu à `:568` | **déclaré, jamais lu** : `ai_work_04/smelter.rs:73` (= 5,0) — `grep` de `experience`/`xp` dans `ai_work_04` : seules la doc `:47`, `:71` et la déclaration `:73` ; **supprimés par T-0131** : `ai_work_03` et `ai_work_05` (`grep BASE_XP_GAIN` dans ces deux modules : aucune ligne) ; **absent** : `ai_work_01` (`grep BASE_XP_GAIN`/`experience` : aucune ligne) | `EntityAIWorkSmelter.java:54` (= 5) lu à `:144` `addExperience(BASE_XP_GAIN)` — la classe d'`ai_work_04` ; `AbstractEntityAIRequestSmelter.java:56` (= 5) lu à `:622`, pour `ai_work_02`/`03`/`05` | **DIVERGENT** — résiduel : la copie d'`ai_work_04/smelter.rs:73` doit perdre sa copie ou la payer (payée comme `ai_work_02/smelter.rs:340`, ou supprimée comme celles de 03/05 par T-0131, qui signale celle-ci « à arbitrer », hors sa liste de 4) ; Java tranche à 5, `EntityAIWorkSmelter.java:54` lu `:144`. L'absence d'`ai_work_01` est inchangée |
| 6 | XP d'une action de métier (minerai cassé, crible) | rien à comparer côté A : `ai_work_02` ne porte que `BASE_XP_GAIN` (#5) | **constantes supprimées** : `grep -rn "ORE_BREAK_XP_GAIN\|SIFT_XP_GAIN" src/` → aucune ligne (déclarations du 23/11 en `ai_work_04/smelter.rs:77` et `ai_work_04/sifter.rs:80` disparues) ; aucun paiement 0,2 dans `ai_work_04` (`grep` de `0.2` et de `experience` : vide hors doc du #5) ; la valeur 0,2 vit dans le profil `jobs/kinds/mine.rs:291` (sifter) et `:325` (smelter) | `EntityAIWorkSmelter.java:109` `addExperience(0.2)` ; `EntityAIWorkSifter.java:211` `addExperience(0.2)` | **CORRIGE** — suppression par T-0131 (« payées ou supprimées »). Résidu §3 : aucun appelant de `citizen_handlers::experience::apply` mesuré dans `src/`, donc pas de paiement 0,2 branché depuis `ai_work_04` aujourd'hui |
| 7 | `AVERAGE_SATURATION` (seuil où l'on mange) | lu : `ai_work_11/cook.rs:103` (= 10,0) → `:172` `saturation <= AVERAGE_SATURATION` | **copie supprimée** : `grep AVERAGE_SATURATION` dans `ai_work_07` → aucune ligne de code (déclaration du 23/11 en `ai_work_07/nether.rs:120` disparue, T-0132) ; `check_heal` (`ai_work_07/nether.rs:664-676`) lit `LOW_SATURATION` (`:668`) et `FULL_SATURATION` (`:672`), jamais un seuil de repas ; aucune action de repas dans le module (`grep attempt_to_eat`/`fn eat` : seuls les commentaires `:562` et `:663`) | `CitizenConstants.java:43` = 10 ; `EntityAIWorkNether.java:469` `saturation < AVERAGE_SATURATION` → `:471` `attemptToEat()` ; `EntityAIWorkCook.java:423` (`<=`) | **CORRIGE** — suppression de la copie morte par T-0132. Résidu §3 : le seuil Java `:469` n'est branché par aucune action de repas dans `ai_work_07` aujourd'hui |
| 8 | `TEMPER` (tempérament rendu en nourrissant une monture) | lu : `ai_work_10/stablemaster.rs:583-584` `heal_amount` lit `HEAL_PERCENTAGE` | corrigé en lecture : `TEMPER = 3` en `ai_work_10/stablemaster.rs:94`, lu à `:578` — `feed_horse` (`:575-580`) rend `FedHorse { temper: TEMPER }` (struct `:561-567`), testé en `ai_work_10/tests.rs:990-992` | `EntityAIWorkStablemaster.java:524` `final int temper = 3;` appliqué à `:535-538` par `setTemper(getTemper() + temper)` | **CORRIGE** — T-0132 rend la valeur par `feed_horse`. Résidu §3 : le pas de production (`ai_work_10/stablemaster.rs:523-530`) enregistre `HerdAct::Fed { id, healed }` (défini en `ai_work_10/facts.rs:593`) sans appeler `feed_horse`, et la doc `:573-574` dit qu'aucun état de monture du port ne reçoit la valeur : `setTemper` est toujours sans effet en jeu |
| 9 | `LIMIT_TO_FEED_CHILDREN` (nourrir un petit le fait grandir) | déclaré et évalué : `ai_work_09/herder.rs:113` (= 10), seuil lu à `:534` | corrigé : `age_up_order` (`ai_work_09/herder.rs:533-535`) évalue `baby && secondary_skill >= LIMIT_TO_FEED_CHILDREN` ; `feed_animal` (`:542`) consigne l'ordre à `:575-576` via `record_age_up` (`ai_work_09/facts.rs:473-474`). Tests : seuil atteint oui, 9 non, adulte non (`ai_work_09/herder.rs:1211-1257`) | `AbstractEntityAIHerder.java:88` = 10, lu à `:548-551` `toFeed.ageUp(...)` | **CORRIGE** — T-0135 |
| 10 | `BUILDING_LEVEL_MULTIPLIER` (quota journalier) | `ai_work_02/facts.rs:660` → **16**, lu à `:627` | `ai_work_04/sifter.rs:75` → **64**, lu à `:90` | `BuildingCrusher.java:33` = 16 (formule `:95`) ; `BuildingSifter.java:22` = 64 (`:87`) | **DEUX REGLES** |
| 11 | `acceleration_ticks = (skill/10)*2` — quelle compétence | **secondaire** : `ai_work_01/furnace.rs:28-29`, `ai_work_02/facts.rs:486-487` (`skills.secondary`), `ai_work_03/furnace.rs:116-117` | **primaire** : `ai_work_04/smelter.rs:99-100` ; référencé par `ai_work_11/cook.rs:922` (doc) et `:1814` (test) | `AbstractEntityAIRequestSmelter.java:122` (surcharge) = compétence **secondaire** ; `AbstractEntityAIUsesFurnace.java:285` = **primaire**. Deux méthodes, deux compétences | **DEUX REGLES** |
| 12 | `BASE_XP_GAIN` d'une sortie de four | `ai_work_11/cook.rs:116` → **2,0** (lu à `:568`) | `ai_work_02/smelter.rs:66` → **5,0** (lu à `:340`) ; `ai_work_04/smelter.rs:73` → **5,0** (déclaré, cf. #5) ; copies `ai_work_03`/`05` supprimées par T-0131 (cf. #5) | `AbstractEntityAIUsesFurnace.java:55` = 2 (le cuisinier hérite) ; `AbstractEntityAIRequestSmelter.java:56` = 5 ; `EntityAIWorkSmelter.java:54` = 5 | **DEUX REGLES** |
| 13 | `DECIDING_DELAY` | `ai_work_07/beekeeper.rs:74` → **40** (lu à `:211` et `:381` ; cible `DECIDE` à **1** en `ai_work_07/beekeeper.rs:553-560`) | `ai_work_09/herder.rs:106` → **80** (cible `DECIDE` à `DECIDING_DELAY` en `ai_work_09/herder.rs:666-672`) | `EntityAIWorkBeekeeper.java:89` = 40, mais ses cibles sont des littéraux **1** (`:111-113`, `DECIDE` à `:112`) ; `AbstractEntityAIHerder.java:82` = 80, cible `:143` = `DECIDING_DELAY` | **DEUX REGLES** |
| 14 | `IDLE_RATE` | `ai_work_02/crusher.rs:53` → **1**, lu à `:74` | `ai_work_12/undertaker.rs:104` → `IDLE_RATE = REQUEST_DELAY` ; `REQUEST_DELAY = 60` en `ai/worker.rs:70` (asserté en `ai_work_12/undertaker.rs:878`) | `EntityAIWorkCrusher.java:50` = cible `IDLE → START_WORKING` à **1** ; `EntityAIWorkUndertaker.java:90` = `IDLE → START_WORKING` à `REQUEST_DELAY` | **DEUX REGLES** |
| 15 | `WORK_RATE` (états de travail du service) | `ai_work_12/healer.rs:102` → **20**, lu aux six cibles (`:495-536`) | `ai_work_12/undertaker.rs:101` → `WORK_RATE = STANDARD_DELAY` ; `STANDARD_DELAY = 5` en `ai/worker.rs:68` (asserté en `ai_work_12/undertaker.rs:877`) | `EntityAIWorkHealer.java:88-93` = 20 ; `EntityAIWorkUndertaker.java:91-96` = `STANDARD_DELAY` | **DEUX REGLES** |
| 16 | `MAX_PROGRESS_TICKS` | `ai_work_12/healer.rs:73` → `MAX_PROGRESS_TICKS = FREE_CURE_PROGRESS_TICKS` (= 30, `jobs/kinds/service.rs:91`), lu à `ai_work_12/healer.rs:386` | `ai_work_12/enchanter.rs:61` → **60**, lu à `:306` | `EntityAIWorkHealer.java:63` = 30 (lu `:412`) ; `EntityAIWorkEnchanter.java:73` = 60 (lu `:375`) | **DEUX REGLES** |
| 17 | `ACTIONS_UNTIL_DUMPING` | 1 : `ai_work_12/enchanter.rs:83`, `ai_work_02/crusher.rs:60`, `ai_work_01/smith.rs:40` (et `ai_work_11/cook.rs:119` sous le nom `ACTIONS_UNTIL_DUMP`, hors pair d'origine) ; 32 : `ai_work_09/planter.rs:89` (`ACTIONS_UNTIL_DUMP`) | 5 : `ai_work_07/beekeeper.rs:94` ; 50 : `ai_work_06/teacher.rs:66` | `AbstractEntityAICrafting.java:723-727` `getActionsDoneUntilDumping()` = 1 (`:726`) ; `CitizenConstants.java:166` `ACTIONS_UNTIL_DUMP` = 32 (défaut de `AbstractEntityAIBasic.java:425-428`, lu `:427`) ; `EntityAIWorkBeekeeper.java:118-122` = 5 (`:121`) ; `EntityAIWorkTeacher.java:200-204` = 50 (`:203`) | **DEUX REGLES** (quatre métiers, quatre lignes) |
| 18 | Minimum de la requête de carburant (`StackList(…, size, 1)`) | porté : `ai_work_03/furnace.rs:263` `FUEL_REQUEST_MIN = 1`, passé en `ai_work_03/smelter.rs:93-95` (`TradeAction::RequestFuel { size, min }`) | **perdu** : `ai_work_01/furnace.rs:132-135` `FuelCheck::Asked { amount }` (construit `:147-149`, sans `min`) et `ai_work_02/state.rs:186-191` `Need { item, count }` (`fuel()` `:203-208`, appelé en `ai_work_02/smelter.rs:206` et `:509` : pas de `min`) ; `crate::requests::Request::new` exige un `min_count` explicite (`requests/request.rs:145-159`, plafonné au compte) ; `grep Request::new` dans `ai_work_01`/`02`/`03` → aucune ligne | `AbstractEntityAIRequestSmelter.java:111` : `new StackList(possibleFuels, …, STACKSIZE * furnaces.size(), 1)` | **A VERIFIER** — inchangé : la moitié manquante est chez l'appelant qui convertira en `Request`, pas dans ces modules ; rien dans l'arbre mesuré ne dit s'il passera 1 ou le compte |
| 19 | Taille d'une demande de fleurs / rayon de recherche des abeilles | déclarés : `ai_work_07/beekeeper.rs:62` `NUM_OF_WANTED_FLOWERS = 16`, `:71` `HIVE_BEE_RADIUS = 22` | aucun lecteur de code : `Breeding::FlowersRequested` (`ai_work_07/beekeeper.rs:140`) ne porte pas de quantité (rendu à `:290`, commentaire `:289`) ; le fait `bees` (`ai_work_07/facts.rs:539`) est rempli par l'appelant (doc `:534-535` citant le rayon) ; `grep` des deux noms dans `src/` → déclarations et docs seules, plus un assert de profil (`jobs/kinds/bois.rs:259`, reach 22) | `EntityAIWorkBeekeeper.java:69` = 16 et `:84` = 22 ; requête créée à `:461-467` (`setCount(NUM_OF_WANTED_FLOWERS)` `:463`, total `:466`) ; `searchForAnimals` défini à `:587`, boîtes par ruche `:593-600` | **A VERIFIER** — inchangé : l'appelant peut recevoir les deux valeurs par un autre canal (le profil `jobs/kinds` porte le rayon), je ne l'ai pas trouvé dans `src/` |
| 20 | `DISTANCE_TO_BREED` | `ai_work_07/beekeeper.rs:68` → `i64` **10**, lu à `:254` | `ai_work_09/herder.rs:99` → `f64` **10.0**, lu à `:483` | `EntityAIWorkBeekeeper.java:79` = 10 (lu `:287`) ; `AbstractEntityAIHerder.java:76` = 10 (lu `:452`) | **IDENTIQUE** (types différents, valeurs d'accord) |
| 21 | Slots du four (`SMELTABLE_SLOT` / `FUEL_SLOT` / `RESULT_SLOT`) | `ai_work_01/facts.rs:30` (0), `:32` (1), `:34` (2) ; `ai_work_02/facts.rs:35`, `:37`, `:39` ; `ai_work_03/facts.rs:32`, `:34`, `:36` → `usize` 0/1/2 | `ai_work_04/smelter.rs:86` (`RESULT_SLOT = 2`), `:88` (0), `:90` (1) → `u32`, mêmes valeurs ; aucun lecteur de code dans `ai_work_04` (`grep SLOT` dans le module : commentaires `:51-52` et `:966` seuls) | `api/util/constant/Constants.java` : `RESULT_SLOT` 2 (`:118`), `SMELTABLE_SLOT` 0 (`:123`), `FUEL_SLOT` 1 (`:128`) | **IDENTIQUE** (mêmes valeurs ; la copie de `ai_work_04` est toujours morte, cf. §2) |
| 22 | `STACKSIZE = 64` | `ai_work_01/mod.rs:134`, `ai_work_02/facts.rs:33`, `ai_work_03/facts.rs:39`, `ai_work_04/smelter.rs:84`, `ai_work_05/crafting_shop.rs:94`, `ai_work_11/mod.rs:125` | `ai/composter.rs:66`, `ai_build/materials.rs:53`, `ai_gather/farmer.rs:73` ; plus `ai_work_13/mod.rs:79`, hors portée d'origine | `api/util/constant/Constants.java:23` = 64 | **IDENTIQUE** (aucun domicile unique) |
| 23 | `TICKS_SECOND = 20` | dix modules `ai_work_*` : `01/mod.rs:125`, `02/facts.rs:30` (+ ré-export `02/mod.rs:95`), `03/mod.rs:110`, `04/mod.rs:122`, `05/mod.rs:116`, `06/mod.rs:116`, `07/mod.rs:86`, `09/mod.rs:122`, `11/mod.rs:120`, `12/mod.rs:98` | `ai_gather/mod.rs:93` ; plus, hors portée d'origine : `ai_work_13/mod.rs:71` et `ai_study/mod.rs:91` (`Constant<u32>`) | `api/util/constant/Constants.java:21` = 20 | **IDENTIQUE** |
| 24 | `ONE_HUNDRED_PERCENT = 100` | `ai_work_04/sifter.rs:72` (= 100, lu à `:218`) | `ai_work_09/herder.rs:148` (= 100, lu à `:265`) ; troisième copie `HUNDRED_PERCENT_CHANCE = 100` en `ai_work_10/shepherd.rs:56`, et `ai_work_10/rabbit.rs:58` lit la copie du berger-porcher (`ai_work_09`) | `api/util/constant/Constants.java:50` = 100 ; `EntityAIWorkShepherd.java:39` `HUNDRED_PERCENT_CHANCE = 100` | **IDENTIQUE** |

**Bilan.** 24 paires examinées : **1 DIVERGENT**, 8 CORRIGE, 8 DEUX REGLES, 2 A VERIFIER, 5 IDENTIQUE. (Recompté depuis le tableau ci-dessus : 1 + 8 + 8 + 2 + 5 = 24.)

Note page `/port` : son compteur (regex `\|\s*\*\*(DIVERGENT|DEUX REGLES|A VERIFIER|IDENTIQUE)\*\*` sur ce fichier) ne connaît pas `CORRIGE` ; elle affichera donc 1 divergent et 16 paires classées sur 24. C'est le script qui vieillit — hors périmètre de cette mesure, je n'y touche pas.

### Ce qui reste de plus grave

1. **L'XP d'extraction de four, copie `ai_work_04` toujours morte (#5).** Sur les six copies du 23/11, `ai_work_03` et `ai_work_05` ont été supprimées (T-0131) et `ai_work_02` paie toujours (`smelter.rs:340`), mais `ai_work_04/smelter.rs:73` déclare toujours `BASE_XP_GAIN = 5.0` sans aucun lecteur dans le module, et `ai_work_01` est toujours absent. Java tranche : `EntityAIWorkSmelter.java:54` lu à `:144`. C'est la seule divergence restante du tableau.
2. **`min` de carburant perdu et demande de fleurs sans quantité (#18, #19).** Les structures de sortie d'`ai_work_01` (`Asked { amount }`, `furnace.rs:132-135`) et d'`ai_work_02` (`Need { item, count }`, `state.rs:186-191`) n'ont pas de champ `min`, alors que `Request::new` l'exige (`requests/request.rs:145-159`) ; et `Breeding::FlowersRequested` (`beekeeper.rs:140`) ne porte pas les 16 fleurs de `NUM_OF_WANTED_FLOWERS` (`:62`). Dans les deux cas, la pièce qui trancherait est chez l'appelant, non mesurée ici.
3. **Les corrigés par suppression ou par lecture ne sont pas tous branchés en jeu (#6, #7, #8).** Aucun paiement 0,2 dans `ai_work_04`, aucune action de repas dans `ai_work_07`, et `setTemper` toujours sans effet faute d'appelant de production de `feed_horse` et d'état de monture. Le tableau le dit ligne par ligne ; §3 détaille ce qui reste à brancher.

---

## 2. Règles déclarées mais jamais lues

Méthode : pour chaque constante et chaque fonction `pub` des douze modules, comptage des
occurrences **dans son propre module**, commentaires de documentation exclus quand ils sont
la seule trace, puis vérification qu'aucun autre module ne l'importe. Recompté le 10/12/2026
sur l'arbre ci-dessus (§4 donne les commandes).

### 2.1 Constantes

| Constante | Déclaration | `grep` exact qui le montre | La règle est-elle branchée autrement ? |
| --- | --- | --- | --- |
| `TEMPER = 3` | `ai_work_10/stablemaster.rs:94` | `grep -n "TEMPER" src/ai_work_10/stablemaster.rs` → déclaration `:94` + lecture `:578` (+ test `ai_work_10/tests.rs:992`) | La valeur est rendue par `feed_horse` (T-0132), mais le pas de production ne l'appelle pas et aucun état de monture ne la reçoit (#8, §3). **Lue, non appliquée.** |
| `LIMIT_TO_FEED_CHILDREN = 10` | `ai_work_09/herder.rs:113` | `grep -n "LIMIT_TO_FEED_CHILDREN" src/ai_work_09/herder.rs` → déclaration + évaluation `:534` + tests `:1207-1251` | Oui, depuis T-0135 (#9) : `feed_animal` consigne l'ordre à `:575-576`. |
| `AVERAGE_SATURATION = 10.0` | `ai_work_11/cook.rs:103` (copie `ai_work_07/nether.rs` supprimée par T-0132) | `grep -rn "AVERAGE_SATURATION" src/ai_work_07/` → aucune ligne | Non côté Nether : aucune action de repas dans `ai_work_07` (#7, §3). Côté cook, toujours lue à `:172`. |
| `BASE_XP_GAIN = 5.0` | `ai_work_04/smelter.rs:73` (copies `ai_work_03`/`05` supprimées par T-0131) | `grep -rn "BASE_XP_GAIN" src/ai_work_04/` → doc `:47`, `:71` + déclaration `:73`, aucun calcul ; `ai_work_02/smelter.rs:340` paie la sienne | Non pour `ai_work_04` (#5). **Faux** pour la copie restante. |
| `ORE_BREAK_XP_GAIN = 0.2` | — (déclaration du 23/11 en `ai_work_04/smelter.rs:77` supprimée par T-0131) | `grep -rn "ORE_BREAK_XP_GAIN" src/` → aucune ligne | La valeur vit en profil (`jobs/kinds/mine.rs:325`) sans appelant mesuré de `citizen_handlers::experience::apply` dans `src/` (§3). |
| `SIFT_XP_GAIN = 0.2` | — (déclaration du 23/11 en `ai_work_04/sifter.rs:80` supprimée par T-0131) | `grep -rn "SIFT_XP_GAIN" src/` → aucune ligne | Idem : profil `jobs/kinds/mine.rs:291`, aucun appelant mesuré (§3). |
| `FUEL_SLOT` / `SMELTABLE_SLOT` / `RESULT_SLOT` | `ai_work_04/smelter.rs:86`, `:88`, `:90` | `grep -rn "SLOT" src/ai_work_04/` → commentaires (`smelter.rs:51-52`, `:966`) et doc de `facts.rs` seuls, aucun code | Oui, partiellement : `ai_work_04` lit des champs `Furnace { smeltable, fuel, result }` et n'a pas besoin des trois constantes. Duplication morte inchangée (#21), pas règle perdue. |
| `ORE_LIST = "ores"` | `ai_work_04/smelter.rs:75` | `grep -rn "ORE_LIST" src/ai_work_04/` → doc `:74` + déclaration `:75` (2 lignes) | Non branchée : l'id du module de minerai n'est lu par personne. Inchangé. |
| `SCHOOL_MAX_LEVEL = 5` | `ai_work_05/mod.rs:126` | `grep -rn "SCHOOL_MAX_LEVEL" src/` → **1 ligne** | Non : aucun plafond de niveau d'école lu dans ce module. `BuildingSchool.java:37` (lu `:71`). Inchangé. |
| `PAST_TIME = 6000` | `ai_work_12/enchanter.rs:80` | `grep -rn "PAST_TIME" src/ai_work_12/` → déclaration seule | **Oui** : la règle passe par le fait `trade.past_six_thousand` (`ai_work_12/enchanter.rs:112`, `ai_work_12/facts.rs:84`). Constante morte, règle branchée — je ne l'accuse pas. Inchangé. |
| `LEASH_RESTRICT_RANGE = 3` | `ai_work_10/stablemaster.rs:108` | `grep -rn "LEASH_RESTRICT_RANGE" src/` → **1 ligne** | Non, mais ce n'est pas une divergence entre copies : aucun module A/B au tableau §1 pour cette constante. |
| `STACKLIST_REQUEST_COUNT = 8` / `STACKLIST_REQUEST_MIN = 4` | `ai_work_10/stablemaster.rs:112`, `:114` | `grep -rn "STACKLIST_REQUEST" src/` → 2 lignes, les déclarations | Idem : aucune lecture mesurée, pas une paire du tableau §1. |
| `NUM_OF_WANTED_FLOWERS = 16` / `HIVE_BEE_RADIUS = 22` | `ai_work_07/beekeeper.rs:62`, `:71` | `grep -rn "NUM_OF_WANTED_FLOWERS\|HIVE_BEE_RADIUS" src/` → déclarations + docs seules, plus un assert de profil (`jobs/kinds/bois.rs:259`) | Non retrouvé dans le module : la demande de fleurs sort sans quantité (`Breeding::FlowersRequested`, `beekeeper.rs:140`). **A VERIFIER** (#19). |
| `EXP_PER_HARVEST = 5.0` / `XP_PER_LOOT = 0.2` | `ai_work_07/beekeeper.rs:65`, `ai_work_07/nether.rs:106` | `grep -rn "EXP_PER_HARVEST" src/ai_work_07/` → doc + déclaration (2 lignes) ; idem `XP_PER_LOOT` (doc `nether.rs:407` + déclaration `:106`) | Partiellement : le profil `jobs/kinds/bois.rs:127` porte `EXP_PER_HARVEST`, mais `ai_work_07` ne lit aucun des deux montants. Incohérence de famille plus que valeur fausse. Inchangé sur le fond. |
| `EXPECTED_BUILDING` | `ai_work_10/rabbit.rs:169` | `grep -rn "EXPECTED_BUILDING" src/` → **1 ligne** | Ce n'est pas une règle mais une chaîne `fichier:ligne` de citation. Rien à brancher. Inchangé. |

### 2.2 Fonctions `pub` jamais appelées

Recomptage du jour : 1160 lignes `pub fn` dans `ai_work_01` … `ai_work_12` (fichiers
`tests.rs` exclus, méthodes incluses — méthode différente du comptage du 23/11, je donne
celle d'aujourd'hui, pas l'ancienne). Trois fonctions restent à exactement **1** occurrence
du mot exact dans `src/` entier (leur déclaration) :

| Fonction | Déclaration | `grep` | Ce que c'est |
| --- | --- | --- | --- |
| `arrived_at` | `ai_work_10/facts.rs:59` | mot exact dans `src/` → **1 ligne** | Enveloppe sur une scène, jamais appelée dans `src/`. Doublon mort, pas une règle perdue. Inchangé. |
| `craft_ticks_for` | `ai_work_03/mod.rs:178` | mot exact dans `src/` → **1 ligne** | Enveloppe de `work_time::craft_ticks`, jamais appelée dans `src/`. Inchangé. |
| `experience_per_action` | `ai_work_10/shepherd.rs:60` | mot exact dans `src/` → **1 ligne** | `herder::XP_PER_ACTION` sous un autre nom ; le berger ne s'en sert pas dans `src/`. Inchangé. |

### 2.3 Refus dont la condition n'est jamais évaluée

Recompté le 10/12/2026, **négatif** comme le 23/11 : les **15** enums `*Refusal` des douze
modules (`ai_work_01/state.rs:181`, `02/state.rs:233`, `03/state.rs:139`, `04/states.rs:188`,
`05/crafting_shop.rs:398` et `:481`, `05/state.rs:156`, `06/state.rs:148`, `07/state.rs:187`,
`08/state.rs:378`, `09/state.rs:212` et `09/plantation_specific/refusal.rs:32`,
`10/state.rs:324`, `11/state.rs:214`, `12/state.rs:200` — 274 variantes déclarées),
chaque variante est référencée (`Enum::Variante`) au moins deux fois dans l'arbre.
**Aucune variante à 0 ou 1 occurrence.**
Réserve honnête, inchangée : ce comptage couvre les constructions **et** les `match`, pas
seulement les constructions ; je n'ai donc pas prouvé que chaque message est atteignable,
seulement qu'aucune variante n'est du code mort.
`grep -o "::[A-Z][A-Za-z0-9_]*"` (comptage par mot exact sur `src/`), puis comparaison aux
variantes déclarées : zéro variante à usage unique. Je n'ai donc pas reproduit ici la forme
du bug `ai_work_03` sur les fours non chargés — mais j'ai trouvé la même **forme** au 23/11
sur des règles, pas sur des refus (§1 #5 restant, #6 et #7 en résidu).

---

## 3. Ce que je n'ai pas établi

- **Rien de compilé, rien de testé.** Aucun `cargo` (ticket `audit` : pas de compilation
  pour ce genre). Les verdicts sont des lectures de source et des comptages du 10/12/2026
  sur le commit de l'en-tête, pas des comportements observés en jeu. Les tests cités dans le
  tableau (bornes, cadences, `age_up`) sont lus, pas exécutés par moi.
- **`walkToBuilding` est corrigé dans l'arbre mesuré ; la preuve en jeu reste à faire.**
  `grep -rn "is_within_reach\|BUILDING_REACH_DIST"` rend les sites du #1 : les 11 anciens
  sites à 7 strict lisent 4 inclusif (T-0107, T-0118), et les sites à 7 restants sont des
  `walkToWorkPos` au sens Java (`AbstractEntityAIBasic.java:800-808` → `WOKR_IN_BUILDING_DIST`),
  à 7 inclusif depuis T-0130 pour le composteur. Reste non observé : un citoyen à exactement
  4,0 blocs en jeu — la borne `<=` vs `<` est prouvée en test unitaire
  (`ai/facts.rs:1021` strict refuse, `:1025` inclusif accepte), pas en partie réelle.
- **Les résidus des corrigés par suppression ou par lecture (#6, #7, #8) ne sont pas
  branchés en jeu à cette date.** Mesuré : aucun appelant de
  `citizen_handlers::experience::apply` dans `src/` hors doc/tests (les profils XP de
  `jobs/kinds` sont une bibliothèque non câblée à `ai_work_04`) ; aucune action de repas
  dans `ai_work_07` (le seuil Java `EntityAIWorkNether.java:469` reste sans branche) ;
  `feed_horse` n'a aucun appelant de production dans `src/` (seul `ai_work_10/tests.rs:990`
  l'appelle, le pas de production enregistre `HerdAct::Fed { id, healed }` en
  `stablemaster.rs:530`).
- **`FUEL_REQUEST_MIN` (#18) et la taille de la demande de fleurs / le rayon des abeilles
  (#19)** : la pièce manquante est dans l'appelant qui construit le `Request`
  (`requests/request.rs:145-159` exige un `min_count` explicite) ou qui remplit le fait
  `bees` (`ai_work_07/facts.rs:539`), que je n'ai pas audité au-delà de ces structures.
  `grep Request::new` dans `ai_work_01`/`02`/`03` ne rend rien : la conversion n'est pas
  dans ces modules.
- **Je n'ai pas comparé les tables de cibles métier par métier** (une ligne Java ↔ une ligne
  du port) pour les douze modules : je n'ai suivi que les constantes homonymes, les fonctions
  de règle homonymes et les cibles dont la cadence apparaît dans plusieurs modules. Une
  cible écrite en littéral dans un seul module n'a pas été confrontée à sa ligne Java.
- **`ai_work_08/florist.rs:74` `BASE_XP_GAIN = 0.5`** est toujours déclaré et toujours sans
  autre ligne dans son module (`grep BASE_XP_GAIN` dans `ai_work_08` → doc `:71` +
  déclaration `:74`) : le port documente que Java le déclare et ne le lit pas non plus. Je
  l'ai laissé hors du tableau des défauts comme le 23/11, et je ne l'ai pas re-vérifié ligne
  par ligne dans `EntityAIWorkFlorist.java` aujourd'hui : **non mesuré côté Java**.
- **Aucune correction de code appliquée par cette mission**, comme demandé pour un audit :
  la seule écriture dans le dépôt est `AUDIT_DOUBLONS.md` (ce fichier) ; les mesures brutes
  sont des fichiers temporaires hors dépôt, rien sous `src/`.

---

## 4. Reproductibilité

Les comptages de §2 se refont depuis l'hôte (`ssh deb`), sur l'arbre fusionné — pas sur
`~/opencode-server/workspace/port-minecolonies` resté sur `master` :

```sh
# commit mesuré (doit rendre 95b2f7835fd586268e8c43a55f2db64c88374054) :
ssh deb 'git -C /home/zaccou/opencode-server/workspace/bureau-wt/port-horizon/T-0164 rev-parse HEAD'
# occurrences d'un nom dans son module, puis dans src/ entier :
ssh deb 'grep -rn "NOM" /home/zaccou/opencode-server/workspace/bureau-wt/port-horizon/T-0164/src/ai_work_XX/'
ssh deb 'grep -rn "NOM" /home/zaccou/opencode-server/workspace/bureau-wt/port-horizon/T-0164/src/'
# côté Java :
grep -n "NOM" /workspace/minecolonies-src/src/main/java/com/minecolonies/<chemin>/<Fichier>.java
```

Pour §2.2 et §2.3, les comptages par mot exact (`\bNOM\b`) et par `::Variante` se refont
avec un petit script Python sur l'arbre (regex sur chaque `*.rs`), pas avec des `grep -r`
imbriqués répétés. Tickets cités (`bureau show`, depuis le worktree) : T-0107, T-0118 et
T-0130 (`walkToBuilding`), T-0108 (cadences), T-0131 (XP mortes), T-0132 (temper/saturation),
T-0135 (nourrir les petits) — tous `merged` à la date de mesure.

Attention : un nom déclaré dans **plusieurs** modules (c'est le cas de `BASE_XP_GAIN`) est
masqué par un comptage global — `ai_work_04::BASE_XP_GAIN` paraît vivant parce que
`ai_work_02::BASE_XP_GAIN` l'est. Le comptage doit se faire **par module**, ce que fait §2.1,
et c'est pour cela que le #5 reste divergent alors que le nom est vivant ailleurs.
