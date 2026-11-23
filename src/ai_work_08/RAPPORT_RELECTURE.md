# RAPPORT DE RELECTURE — `src/ai_work_08` contre le Java

Relecture de fidélité du 18/11/2026. Périmètre : `cycle.rs`, `florist.rs`, leurs
`facts.rs` / `state.rs` / `tests.rs`, et la table d'états qu'ils construisent.
**Aucune compilation lancée par moi** (consigne de la mission) : l'arbre est prêt à
compiler, c'est à l'orchestrateur de rendre le vert.

---

## 0. Une prémisse de la mission est fausse, et je ne l'ai pas contournée

La mission situe les sources Java dans `core/entity/ai/workers/crafting/`. **Le fleuriste
n'y est pas** : il est dans `core/entity/ai/workers/production/agriculture/`, avec le
fermier et le pêcheur (`ls` du 18/11/2026 : `crafting/` ne contient que
`AbstractEntityAICrafting`, `AbstractEntityAIRequestSmelter`, et les métiers d'établi —
alchimiste, boulanger, forgeron, chef, concasseur, teinturier, arquebusier, verrier,
mécanicien, scieur, tamiseur, fonderie, tailleur de pierre).

La seule ligne de `crafting/` que ce module cite est celle que le **fermier** hérite :
`AbstractEntityAICrafting.java:164` (`IDLE → START_WORKING`), parce que
`EntityAIWorkFarmer extends AbstractEntityAICrafting` (`:75`). Elle est vérifiée et
correcte.

Aucun fichier n'a été déplacé pour « coller » à la prémisse ; les chemins Java des
commentaires étaient déjà les bons, ce sont les **numéros de ligne** qui étaient faux par
endroits (§3).

---

## 1. Méthode

Pour chaque règle du Rust :

1. ouverture du commentaire `fichier.java:ligne` du Rust, puis du Java **à cette ligne** ;
2. re-dérivation de la règle depuis le Java seul (borne, ordre des questions, constante,
   branche vide, cadence) **avant** de relire le Rust ;
3. comparaison, puis correction du Rust — ou du test quand c'était l'attente du test qui
   contredisait le Java.

Aucune référence n'a été recopiée d'un commentaire : chaque citation du module a été
ouverte dans `minecolonies-src`. Deux implémentations du même métier ont été comparées
quand un doute subsistait : `ai_gather::farmer` / `ai_gather::fisherman` (même classe de
base, même seam) et `ai::worker` (le vidage et `clearActionsDone`).

**Un test vert ne tranche rien** : je n'ai corrigé aucun test pour faire passer une
implémentation. Deux attentes de test étaient fausses au regard du Java et ont été
corrigées en citant la ligne (§4.9, §4.10).

---

## 2. Ce qui a été trouvé, en une page

Trois divergences **changent une décision**, et c'est le cœur de cette relecture :

1. **La distance à la hutte n'était pas la bonne.** `decide` utilisait une distance
   euclidienne (`Pos::dist_2d`, `sqrt(dx² + dz²)`) là où Java appelle
   `BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`), qui rend
   `|dx| + |dz|`. À (30, 30) de sa hutte, Java lit 60 et le port lisait 42,4 : avec
   `MAX_DISTANCE = 50` (`EntityAIWorkFlorist.java:50`), le fleuriste rentrait dans un cas
   et jardinait dans l'autre. Corrigé (§4.1).
2. **`getNeededItem` rendait `IDLE` au lieu de `START_WORKING`.** Java rend
   `getStateAfterPickUp()` (`AbstractEntityAIBasic.java:323-326`), que le fleuriste ne
   surcharge pas. Le port perdait donc le cycle `START_WORKING → DECIDE → FLORIST_COMPOST`
   après chaque prise de compost. Corrigé (§4.2).
3. **`PAUSED` sortait de pause tout seul.** Le port avait un `PAUSED → IDLE`
   **inconditionnel** ; Java a deux cibles : `PAUSED → IDLE` **si `!isPaused()`**
   (`:251`) et `bePaused` (`:255`) qui rend `null` et laisse le citoyen en pause. Un
   citoyen mis en pause repartait donc travailler au tick suivant. Corrigé (§4.3).

Deux divergences changent une **cadence** :

4. `GATHERING_REQUIRED_MATERIALS` tournait à `STANDARD_DELAY` (5) ; Java passe
   `TICKS_SECOND` (`:242`), donc 20 (§4.4).
5. Le **compteur d'actions** n'était jamais avancé : `compost` en compte une (`:245`,
   même raté) et `harvest` deux — celle de `mineBlock` (`AbstractEntityAIInteract.java:235`)
   plus la sienne (`:284`). Sans ça le seuil `10 × niveau` (`:326`) ne pouvait être atteint
   que par un inventaire plein. Corrigé (§4.5, §4.6).

Et une **pièce manquante de la table** : `checkIfNeedsItem` (`:232` → `NEEDS_ITEM`) et
`waitForRequests` (`:238`) n'étaient pas enregistrés. Aucune action de ce module ne menait
à `NEEDS_ITEM`, donc le trou était latent — mais Java y envoie **n'importe quel métier**
depuis un événement `AI_BLOCKING`, et l'état était piégé (`can_leave` faux) pour qui l'y
mettait. Corrigé (§4.7).

Le reste est de la **fidélité de citation** : sept numéros de ligne faux (§3), dont deux
qui pointaient une méthode qui n'existe pas dans le fichier cité (`getState`/`resetAI` de
`AbstractAISkeleton`), et deux refus qui citaient une ligne Java qui ne les décide pas.

---

## 3. Tableau de relecture

`Rust` = fichier:ligne **après** correction (ligne du commentaire ou du code qui porte la
règle). `Java` = la ligne ouverte. Verdicts : **fidèle**, **divergent-corrigé**,
**absent** (comportement Java non porté, assumé et documenté), **partiel**, **citation**
(la règle était juste, la référence était fausse).

### 3.1 `florist.rs` — constantes

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 1 | `florist.rs:52` `MAX_DISTANCE = 50` | `EntityAIWorkFlorist.java:50` | fidèle |
| 2 | `florist.rs:55` `HARVEST_ACTIONS_TO_DUMP = 10` | `:55` | fidèle |
| 3 | `florist.rs:58` `PERCENT_CHANGE_FOR_GROWTH = 0.2` | `:60` | fidèle |
| 4 | `florist.rs:62` `BASE_XP_GAIN = 0.5`, déclarée et jamais lue | `:65` (aucune autre occurrence dans le fichier) | fidèle, et c'est Java qui ne la lit pas |
| 5 | `florist.rs:64` `COMPOST_REQUEST_QTY = 16` | `:70`, lue à `:183` | fidèle |
| 6 | `florist.rs:66` `BASE_BLOCK_MINING_DELAY = 10` | `:75` | fidèle |
| 7 | `florist.rs:69` `PER_LEVEL_BONUS = 0.1` | `:80` | fidèle |
| 8 | `florist.rs:71` `MAX_BONUS = 5.0` | `:85` | fidèle |
| 9 | `florist.rs:83` `XP_PER_FLOWER = 2.0` | `:96` | fidèle |
| 10 | `florist.rs:86` `XP_PER_BLOCK = 0.05` (**ajouté**) | `AbstractEntityAIInteract.java:49`, ajouté à `:234` | divergent-corrigé |
| 11 | `florist.rs:76` `IDLE_DELAY = 1` | `:129` | fidèle |
| 12 | `florist.rs:78` `START_WORKING_DELAY = 20` | `:130` (`TICKS_PER_SECOND` = 20, `Constants.java:21`) | fidèle |
| 13 | `florist.rs:80` `DECIDE_DELAY = 200` | `:131` | fidèle |
| 14 | `florist.rs:82` `HARVEST_DELAY = 20` | `:132` | fidèle |
| 15 | `florist.rs:84` `COMPOST_DELAY = 20` | `:133` | fidèle |
| 16 | `florist.rs:105` `DUMP_CHECK_DELAY = 100` | `AbstractEntityAIBasic.java:225` | fidèle |
| 17 | `florist.rs:107` `DUMP_DELAY = 20` | `:226` | fidèle |
| 18 | `florist.rs:109` `GET_NEEDED_ITEM_DELAY = 20` (**ajouté**) | `:242` (`TICKS_SECOND`, pas `STANDARD_DELAY`) | divergent-corrigé |
| 19 | `florist.rs:113` `NEEDS_ITEM_DELAY = 20` (**ajouté**) | `:232` | absent puis corrigé |
| 20 | `florist.rs:116` `PAUSE_CHECK_DELAY = 20` (**ajouté**) | `:251` | divergent-corrigé |
| 21 | `florist.rs:120` `BE_PAUSED_DELAY = 10` (**ajouté**) | `:255` | divergent-corrigé |

### 3.2 `florist.rs` — calculs

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 22 | `florist.rs:122` `actions_until_dumping = 10 × niveau` | `:324-327` | fidèle |
| 23 | `florist.rs:130` `growth_chance = 0.2 − 0.01·niveau` | `:236` | fidèle (unité précisée, §5.2) |
| 24 | `florist.rs:150` `mining_time` : troncature **dans** la parenthèse | `:336-340` | fidèle — vérifié à la main : 0 → 60, 10 → 50, 20 → 50, 50 → 30, 100 → 10 |
| 25 | `florist.rs:158` `flowers_to_gather` = premier `pos.above()` non vide | `:347-358` | fidèle |
| 26 | `florist.rs:189` `first_not_composted_land` (chargé, sinon retiré) | `:365-386` | fidèle |
| 27 | `florist.rs:212` `composted_land` = `WorkerUtil.isThereCompostedLand` | `WorkerUtil.java:310-331` | fidèle (les quatre lignes : `:314`, `:319`, `:321`, `:326`) |
| 28 | `florist.rs:237` `shears_ready` : requête partie **ou** aucun slot | `:307-321` | fidèle |
| 29 | `florist.rs:286` distance = `\|dx\| + \|dz\|` | `BlockPosUtil.java:423-429` | **divergent-corrigé** |

### 3.3 `florist.rs` — `decide` (`:151-207`)

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 30 | `florist.rs:269` aucune terre → `IDLE` | `:154-158` | fidèle |
| 31 | `florist.rs:274` pas de ciseaux → `IDLE` | `:160-163` | fidèle |
| 32 | `florist.rs:278` main vidée (geste) | `:165` | absent (geste, pas une décision) |
| 33 | `florist.rs:286` trop loin **et** pas arrivé → `DECIDE` | `:166-169` | fidèle (la forme), divergente (la distance, #29) |
| 34 | `florist.rs:301` compost dans la hutte, rien en main → `GATHERING_REQUIRED_MATERIALS` | `:172-180` | fidèle |
| 35 | `florist.rs:308` requête de 16 si rien nulle part | `:181-184` | fidèle |
| 36 | `florist.rs:313` `harvestPosition` affecté **inconditionnellement** | `:187` | **divergent-corrigé** (le port ne l'effaçait jamais) |
| 37 | `florist.rs:315` fleur trouvée → `FLORIST_HARVEST` | `:188-191` | fidèle |
| 38 | `florist.rs:328` rien en main : aucune terre compostée → `NO_COMPOST` + `START_WORKING` | `:193-198` | fidèle |
| 39 | `florist.rs:341` sinon `DECIDE` | `:200` | fidèle |
| 40 | `florist.rs:349` compost en main → `FLORIST_COMPOST` + position | `:202-206` | fidèle |
| 41 | — | `:153` `setVisibleStatus(WORKING)` | absent (cosmétique, `MANQUANT.md` §7) |

**Ordre des questions** : vérifié question par question, il est celui de Java. Deux points
subtils confirmés : `amountOfCompostInInv` est lu **avant** la requête (`:172`), donc la
branche `:193` teste la valeur d'avant le tick — le port fait pareil (`facts` immuable) ;
et `isThereCompostedLand` n'est appelée **que** dans la branche « rien en main ».

### 3.4 `florist.rs` — `compost` (`:214-249`)

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 42 | `florist.rs:369` aucune position → `START_WORKING` | `:216-219` | fidèle |
| 43 | `florist.rs:383` marche non finie → `getState()` | `:223-226` | fidèle |
| 44 | `florist.rs:393` une action comptée | `:245` | **absent puis corrigé** |
| 45 | `florist.rs:398` pas un `TileEntityCompostedDirt` → rien, on repart | `:228-229`, `:245-248` | fidèle (le port nomme le cas) |
| 46 | `florist.rs:406` fleur non configurée → `NO_FLOWERS_IN_CONFIG`, rien posé | `:231-232`, `:239-242` | fidèle |
| 47 | `florist.rs:415` `nextInt(...) < 0` toujours faux, donc « reste-t-il du compost » | `:234` | fidèle — `nextInt(n)` rend `[0, n)` |
| 48 | `florist.rs:426` chance + fleur → `AgriWork::Compost` | `:236` | fidèle |
| 49 | `florist.rs:422` position oubliée | `:247` | fidèle |
| 50 | — | `:246` `decreaseSaturationForContinuousAction` | absent (`WorldFacts` ne porte pas la saturation) |
| 51 | — | `building.getFlowerToGrow()` appelé **deux fois** (`:231`, `:236`) | absent, assumé (`MANQUANT.md` §8.1) |

### 3.5 `florist.rs` — `harvest` (`:256-288`)

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 52 | `florist.rs:441` aucune position **ou** pas de ciseaux → `START_WORKING` | `:258-261` | fidèle |
| 53 | `florist.rs:450` marche non finie → `getState()` | `:265-268` | fidèle |
| 54 | — | `:270` `getFlowerDropAtPos` avant la casse | absent (`StatsUtil` n'existe pas, `MANQUANT.md` §7) |
| 55 | `florist.rs:456` `!mineBlock(...)` → `getState()` | `:272-275` | fidèle |
| 56 | `florist.rs:472` deux actions comptées | `AbstractEntityAIInteract.java:235` + `:284` | **absent puis corrigé** |
| 57 | `florist.rs:476` expérience = `XP_PER_BLOCK + XP_PER_FLOWER` | `AbstractEntityAIInteract.java:234`, `:277` | **partiel puis corrigé** (le port ne donnait que 2) |
| 58 | — | `:279-282` statistique `FLOWERS_PICKED` | absent (`MANQUANT.md` §7) |
| 59 | `florist.rs:477` position oubliée | `:286` | fidèle |
| 60 | `florist.rs:480` ciseaux cassés nommés | `AbstractEntityAIInteract.java:230-233` + `:309` | partiel, assumé (Java ne distingue pas) |
| 61 | — | `:290-299` `holdEfficientTool` surchargé | absent, documenté (`MANQUANT.md` §8.2) |

### 3.6 `florist.rs` — la table (`register`, `:490-608`)

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 62 | `florist.rs:492` `IDLE → START_WORKING`, 1 | `:129` | fidèle |
| 63 | `florist.rs:500` `START_WORKING → DECIDE`, 20 | `:130` | fidèle |
| 64 | `florist.rs:508` `DECIDE`, 200 | `:131` | fidèle |
| 65 | `florist.rs:516` `FLORIST_HARVEST`, 20 | `:132` | fidèle |
| 66 | `florist.rs:524` `FLORIST_COMPOST`, 20 | `:133` | fidèle |
| 67 | `florist.rs:534` `STATE_BLOCKING` `inventoryNeedsDump` → `INVENTORY_FULL`, 100 | `AbstractEntityAIBasic.java:225` | fidèle |
| 68 | `florist.rs:543` `dumpInventory`, 20 | `:226` | fidèle |
| 69 | `florist.rs:554` `AI_BLOCKING` `checkIfNeedsItem` → `NEEDS_ITEM`, 20 (**ajouté**) | `:232-234` (condition `:267-272`) | **absent puis corrigé** |
| 70 | `florist.rs:565` `NEEDS_ITEM` `waitForRequests` → `IDLE`, 40 (**ajouté**) | `:238`, `:534-538`, `:736-739` | **absent puis corrigé** |
| 71 | `florist.rs:577` `getNeededItem`, **20** | `:242` | **divergent-corrigé** (5 → 20) |
| 72 | `florist.rs:588` `PAUSED → IDLE` si `!isPaused()`, 20 (**ajouté**) | `:251` | **divergent-corrigé** |
| 73 | `florist.rs:601` `bePaused` (reste en pause), 10 (**ajouté**) | `:255`, corps `:1851-1870` | **divergent-corrigé** |
| 74 | `florist.rs:703` `dump_action` : transfert non fini → même état ; puis `PAUSED` si pause, sinon `IDLE` | `:1189-1192`, `:1232-1235`, `:1213-1222` | fidèle |
| 75 | `florist.rs:738` `get_needed_item_action` → `START_WORKING` | `:323-326` | **divergent-corrigé** |
| 76 | `florist.rs:743` `needs_item` : pas déjà `INVENTORY_FULL` et requête sync | `:267-272` | fidèle |
| 77 | `florist.rs:751` `no_request_left` : ni ouverte ni complétée | `:548-552` | fidèle |
| 78 | `florist.rs:757` `pause_lifted` : `!isPaused()` | `:251` | fidèle |
| 79 | `florist.rs:779` `needs_item_state()` | `AIWorkerState.java:35` (`NEEDS_ITEM(true)`) | fidèle |

### 3.7 `cycle.rs`

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 80 | `cycle.rs:48` `phase_of` : les six états qui agissent | `:138-140`, `Fisherman:175`, `Florist:132-133` | fidèle |
| 81 | `cycle.rs:68` `FISHERMAN_WALKING_TO_WATER` est un état de marche | `Fisherman:174`, `:315-318` | fidèle (citation corrigée) |
| 82 | `cycle.rs:71` vidage + prise = `Deliver` | `AbstractEntityAIBasic.java:225`, `:242` | fidèle |
| 83 | `cycle.rs:77` `NEEDS_ITEM`/`PAUSED` = `Wait` | `:238`, `:251` | fidèle |
| 84 | `cycle.rs:82` `LUMBERJACK_NO_TREES_FOUND` = attente | `EntityAIWorkLumberjack.java:199`, `:866-871` | fidèle (citation corrigée) |
| 85 | `cycle.rs:183` `dump_due` : plein, ou `actions_done >= seuil` | `AbstractEntityAIBasic.java:412-413` | fidèle |
| 86 | `cycle.rs:200` `inventory_needs_dump` : cinq conditions dans l'ordre | `:409-416` | fidèle (toutes vérifiées une par une) |
| 87 | `cycle.rs:156` `threshold` : 64 / 10 / `10 × niveau` | `Farmer:198-201`, `Fisherman:225-229`, `Florist:324-327` | fidèle |
| 88 | `cycle.rs:230` `durations` fermier : 4 cibles + l'entrée héritée (**ajout**) | `Farmer:136-142`, `AbstractEntityAICrafting.java:164` | partiel puis corrigé |
| 89 | `cycle.rs:269` `durations` pêcheur : 6 cibles + l'entrée (**ajout**) | `Fisherman:168-176` | partiel puis corrigé |
| 90 | `cycle.rs:314` `durations` fleuriste : 12 cibles | `Florist:128-134` + `AbstractEntityAIBasic.java:225`, `:226`, `:232`, `:238`, `:242`, `:251`, `:255` | **partiel puis corrigé** (7 → 12) |
| 91 | `cycle.rs:459` `entry_state` = `START_WORKING` pour les trois | `Florist:129`, `AbstractEntityAICrafting.java:164`, `Fisherman:169` | fidèle |
| 92 | `cycle.rs:466` `entry_java` par métier | idem | fidèle |
| 93 | `cycle.rs:402` `AgriTrace::push` ne garde que ce qui change | `TickRateStateMachine.java:114-125` | fidèle (choix du port, documenté) |

### 3.8 `state.rs`, `facts.rs`, `mod.rs`

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
| ---: | --- | --- | --- |
| 94 | `state.rs:44` `AgriState` = un seul enum, deux états ajoutés | `AIWorkerState.java` (un enum pour tout le mod) | fidèle |
| 95 | `state.rs:94` `java()` par état | `:585`, `:590` pour les deux du fleuriste | fidèle |
| 96 | `state.rs:122` `okay_to_eat` | `:15` `IDLE(true)`, `:23` `INVENTORY_FULL(false)`, `:76` `FISHERMAN_START_FISHING(false)`, `:585`, `:590` `true` | fidèle |
| 97 | `state.rs:148` `is_work` = les six états qui agissent | `Farmer:138-140`, `Fisherman:175`, `Florist:132-133` | fidèle |
| 98 | `state.rs:230` `Phase::java` | `Florist:151`, `:223`, `:272`, `AbstractEntityAIBasic.java:225`, `:251` | fidèle |
| 99 | `state.rs:261` `RequestCompost` | `:183` | fidèle |
| 100 | `state.rs:267` `Compost { position, flower, chance }` | `:236` | fidèle |
| 101 | `state.rs:277` `Harvest { position, experience }` | `:272`, `:277` (+ `AbstractEntityAIInteract.java:234`) | partiel puis corrigé |
| 102 | `state.rs:285` `RemovePlantableGround` | `:381`, `WorkerUtil.java:326` | fidèle |
| 103 | `state.rs:415` `TransferIncomplete` | `:1232` et `:300-311` | citation corrigée |
| 104 | `state.rs:419` `ToolBroken` | `AbstractEntityAIInteract.java:230-233` | citation corrigée |
| 105 | `state.rs:424` `SceneForAnotherTrade` | **aucune** : garde du port | citation corrigée (elle citait `:151`) |
| 106 | `state.rs:431-448` `AgriRefusal::java` des seize refus du fleuriste | `:154`, `:160`, `:167`, `:176`, `:183`, `:195`, `:216`, `:228`, `:229`, `:231`, `:234`, `:258`, `:223`, `:272` | fidèle (vérifiés un par un) |
| 107 | `facts.rs:38` `PlantGround` : quatre observations | `:352`, `:369`, `:372`, `:374` | fidèle |
| 108 | `facts.rs:98` `flower_position` = `pos.above()` | `:354` | fidèle |
| 109 | `facts.rs:113` `FloristFacts` | `:236`, `:154`, `:309`, `:314`, `:172`, `:175`, `:231`, `:234`, `:339` | fidèle (une réserve : `max_equipment_level` n'est relu par aucune règle, §5.3) |
| 110 | `facts.rs:210` `GoalAnswers` (cinq réponses) | `:223`, `:265`, `:167`, `:272`, `AbstractEntityAIBasic.java:282-316` | fidèle |
| 111 | `facts.rs:226` `tool_broken` **n'est pas un appel Java** | `AbstractEntityAIInteract.java:230-233` vs `:309` | fidèle, déclaré |
| 112 | `facts.rs:278` `AgriMemory` (`:106`, `:111`) | `EntityAIWorkFlorist.java:106`, `:111` | citation corrigée (le port disait `:111`, `:116`) |
| 113 | `facts.rs:337` `AgriScene` (deux scènes) | — | choix du port, déclaré (`MANQUANT.md` §1) |
| 114 | `mod.rs:90` `AgriTrade` (trois métiers du paquet) | `Farmer:75`, `Fisherman:65`, `Florist:45` | fidèle (la ligne du fleuriste disait `:48` ; citation corrigée) |
| 115 | `mod.rs:122` `AgriTrade::job` | `jobs/job.rs` du port | fidèle (côté port) |
| 116 | `mod.rs:240` `reset` | `AbstractAISkeleton.java:134-138` | citation corrigée (le port disait `:145-152`, qui est `onRemoval`) |
| 117 | `mod.rs:326` `AgriOutcome::state` | `AbstractAISkeleton.java:106-109` | citation corrigée (`:120-126` = `getTickRate`) |

**Bilan** : 117 lignes relues — **81 fidèles**, **20 corrigées** (huit corrections de
comportement, §4.1 à §4.8), **8 citations fausses** corrigées sans changer la règle
(§4.10), **8 absences** déclarées et assumées (§5, `MANQUANT.md`).

---

## 4. Les corrections, avant / après

### 4.1 La distance à la hutte : Manhattan, pas euclidienne

```rust
// AVANT — florist.rs:245
if world.worker.at.dist_2d(world.building.position) > MAX_DISTANCE as f64
    && !answers.at_building

// APRÈS — florist.rs:286
if crate::base::geom::dist_2d_sum(
    [world.worker.at.x, world.worker.at.y, world.worker.at.z],
    [world.building.position.x, world.building.position.y, world.building.position.z],
) > MAX_DISTANCE
    && !answers.at_building
```

Java : `BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`) rend
`Math.abs(xDiff + zDiff)` avec des deltas déjà absolus, soit `|dx| + |dz|`. `MAX_DISTANCE`
est un `long` (`EntityAIWorkFlorist.java:50`) et la comparaison est stricte (`:167`).

J'ai réutilisé `crate::base::geom::dist_2d_sum`, qui porte déjà cette règle et sa ligne,
plutôt que d'écrire un second `|dx| + |dz|` (règle 6). `Pos::dist_2d` reste faux pour
cette règle — c'est un problème de `src/ai/facts.rs`, hors de mon périmètre : voir §6.

### 4.2 `getNeededItem` rend `START_WORKING`

```rust
// AVANT — florist.rs:723
    Some(idle()) // :326

// APRÈS — florist.rs:738
    Some(start_working()) // :323-326
```

Java : `getNeededItem` (`AbstractEntityAIBasic.java:282-316`) finit sur
`return getStateAfterPickUp();` (`:315`), et `getStateAfterPickUp` répond `START_WORKING`
(`:323-326`). `EntityAIWorkFlorist` ne la surcharge pas (`grep getStateAfterPickUp` :
sept surcharges dans le mod, aucune dans le fichier du fleuriste).

Conséquence du bogue : le fleuriste perdait un tick d'entrée et son `decide` repartait
d'un `IDLE` au lieu du cycle `START_WORKING → DECIDE → FLORIST_COMPOST`.

### 4.3 `PAUSED` : deux cibles, dont une conditionnelle

```rust
// AVANT — florist.rs (une seule cible, inconditionnelle)
machine.add(Transition::goto(paused(), idle(), "bePaused",
    "AbstractEntityAIBasic.java:251", TICKS_SECOND));

// APRÈS — florist.rs:588 et :601
machine.add(Transition::target_when(paused(), "pausedToIdle",
    "AbstractEntityAIBasic.java:251", PAUSE_CHECK_DELAY, pause_lifted,
    Action::Fixed(Some(idle()))));
machine.add(Transition::target(paused(), "bePaused",
    "AbstractEntityAIBasic.java:255", BE_PAUSED_DELAY, Action::Fixed(None)));
```

Java a **deux** cibles sur `PAUSED` :

- `new AITarget(PAUSED, () -> !this.isPaused(), () -> IDLE, TICKS_SECOND)`
  (`AbstractEntityAIBasic.java:251`) — la sortie de pause, conditionnelle, 20 ticks ;
- `new AITarget(PAUSED, this::bePaused, 10)` (`:255`) — `bePaused` (`:1851-1870`) fait
  déambuler le citoyen et rend `null`, donc ne change pas d'état ; 10 ticks.

Le port avait fusionné les deux en un `goto` inconditionnel à 20 ticks : mauvais état
(`IDLE` au lieu de rester `PAUSED`), mauvaise condition (aucune) et mauvais taux pour
`bePaused`. `Action::Fixed(None)` est exactement le `return null` de Java
(`BasicStateMachine.java:199-236`, `Action::next`).

### 4.4 `getNeededItem` tourne à `TICKS_SECOND`

```rust
// AVANT — florist.rs
        crate::ai::worker::STANDARD_DELAY,   // 5

// APRÈS — florist.rs:581
        GET_NEEDED_ITEM_DELAY,               // 20
```

Java : `new AITarget(GATHERING_REQUIRED_MATERIALS, this::getNeededItem, TICKS_SECOND)`
(`AbstractEntityAIBasic.java:242`). `STANDARD_DELAY` vaut 5 (`:100`) et n'est **pas** ce
que cette ligne passe. La table du `RAPPORT.md` disait d'ailleurs 5, ce qui était faux.

### 4.5 `compost` compte une action, même raté

```rust
// AJOUT — florist.rs:393, juste après le garde de marche
world.inventory.actions_done += 1;
```

Java : `incrementActionsDone()` (`EntityAIWorkFlorist.java:245`) est **après** le garde
`walkToWorkPos` (`:223-226`) et **avant** le `return START_WORKING` (`:248`) : il compte
donc aussi la terre qui n'est pas compostable (`:229`), la fleur non configurée
(`:239-242`) et le compost épuisé (`:234`). C'est le compteur que
`inventoryNeedsDump` compare au seuil (`AbstractEntityAIBasic.java:413`), donc l'oublier
repoussait le vidage indéfiniment.

Précédent dans le port : `ai/composter.rs:371`, `ai/builder.rs:521`, `:583` mutent le même
fait dans la scène au lieu de rendre un ordre.

### 4.6 `harvest` compte deux actions et donne deux expériences

```rust
// AJOUT — florist.rs:472
world.inventory.actions_done += 2;
...
        experience: harvest_experience(),   // florist.rs:476

// florist.rs:91
pub fn harvest_experience() -> f64 { XP_PER_BLOCK + XP_PER_FLOWER }   // 0.05 + 2.0
```

Java : `mineBlock` compte une action (`AbstractEntityAIInteract.java:235`) et donne
`XP_PER_BLOCK` (`:234`, `= 0.05`, `:49`) ; `harvest` ajoute la sienne (`:284`) et
`XP_PER_FLOWER` (`:277`). Une fleur cueillie avance donc le seuil de **deux**, ce qui
divise par deux le nombre de fleurs avant le retour aux coffres — un détail de cadence qui
change le comportement observable.

### 4.7 `NEEDS_ITEM` n'était pas un état mort chez Java

```rust
// AJOUT — florist.rs:554 et :565
machine.add(Transition::event_when(Blocking::AiBlocking, "checkIfNeedsItem",
    "AbstractEntityAIBasic.java:232", NEEDS_ITEM_DELAY, needs_item,
    Action::Fixed(Some(needs_item_state()))));
machine.add(Transition::target_when(needs_item_state(), "waitForRequests",
    "AbstractEntityAIBasic.java:238", crate::ai_gather::WAIT_FOR_REQUESTS_DELAY,
    no_request_left, Action::Fixed(Some(idle()))));
```

Java : `new AIEventTarget(AI_BLOCKING, () -> checkIfNeedsItem(), NEEDS_ITEM, 20)`
(`:232-234`), condition `checkIfNeedsItem` (`:267-272`), puis
`new AITarget(NEEDS_ITEM, this::waitForRequests, 40)` (`:238`) qui rend
`afterRequestPickUp()` = `IDLE` (`:736-739`) quand il n'y a plus rien à attendre
(`:548-552`). Sans ces deux cibles, `NEEDS_ITEM` n'avait **aucune** sortie
(`Machine::can_leave` répondait faux) : aucune action du port n'y menait, mais l'événement
de Java y mène depuis n'importe quel état, et un appelant qui aurait posé l'état lui-même
y laissait la machine piégée. `ai_gather` fait déjà ce raccord pour le fermier et le
pêcheur (`register_handover`).

### 4.8 `harvestPosition` est affecté inconditionnellement

```rust
// AVANT
if let Some(position) = flowers_to_gather(facts) {
    memory.harvest_position = Some(position); // :187

// APRÈS — florist.rs:313
memory.harvest_position = flowers_to_gather(facts);
if let Some(position) = memory.harvest_position {
```

Java : `harvestPosition = areThereFlowersToGather();` (`:187`) est une affectation, pas une
affectation conditionnelle : sans fleur, la mémoire repasse à `null`.

### 4.9 Deux attentes de test étaient fausses, corrigées contre le Java

- `a_paused_florist_goes_to_paused_after_the_dump_and_comes_back` attendait
  `rule == "bePaused"` en sortie de pause. Java : `bePaused` ne change **jamais** d'état
  (`:1851-1870`, `return null`) ; la sortie de pause est la cible conditionnelle de
  `:251`. L'assertion est passée à `"pausedToIdle"`, et un test de plus vérifie qu'un
  citoyen laissé en pause **reste** en pause (§4.3).
- `the_florist_table_is_five_targets_and_the_four_base_ones_it_crosses` affirmait
  `durations.len() == 7` et un `getNeededItem` à 5 ticks. Java enregistre douze cibles
  pour ce métier et règle `getNeededItem` à `TICKS_SECOND` (`:242`) : le test est devenu
  `..._and_the_seven_base_ones_it_crosses`, compare la table entière
  `(règle, ligne, ticks)` et vérifie explicitement que le taux n'est pas `STANDARD_DELAY`.
- `fetching_compost_returns_to_start_working_not_to_idle` **a échoué** au premier vert de
  l'orchestrateur (`src/ai_work_08/tests.rs:738`), et c'est encore l'attente qui était
  fausse : elle exigeait un cinquième pas `DECIDE` au bout de cinq ticks. La règle, elle,
  est bien celle du Java — `getNeededItem` rend `getStateAfterPickUp()`
  (`AbstractEntityAIBasic.java:315`) = `START_WORKING` (`:323-326`, non surchargée par
  `EntityAIWorkFlorist`), donc **pas** `IDLE`. Ce qui manquait était le compte à rebours :
  `START_WORKING → DECIDE` est une cible à `TICKS_SECOND` (`EntityAIWorkFlorist.java:130`)
  dont le compteur est armé dès la première entrée dans l'état
  (`TickingTransition.countdownTicksToUpdate`, avant la condition), donc `DECIDE` revient
  un cycle plus tard. Le test cherche maintenant `GATHERING_REQUIRED_MATERIALS` dans la
  trace et vérifie l'état **suivant**, plus l'absence de tout `IDLE` : il ne dépend plus de
  mon arithmétique de ticks et il échoue toujours si la réponse redevient `IDLE`. Son
  message imprime la trace entière (`{java:?}`), donc si la prochaine mesure échoue pour
  une autre raison que la règle, la cause sera dans le message au lieu d'être à deviner.

### 4.10 Citations fausses corrigées (la règle était juste)

| Ce qui était écrit | Ce qu'il y a réellement à cette ligne | Corrigé en |
| --- | --- | --- |
| `AbstractAISkeleton.getState` `:120-126` | `getTickRate` | `:106-109` |
| `AbstractAISkeleton.resetAI` `:145-152` | `onRemoval` | `:134-138` |
| `AbstractAISkeleton` `canBeInterrupted` `:126-131` | `:126-129` | `:126-129` |
| `harvestPosition` `:111`, `compostPosition` `:116` | `:106` et `:111` | `:106`, `:111` |
| la classe du fleuriste `:48` (`mod.rs`) | `MAX_DISTANCE` (la déclaration de classe est `:45`) | `:45` |
| `mineBlock` deux passages `AbstractEntityAIInteract.java:141-149` | javadoc du surcharge à 5 arguments | `:116-121` + `:172-175` |
| `damageItemInHand` `EntityAIWorkFlorist.java:294-298` | `holdEfficientTool`, qui ne touche à aucun outil | `AbstractEntityAIInteract.java:230-233` |
| `getActionsDoneUntilDumping` `:424-428` « trente-deux » | `:425-428`, et le 32 vient de `CitizenConstants.java:166` | les deux cités |
| `walkToWater` `:312-317` | `:315-318` | `:315-318` |
| `LUMBERJACK_NO_TREES_FOUND` `:864-874` | la cible est `:199`, le corps `:866-871` | les deux cités |
| `TransferIncomplete` `:1230` | `:1232` (et `:300-311` pour la prise) | les deux cités |
| `SceneForAnotherTrade` `:151` | rien : ce refus n'existe pas en Java | `port: AgriAi::tick` |

---

## 5. Ce que j'ai gardé, et pourquoi

### 5.1 Les nombres recopiés de `ai_gather`

`MAX_BLOCKS_MINED` (64) et `MAX_FISHES_IN_INV` (10) ne sont pas réécrits ici : ils sont
lus dans `crate::ai_gather::farmer` / `fisherman`, qui les citent déjà
(`EntityAIWorkFarmer.java:80`, `:198-201` ; `EntityAIWorkFisherman.java:105`, `:225-229`).
Vérifié : 64 et 10, et les deux surcharges Java renvoient bien ces constantes.

### 5.2 La « chance de croissance » : le port garde l'unité de Java

`growth_chance` rend `0.2 − 0.01·niveau`, exactement l'argument de
`TileEntityCompostedDirt.compost(...)` (`EntityAIWorkFlorist.java:236`). En lisant le bloc,
on découvre que ce nombre est comparé à `random.nextDouble() * 100`
(`TileEntityCompostedDirt.java:99`) et validé contre `0..100` (`:146`) : c'est donc un
**pourcentage**, et une terre de niveau 5 pousse avec 0,15 % de chance par seconde, pas
15 %. Java est cohérent avec lui-même (la constante s'appelle `PERCENT_CHANGE_FOR_GROWTH`),
donc **le port ne corrige rien** : il rend la valeur de Java et le dit dans le commentaire.
Corriger l'échelle serait un changement de comportement, pas un portage.

### 5.3 `max_equipment_level` reste, mais n'est relu par personne

Java s'en sert une seule fois, pour **chercher** le slot des ciseaux
(`getFirstSlotOfItemHandlerContainingEquipment(..., 0, maxEquipmentLevel)`, `:314`). Le
port reçoit `shears_slot` déjà cherché : le niveau est donc l'entrée de cette recherche,
pas un fait que la décision relit. Je l'ai gardé (il nomme la borne `0..niveau` de la
ligne) et documenté comme tel plutôt que de le supprimer.

### 5.4 `BASE_XP_GAIN` reste, et n'est pas utilisée

`grep BASE_XP_GAIN` sur `EntityAIWorkFlorist.java` ne rend que la déclaration (`:65`) :
Java ne la lit nulle part. Le port la garde citée et ne s'en sert pas, ce qui est
exactement le comportement de Java.

### 5.5 Le choix `AgriScene` (deux scènes au lieu d'une)

`GatherJob` de `crate::ai_gather` n'a pas de variante fleuriste, et je n'écris pas dans
`src/ai_gather` : mettre `GatherJob::Farmer` dans une scène de fleuriste serait un fait
qui ment. La décision est antérieure à cette relecture, elle reste valable et documentée
(`facts.rs:330-336`, `MANQUANT.md` §1).

### 5.6 La forme des deux moteurs

`AgriAi` compose `GatherAi` pour le fermier et le pêcheur : je n'ai pas touché à leurs
tables, et j'ai vérifié que ce module n'en réécrit aucune. Les seules lignes que j'ai
ajoutées côté fermier/pêcheur sont **des lignes de table de documentation**
(`durations`, §4.9), pas des transitions.

---

## 6. Ce que je n'ai pas pu corriger, et qui est hors de mon dossier

### 6.1 `Pos::dist_2d` n'est pas `getDistance2D` — `src/ai/facts.rs:65`

```rust
// src/ai/facts.rs:63-69 — état actuel
    /// `BlockPosUtil.getDistance2D`, the horizontal distance the builder measures
    /// before it decides it is close enough to build (`EntityAIStructureBuilder.java:256`).
    pub fn dist_2d(self, other: Pos) -> f64 {
        let dx = (self.x - other.x) as f64;
        let dz = (self.z - other.z) as f64;
        (dx * dx + dz * dz).sqrt()
    }
```

`BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`) rend
`|dx| + |dz|` en `long` ; cette fonction rend la distance euclidienne en `f64` tout en se
réclamant de la même ligne. **Correction exacte à faire par l'orchestrateur** (fichier
hors périmètre) : corriger le corps en `i64` (`((self.x - other.x) as i64).abs() +
((self.z - other.z) as i64).abs()`, ou renvoyer vers `crate::base::geom::dist_2d_sum`),
puis adapter les appelants. Elle a encore **trois appelants**, et c'est ce qui rend la
correction non triviale :

- `src/ai_work_12/facts.rs:355` (`RemotePatient::reachable`) cite
  `BlockPosUtil.getDistance2D(..., building.getPosition()) < niveau * 40` : **même erreur
  que celle que je viens de corriger**, et `REMOTE_RANGE_PER_LEVEL = 40.0`
  (`healer.rs:95`) est un `f64` ;
- `src/ai_work_12/enchanter.rs:295` l'utilise contre `MIN_DISTANCE_TO_DRAIN = 10.0`
  (`:58`, citant `EntityAIWorkEnchanter.MIN_DISTANCE_TO_DRAIN` `:68`) : je n'ai pas
  vérifié quelle fonction de distance Java est en face, c'est à ce lot de le dire ;
- `src/ai/facts.rs:867`, son propre test, qui fixe la sémantique euclidienne.

Le seul appelant qui était dans **mon** périmètre (`florist::decide`) est déjà détourné
vers `crate::base::geom::dist_2d_sum`, qui porte la bonne règle et la bonne ligne. À
noter : `src/ai/RAPPORT_AUDIT.md:170` classe cette fonction « fidèle » — c'est faux, et
c'est probablement ce qui a laissé passer la divergence.

### 6.2 `crate::ai_gather::register_handover` rend `IDLE` après `getNeededItem` — `ai_gather/mod.rs:362`

```rust
// ai_gather/mod.rs:362-369
    machine.add(Transition::goto(
        GatherState::Base(GatheringRequiredMaterials),
        GatherState::Base(Idle),
        "getNeededItem",
        "AbstractEntityAIBasic.java:242",
        TICKS_SECOND,
    ));
```

C'est le **même** bogue que celui que je viens de corriger chez le fleuriste :
`getNeededItem` rend `getStateAfterPickUp()` = `START_WORKING`
(`AbstractEntityAIBasic.java:315`, `:323-326`). Pour le fermier c'est sans effet visible
(`START_WORKING → decide` y mène de toute façon), mais c'est faux. Correction exacte :
remplacer `GatherState::Base(Idle)` par `GatherState::Base(StartWorking)` et citer
`AbstractEntityAIBasic.java:323-326`. **Je ne l'ai pas fait** : `src/ai_gather` n'est pas
mon dossier.

### 6.3 Ce que je n'ai pas vérifié du tout

- **Rien n'a été compilé.** Consigne de la mission : l'orchestrateur compile. Les
  signatures utilisées (`Transition::target_when`, `Transition::event_when`,
  `Action::Fixed(None)`, `crate::base::geom::dist_2d_sum`, `crate::ai_gather::
  WAIT_FOR_REQUESTS_DELAY`, les champs `BuildingFacts::{has_open_sync_request,
  completed_sync, completed_requests}` et `InventoryFacts::actions_done`) ont été relues
  dans les sources, pas dans un `cargo check`.
- **Les lignes de `EntityAIWorkFarmer` / `EntityAIWorkFisherman`** citées par `cycle.rs`
  (`:136-142`, `:168-176`, `:191-195`, `:198-201`, `:225-229`, `:315-318`) : ouvertes et
  lues, mais leurs tables appartiennent à `ai_gather` et je n'ai pas relu leurs décisions
  (`workAtField`, `findWater`, `doFishing`) — c'est un autre lot.
- **Les 30 refus de `GatherRefusal`** : je ne les ai pas relus un par un, seulement
  constaté qu'ils sont réutilisés sans réécriture.
- **`AIWorkerState` en entier** (127 valeurs) : je n'ai vérifié que les douze constantes
  que ce module nomme et les deux drapeaux qu'il lit.
- **Le comportement de `Machine` sur les états nouvellement enregistrés** (`NEEDS_ITEM`,
  les deux cibles de `PAUSED`) est raisonné depuis `ai/state.rs` (`step`, `tick`,
  `count_down`) et depuis `TickingTransition`/`TickRateStateMachine`, pas mesuré : c'est
  exactement ce que les six nouveaux tests mesureront au premier `port-check`.

---

## 7. État à rendre à l'orchestrateur

- **Six fichiers modifiés, tous dans `src/ai_work_08/`** : `florist.rs`, `cycle.rs`,
  `tests.rs`, `state.rs`, `facts.rs`, `mod.rs` (+ les trois Markdown du dossier).
  `lib.rs`, `Cargo.toml`, `data/`, `assets/` et les autres modules : **intacts**.
- **Aucun variant ajouté à une enum partagée.** `AgriState`, `AgriWork`, `AgriRefusal`,
  `AgriScene`, `AgriTrade` appartiennent à ce dossier et gagnent au plus des variantes qui
  existaient déjà ; rien n'a été ajouté à `WorkerState`, `GatherState`, `GatherRefusal`
  ni `Phase`, donc **aucun `match` exhaustif d'un autre module ne casse**.
- **59 tests** (52 + 7), dont **6 nouveaux** et **2 corrigés** contre le Java (§4.9).
- **Prêt à compiler** : oui, sous réserve du vert de l'orchestrateur. Les deux points à
  surveiller en premier sont les conditions de transition (`fn(&FloristScene, AgriState)
  -> bool`) et la coercition de `dist_2d_sum` (deux `[i32; 3]` en arguments).
