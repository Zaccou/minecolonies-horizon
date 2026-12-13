# AUDIT — doublons de règles re-mesurés sur l'arbre du jour

**Mesure du 13/12/2026 sur `e8bf81f33265` (base du ticket T-0375).**
**Provenance.** Re-mesure des lignes #10 à #19 de la photo du 11/12/2026
(`AUDIT_DOUBLONS.md` à la racine, base `45ac2068`) : les 8 verdicts `DEUX REGLES`
(#10–#17) et les 2 `A VERIFIER` (#18, #19). Les 14 autres paires de la photo ne sont
pas re-mesurées ici.
**Java de référence.** `/workspace/minecolonies-src/src/main/java/com/minecolonies/`,
relu pour chaque ligne du tableau.
**Méthode.** Pour chaque nom de règle : `grep` dans le module puis dans `src/` entier,
chaque site classé vivant (lu par un chemin de production : action enregistrée sur une
machine tickée, ou consommateur dans `ai/worker.rs` / `wire_tick/`) ou mort (déclaration,
commentaire, chaîne catalogue ou test seulement). Aucun build.

**Règle de verdict (ticket T-0375).** `DEUX REGLES` = les deux valeurs sont employées,
chacune sur son chemin. `IDENTIQUE` = les deux disent la même chose (garder, ne pas
dédupliquer). `DIVERGENT` = elles ne disent pas la même chose ; c'est le seul verdict
qui mérite une suite, et la ligne la nomme. `FERME` = le doublon n'existe plus : la
ligne est retirée et dite en « ce qui a bougé ».

---

## 1. Tableau re-mesuré (base `e8bf81f33265`)

| # | Règle | Site A (aujourd'hui) | Site B (aujourd'hui) | Site vivant (appelant de production) | Site mort | Verdict du jour |
| ---: | --- | --- | --- | --- | --- | --- |
| 10 | `BUILDING_LEVEL_MULTIPLIER` (quota journalier) | `ai_work_02/facts.rs:660` → **16**, lu à `facts.rs:627` dans `max_daily_quantity` (`:622`). Java : `BuildingCrusher.java:33` = 16, formule `:95` | `ai_work_04/sifter.rs:79` → **64**, lu à `sifter.rs:94` dans `max_daily_quantity` (`:88`). Java : `BuildingSifter.java:22` = 64, formule `:87` | Valeur tamis portée par le champ `SiftFacts.max_daily_quantity` (défaut `ai_work_04/facts.rs:179` = 64), lu à `sifter.rs:181`, `:186`, `:221` ; machine tickée à `ai/worker.rs:2280-2281`. Crusher : aucun appelant de production (`facts.rs:982-985`, tests seuls) | Les deux constantes comme sites : fonctions appelées en test seulement (crusher `facts.rs:622`, tamis `sifter.rs:402-407`) ; le champ tamis n'est alimenté par la formule à **aucun** niveau (aucun écrivain de production hors `Default`) | **DIVERGENT** — suite : alimenter `SiftFacts.max_daily_quantity` depuis `sifter::max_daily_quantity(niveau)` à la synchro du poste Sifter (`wire_tick/citizen.rs:1082` aujourd'hui ne pose que `at_building` et les compétences). Côté crusher, rien à brancher : en Java même, `getMaxDailyQuantity` (`BuildingCrusher.java:88`) n'a aucun lecteur AI — seul `EntityAIWorkSifter.java:99` lit celui du tamis |
| 11 | `acceleration_ticks = (skill/10)*2` — quelle compétence | **Secondaire** : `ai_work_01/furnace.rs:28`, `ai_work_02/facts.rs:486`, `ai_work_03/furnace.rs:116`. Java : `AbstractEntityAIRequestSmelter.java:122` (compétence secondaire) | **Primaire** : `ai_work_04/smelter.rs:103` (`ACCELERATION_PER_TEN_LEVELS` `:97`). Java : `AbstractEntityAIUsesFurnace.java:285` (compétence primaire) | Secondaire : `ai_work_01` `accelerate_action` (`furnace.rs:668`, enregistrée `:623`) écrit `memory.accelerate` via `:681` ; `ai_work_02` `accelerate_furnaces` (`smelter.rs:219`, événement enregistré `:131`) ; `ai_work_03` `accelerate_furnaces` (`smelter.rs:111`) appelée à `:670` par l'action enregistrée `:602`. Primaire : **aucun** — événement stub `Action::Run(|_, _| None)` à `ai_work_04/smelter.rs:824-829`, stub du cook `accelerate_action` rendant `None` à `ai_work_11/cook.rs:926-928` (enregistré `:962-965`) | La fonction primaire `ai_work_04/smelter.rs:103` (tests seuls : `smelter.rs:901-904`, `cook.rs:1902`) ; `barrel_acceleration_ticks` (`ai/composter.rs:134`) sans appelant de production non plus | **DIVERGENT** — suite : brancher `acceleration_ticks(primary)` dans les événements `accelerateFurnaces` d'`ai_work_04` (`smelter.rs:824`) et du cook (`cook.rs:926`) ; la compétence primaire est déjà copiée dans les faits (`ai/worker.rs:2300`), seul l'événement manque |
| 12 | `BASE_XP_GAIN` d'une sortie de four | `ai_work_11/cook.rs:116` → **2,0**, lu à `cook.rs:641` (`serve_food_to_citizen`) et `:703` (`serve_food_to_player`). Java : `AbstractEntityAIUsesFurnace.java:55` = 2 | `ai_work_02/smelter.rs:66` → **5,0**, lu à `smelter.rs:340` dans `retrieve_product` (`:311`, action enregistrée `:80`) ; `ai_work_04/smelter.rs:73` → **5,0**, payé à `smelter.rs:693`. Java : `AbstractEntityAIRequestSmelter.java:56` = 5, `EntityAIWorkSmelter.java:54` = 5 lu à `:144` | Les trois lectures ci-dessus, sur les chemins de production du cook (serve), du fondeur `ai_work_02` et du fondeur `ai_work_04` (machine tickée `ai/worker.rs:2280-2281` et branche Smelter) | Aucun pour les valeurs. Nuance : `extraction().xp` (`cook.rs:566-568`) n'est lu qu'en test (`:1066`) — l'appelant de production `cook.rs:871` ne prend que `.actions` ; l'XP du cook vit par les deux lectures directes `:641`/`:703` | **DEUX REGLES** |
| 13 | `DECIDING_DELAY` | `ai_work_07/beekeeper.rs:74` → **40**, lu à `beekeeper.rs:218` (dans `decide_delay` `:213`) et `:391` (`prepare_for_herding`) ; cible `DECIDE` au littéral **1** (`beekeeper.rs:569-577`). Java : `EntityAIWorkBeekeeper.java:89` = 40, lu à `:163` et `:202`, cibles littéraux 1 (`:111-112`) | `ai_work_09/herder.rs:108` → **80**, lu à `herder.rs:332` (`breed_time_out -= DECIDING_DELAY`) ; cible `DECIDE` à `DECIDING_DELAY` (`herder.rs:752-758`). Java : `AbstractEntityAIHerder.java:82` = 80, cible `:143` | Apiculteur : `decide_delay` appelée à `beekeeper.rs:406` dans `decide_what_to_do` (`:404`, action `decide_action` `:542`) ; éleveur : cible enregistrée par `herder::register`, appelée depuis `ai_work_09/mod.rs:265` | Aucun | **DEUX REGLES** |
| 14 | `IDLE_RATE` | `ai_work_02/crusher.rs:53` → **1**, lu à `crusher.rs:74` (`register`). Java : `EntityAIWorkCrusher.java:50` (cible `IDLE → START_WORKING` à 1) | `ai_work_12/undertaker.rs:104` → `= REQUEST_DELAY` (60, `ai/worker.rs:87`). Java : `EntityAIWorkUndertaker.java:90` (`REQUEST_DELAY`) | Crusher : `register` `crusher.rs:74`. Croque-mort : la règle vit par `ServiceTrade::idle_rate()` (`ai_work_12/mod.rs:173-182`, bras Undertaker → `worker::REQUEST_DELAY` à `:179`), consommée à `mod.rs:346` (transition `IDLE`) | La constante `undertaker.rs:104` (assert de test seul, `undertaker.rs:878`) | **DEUX REGLES** |
| 15 | `WORK_RATE` (états de travail du service) | `ai_work_12/healer.rs:106` → **20**, lu aux six cibles du `register` (`healer.rs:501-542`). Java : `EntityAIWorkHealer.java:88-93` = 20 | `ai_work_12/undertaker.rs:101` → `= STANDARD_DELAY` (5, `ai/worker.rs:85`), lu au `register` (`undertaker.rs:352-397`). Java : `EntityAIWorkUndertaker.java:91-96` = `STANDARD_DELAY` | Les deux `register`, appelés par le registre commun `ai_work_12` dont les machines sont tickées par `ai/worker.rs` pour les métiers de service | Aucun | **DEUX REGLES** |
| 16 | `MAX_PROGRESS_TICKS` | `ai_work_12/healer.rs:77` → `= FREE_CURE_PROGRESS_TICKS` (30, `jobs/kinds/service.rs:91`), lu à `healer.rs:390` (cure gratuite). Java : `EntityAIWorkHealer.java:63` = 30, lu à `:412` | `ai_work_12/enchanter.rs:61` → **60**, lu à `enchanter.rs:306` (drain). Java : `EntityAIWorkEnchanter.java:73` = 60, lu à `:375` | Les deux lectures, dans les actions enregistrées des deux métiers de service | Aucun | **DEUX REGLES** |
| 17 | `ACTIONS_UNTIL_DUMPING` | **1** : `ai_work_02/crusher.rs:60`, `ai_work_12/enchanter.rs:83`, `ai_work_01/smith.rs:40`, `ai_work_11/cook.rs:119` (`ACTIONS_UNTIL_DUMP`) ; **32** : `ai/worker.rs:100`, `ai_work_09/planter.rs:89` (`ACTIONS_UNTIL_DUMP`). Java : `AbstractEntityAICrafting.java:724-727` = 1 ; défaut 32 (`AbstractEntityAIBasic.java:425-428`) | **5** : `ai_work_07/beekeeper.rs:94` ; **50** : `ai_work_06/teacher.rs:66`. Java : `EntityAIWorkBeekeeper.java:118-122` = 5 ; `EntityAIWorkTeacher.java:200-204` = 50 | 1 : `crusher.rs:127` (contrôle `actions_done >=` dans `start_working`), enchanteur via `ServiceTrade::actions_until_dumping()` (`ai_work_12/mod.rs:204`) lu à `ai/worker.rs:3505` et au contrôle générique `ai_work_12/mod.rs:822`, cook via `ai_work_11/mod.rs:214` lu à `mod.rs:536`. 32 : profil de base `JobProfile::BASE` (`ai/worker.rs:450`, consommé p. ex. `ai/composter.rs:623`) et lectures `planter.rs:138`, `:144`. 5 : `ai_work_07/mod.rs:221` (et profil `mod.rs:246`). 50 : lu au contrôle de vidange `ai_work_06/mod.rs:594` (définition `mod.rs:204`) | La déclaration `smith.rs:40` (ré-export `ai_work_01/mod.rs:119` et test `smith.rs:90` seuls) ; la règle 1 du forgeron est portée par le littéral du chemin commun `ai_build/crafter.rs:488` | **DEUX REGLES** (quatre valeurs, quatre lignes Java) |
| 18 | Minimum de la requête de carburant (`StackList(…, size, 1)`) | Porté : `ai_work_03/furnace.rs:263` `FUEL_REQUEST_MIN = 1`, passé à `ai_work_03/smelter.rs:93-96` (`TradeAction::RequestFuel { size, min }`) ; `ai_work_02` : `Need::fuel` (`state.rs:209-216`) pose `min_count: 1` (`:215`), écrit à `smelter.rs:206` et `:512`. Java : `AbstractEntityAIRequestSmelter.java:111` | **Partiellement perdu** : `ai_work_01/furnace.rs:130-135` `FuelCheck::Asked { amount }`, construit à `:147-149` **sans** `min` ; le consommateur `fuel_event_action` (`furnace.rs:654-662`) ignore même `amount` | **Aucun jusqu'à `Request::new`** : `grep Request::new` dans `ai_work_01`/`02`/`03` → seule la doc `state.rs:192` ; `memory.needed` n'est relu qu'en tests (`ai_work_02/smelter.rs:1014`, `:1119`, `:1202`) ; `Request::new` (`requests/request.rs:149-164`) exige un `min_count` explicite, plafonné au compte à `:164` | Le `min` de `RequestFuel` (jamais converti), le `min_count` de `Need::fuel` (jamais lu en production), l'`amount` de `Asked` (ignoré à `furnace.rs:654-662`) | **DIVERGENT** — suite : ajouter `min` à `FuelCheck::Asked` et convertir `Need::fuel` / `RequestFuel` en `Request::new(min_count = 1)` chez l'appelant de production. Aujourd'hui aucun chemin ne garantit que l'appelant passera 1 plutôt que le compte |
| 19 | Taille d'une demande de fleurs / rayon de recherche des abeilles | Déclarés : `ai_work_07/beekeeper.rs:62` `NUM_OF_WANTED_FLOWERS = 16`, `:71` `HIVE_BEE_RADIUS = 22`. Java : `EntityAIWorkBeekeeper.java:69` = 16 (requête `:461-467`, `setCount` `:463`), `:84` = 22 (`searchForAnimals` `:587`, boîtes `:593-600`) | Quantité portée : `Breeding::FlowersRequested { wanted, minimum }` (`beekeeper.rs:142-146`), produit à `:297-300` dans `is_ready_for_breeding` (`:278`), appelé à `:442`. Rayon : aucun lecteur de code (déclaration `:71`, doc `facts.rs:536`, profil catalogue `jobs/kinds/bois.rs:98` reach `Some(22)`, asserté en test `bois.rs:259`) ; le fait `bees` (`facts.rs:540`) n'est rempli, sur les chemins de production trouvés, que par `BeekeeperFacts::default()` (`ai_work_07/mod.rs:211`) | `is_ready_for_breeding` est appelé en production (`beekeeper.rs:442`), mais les consommateurs n'y lisent que `is_ready()` / `refusal()` (`beekeeper.rs:158-172`) ; `wanted`/`minimum` ne sont lus qu'en test (`beekeeper.rs:840`) | Les valeurs `wanted`/`minimum` (champs jamais lus en production), `HIVE_BEE_RADIUS` (aucun lecteur), le reach 22 du profil (aucun consommateur de `.places` hors `jobs/kinds` mesuré) | **DIVERGENT** — suite : lire `wanted`/`minimum` à la création de la requête de fleurs, et donner un lecteur de production au rayon 22 (ou au reach du profil) qui remplisse `facts.bees` |

## 2. Bilan

10 lignes re-mesurées : **6 `DEUX REGLES`** (#12, #13, #14, #15, #16, #17),
**4 `DIVERGENT`** (#10, #11, #18, #19), **0 `FERME`**, **0 `IDENTIQUE`**.
(6 + 4 + 0 + 0 = 10, recompté depuis le tableau ci-dessus.)

Le compteur de la page `/port` doit donc afficher, pour ce périmètre :
« règles portées deux fois : 4 DIVERGENT, 0 A VERIFIER, 6 DEUX REGLES »
— contre « 0 DIVERGENT, 2 A VERIFIER, 8 DEUX REGLES » sur la photo du 11/12.

## 3. Ce qui a bougé (photo du 11/12 `45ac2068` → `e8bf81f33265`)

- **Aucun `FERME`** : les dix doublons existent encore sur `e8bf81f33265`, aucune
  ligne n'est retirée du tableau.
- **#10 passe de `DEUX REGLES` à `DIVERGENT`.** La photo du 11/12 comptait les deux
  constantes comme « lues » dans leurs fonctions (`facts.rs:627`, `sifter.rs:90`
  alors). Re-mesuré avec la règle du ticket (un appelant de test n'est pas un site
  vivant) : les deux fonctions ne sont appelées qu'en test, et la valeur 64 du tamis
  ne vit que par le champ à défaut constant — le quota réel d'un tamis de niveau ≥ 2
  ne suit plus la formule Java. C'est le seul verdict qui change de fond ; les autres
  écarts sont des dérives de lignes (p. ex. lecture XP `ai_work_04/smelter.rs`
  `:689` → `:693`, déclaration tamis `sifter.rs:75` → `:79`, `ai/worker.rs:70` →
  `REQUEST_DELAY` `:87`).
- **#11 reste `DEUX REGLES` en valeurs mais devient `DIVERGENT` en branchement** :
  les deux formules Java (secondaire `RequestSmelter:122`, primaire
  `UsesFurnace:285`) sont toujours portées, mais l'événement primaire est un stub
  dans `ai_work_04` comme dans le cook — la compétence primaire n'accélère aucun
  four en production aujourd'hui.
- **#18 et #19 restent ouverts, resserrés comme le 11/12** : le `min` de carburant
  est toujours perdu côté `ai_work_01` et jamais converti en `Request::new` côté
  `ai_work_02`/`03` ; les abeilles n'ont toujours aucun lecteur du rayon 22, et
  `wanted`/`minimum` ne sont toujours pas lus en production. Les deux verdicts
  `A VERIFIER` de la photo deviennent `DIVERGENT` parce que la pièce manquante est
  désormais mesurée dans `src/` (aucun convertisseur, aucun lecteur), plus « chez
  l'appelant inconnu ».
- **#12–#17 confirmés `DEUX REGLES`**, avec les sites morts précisés quand la
  règle vit par un autre porteur que la constante d'origine (#14 croque-mort via
  `idle_rate()`, #17 forgeron via le littéral commun).

## 4. Limites de cette mesure

- « Vivant » = atteint par une action enregistrée sur une machine tickée par
  `ai/worker.rs` (ou un contrôle appelé depuis un tel chemin), lu dans le code.
  Aucun build ni exécution : un chemin enregistré mais jamais pris en jeu (hutte
  absente, fait vide) compterait comme vivant ici.
- La recherche de consommateurs est bornée à `src/` au sens large (`grep` sur le
  nom de la règle et ses porteurs) ; un porteur sous un autre nom (littéral, profil
  catalogue) est signalé comme tel dans la ligne (#17 forgeron, #19 profil abeilles).
- Ce document vit dans `src/_audit/` (périmètre du ticket T-0375). Le compteur de
  la page `/port` lit la photo racine `AUDIT_DOUBLONS.md` : y rebrancher cette
  re-mesure est un ticket séparé, hors périmètre ici.
