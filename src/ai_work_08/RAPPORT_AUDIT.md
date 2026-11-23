# AUDIT DE FIDÉLITÉ — `src/ai_work_08` contre le Java de MineColonies

Audit du 18/11/2026. Périmètre : la table du fleuriste (`florist.rs`), sa composition
(`cycle.rs`, `state.rs`, `facts.rs`, `mod.rs`) et leurs tests — contre
`core/entity/ai/workers/production/agriculture/EntityAIWorkFlorist.java` (416 lignes),
`EntityAIWorkFarmer.java` (921), `EntityAIWorkFisherman.java` (733), les classes de base
(`AbstractEntityAIBasic`, `AbstractEntityAIInteract`, `AbstractEntityAICrafting`),
`BuildingFlorist`, `TileEntityCompostedDirt`, `WorkerUtil`, `BlockPosUtil`.

**Aucune compilation lancée par moi** (consigne de la mission) : c'est l'orchestrateur qui
rend le vert. Aucun `git`, aucune écriture hors de `src/ai_work_08/`.

---

## 1. Ce qui est faux, en une page

Deux écarts changent une **décision** ou une **liste**, et ils sont corrigés ici :

1. **La requête de compost disparaissait sur une branche entière de `decide`.**
   Java envoie la demande de seize composts à `:183`, **avant** le test de la fleur
   (`:187`) et avant la question du compost (`:193`). Le port n'attachait l'ordre
   `AgriWork::RequestCompost` qu'au chemin « une fleur a poussé » (`:188-191`) : dès qu'il
   n'y avait **rien à cueillir**, la demande de compost n'existait plus, alors que Java
   l'avait déjà émise. Une hutte sans compost et sans fleur mûre ne redemandait donc
   jamais de compost — le métier restait bloqué sur « aucun compost » (`NO_COMPOST`)
   sans rien demander. Corrigé (§2.1).
2. **La liste des durées du fermier omettait une cible que sa machine exécute.**
   `durations(AgriTrade::Farmer)` annonçait quatre cibles plus l'entrée héritée, alors que
   `EntityAIWorkFarmer` **surcharge** `decide()` (`:180-189`) et que la cible
   `START_WORKING → decide` est enregistrée par `AbstractEntityAICrafting.java:166` : c'est
   par elle que le fermier quitte `START_WORKING`. La liste (un double de
   `crate::ai_gather::farmer::register`) ne coïncidait pas avec la machine qu'elle décrit —
   et c'est exactement le défaut (b) du brief : deux listes, on lit la mauvaise. Corrigé
   (§2.2).

Quatre commentaires ou citations étaient faux sans changer une règle (§2.3 à §2.6) ; cinq
points restent non établis et sont dits comme tels (§3.2 à §3.6).

Rien d'autre n'a été trouvé : les 21 constantes du fleuriste, ses douze lignes de cible,
les refus nommés de `decide`, `compost` et `harvest`, l'ordre des questions et les deux
compteurs d'actions sont conformes (tableau §1 bis).

### 1 bis. Tableau des règles vérifiées

`Rust` = la ligne qui porte la règle (dans l'arbre **après** les corrections de ce
rapport ; `f` = `florist.rs`, `c` = `cycle.rs`, `s` = `state.rs`). `Java` = la ligne
ouverte dans `minecolonies-src`, pas la ligne recopiée d'un commentaire. Verdicts : **OK**
(règle conforme), **CORRIGÉ** (le port disait autre chose que le Java), **MANQUE** (Java
fait, le port non — assumé et renvoyé à `MANQUANT.md`).

| # | Ce que le port dit | Ligne Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `MAX_DISTANCE = 50` (`f:64`) | `EntityAIWorkFlorist.java:50` | OK |
| 2 | `HARVEST_ACTIONS_TO_DUMP = 10` (`f:67`) | `:55` | OK |
| 3 | `PERCENT_CHANGE_FOR_GROWTH = 0.2` (`f:70`) | `:60` | OK |
| 4 | `BASE_XP_GAIN = 0.5`, déclarée et jamais lue (`f:73`) | `:65` (aucune autre occurrence) | OK |
| 5 | `COMPOST_REQUEST_QTY = 16` (`f:76`) | `:70` | OK |
| 6 | `BASE_BLOCK_MINING_DELAY = 10` (`f:78`) | `:75` | OK |
| 7 | `PER_LEVEL_BONUS = 0.1` (`f:81`) | `:80` | OK |
| 8 | `MAX_BONUS = 5.0` (`f:83`) | `:85` | OK |
| 9 | `XP_PER_FLOWER = 2.0` (`f:85`) | `:96` | OK |
| 10 | `XP_PER_BLOCK = 0.05` (`f:88`) | `AbstractEntityAIInteract.java:49` | OK |
| 11 | `harvest_experience = XP_PER_BLOCK + XP_PER_FLOWER` (`f:93`) | `AbstractEntityAIInteract.java:234` puis `:277` | OK |
| 12 | `IDLE_DELAY = 1` (`f:98`), `START_WORKING_DELAY = 20` (`f:100`), `DECIDE_DELAY = 200` (`f:102`), `HARVEST_DELAY = 20` (`f:104`), `COMPOST_DELAY = 20` (`f:106`) | `:129`, `:130`, `:131`, `:132`, `:133` | OK |
| 13 | `DUMP_CHECK_DELAY = 100` (`f:108`), `DUMP_DELAY = 20` (`f:110`) | `AbstractEntityAIBasic.java:225`, `:226` | OK |
| 14 | `GET_NEEDED_ITEM_DELAY = 20` — `TICKS_SECOND`, pas `STANDARD_DELAY` (`f:113`) | `:242` | OK |
| 15 | `NEEDS_ITEM_DELAY = 20` (`f:115`), `WAIT_FOR_REQUESTS = 40` (`crate::ai_gather`) | `:232`, `:238` | OK |
| 16 | `PAUSE_CHECK_DELAY = 20` (`f:117`), `BE_PAUSED_DELAY = 10` (`f:120`) | `:251`, `:255` | OK |
| 17 | `actions_until_dumping = 10 × niveau` (`f:127`) | `:326` | OK |
| 18 | `growth_chance = 0.2 − 0.01·niveau` (`f:141`) | `:236` | OK |
| 19 | `mining_time` : troncature **dans** la parenthèse (`f:152`) | `:339` | OK |
| 20 | `flowers_to_gather` = premier `pos.above()` non vide (`f:166`) | `:347-358` | OK |
| 21 | `first_not_composted_land` : non chargé → sauté, pas un bloc à composter → retiré (`f:197`) | `:365-386` | OK |
| 22 | `composted_land` = `WorkerUtil.isThereCompostedLand` (`f:220`) | `WorkerUtil.java:310-330` | OK |
| 23 | `shears_ready` : requête partie **ou** aucun slot (`f:245`) | `:307-321` | OK |
| 24 | `decide` : aucune terre → `IDLE` (`f:271`) | `:154-158` | OK |
| 25 | `decide` : pas de ciseaux → `IDLE` (`f:276`) | `:160-163` | OK |
| 26 | `decide` : Manhattan `|dx|+|dz|` > 50 et pas arrivé → `DECIDE` (`f:288`) | `:166-169`, `BlockPosUtil.java:423-429` | OK |
| 27 | `decide` : compost à la hutte, rien en main → `GATHERING_REQUIRED_MATERIALS` (`f:303`) | `:172-180` | OK |
| 28 | `decide` : rien nulle part → requête de seize, sur **les trois** sorties qui suivent (`f:317`, `f:350`) | `:181-184` | **CORRIGÉ** (l'ordre était perdu hors cueillette, §2.1) |
| 29 | `decide` : `harvestPosition` affecté inconditionnellement (`f:322`) | `:187` | OK |
| 30 | `decide` : fleur trouvée → `FLORIST_HARVEST` (`f:324`) | `:188-191` | OK |
| 31 | `decide` : aucune terre compostée → `NO_COMPOST` + `START_WORKING` (`f:344`) | `:195-198` | OK |
| 32 | `decide` : sinon `DECIDE` (`f:346`) | `:200` | OK |
| 33 | `decide` : compost en main → `FLORIST_COMPOST` + position (`f:364`) | `:202-206` | OK |
| 34 | `compost` : aucune position → `START_WORKING` (`f:394`), marche non finie → `getState()` (`f:399`) | `:216-219`, `:223-226` | OK |
| 35 | `compost` : une action comptée sur **toutes** les sorties après la marche (`f:408`) | `:245` | OK |
| 36 | `compost` : pas un `TileEntityCompostedDirt` → rien, une action, on repart (`f:417`) | `:228-229`, `:245-248` | OK |
| 37 | `compost` : pas de fleur configurée → `NO_FLOWERS_IN_CONFIG`, rien posé (`f:424`) | `:231-232`, `:239-242` | OK |
| 38 | `compost` : `nextInt(200 − skill) < 0` toujours faux → « reste-t-il du compost » (`f:432`) | `:234` | OK |
| 39 | `compost` : `Compost { position, flower, chance }` (`f:440`) | `:236` | OK |
| 40 | `harvest` : aucune position **ou** pas de ciseaux → `START_WORKING` (`f:463`, `f:466`) | `:258-261` | OK |
| 41 | `harvest` : marche non finie → `getState()` (`f:471`) | `:265-268` | OK |
| 42 | `harvest` : `!mineBlock` → `getState()` (`f:476`) | `:272-275` | OK |
| 43 | `harvest` : deux actions, `XP_PER_BLOCK + XP_PER_FLOWER` (`f:487`, `f:489`) | `AbstractEntityAIInteract.java:235`, `:234` + `:277` | OK |
| 44 | `dump_due` : plein **ou** `actions_done >= 10 × niveau` (`c:184`) | `AbstractEntityAIBasic.java:412-413`, `:435-438` (`wantInventoryDumped` = faux) | OK |
| 45 | `inventory_needs_dump` : cinq conditions dans l'ordre (`c:201`) | `:409-416`, `canBeInterrupted` `AbstractAISkeleton.java:126-129` | OK |
| 46 | `dump_action` : transfert non fini → même état ; puis `PAUSED`/`IDLE` (`f:729`) | `:1189-1192`, `:1213-1222` | OK |
| 47 | `get_needed_item_action` → `START_WORKING` (`f:748`) | `:323-326` | OK |
| 48 | `needs_item`, `no_request_left`, `pause_lifted` (`f:758`, `f:766`, `f:772`) | `:267-272`, `:548-552`, `:251` | OK |
| 49 | `threshold` : 64 / 10 / `10 × niveau` (`c:157`) | `Farmer:198-201`, `Fisherman:225-229`, `Florist:324-327` | OK |
| 50 | `durations(Florist)` : 12 cibles (`c:328`) | `:128-134` + `AbstractEntityAIBasic.java:225`, `:226`, `:232`, `:238`, `:242`, `:251`, `:255` | OK |
| 51 | `durations(Fisherman)` : 7 cibles (`c:281`) | `:169`, `:170`, `:171`, `:172`, `:173`, `:174`, `:175` | OK |
| 52 | `durations(Farmer)` : **6** cibles (`c:242`) | `AbstractEntityAICrafting.java:164`, `:166`, `EntityAIWorkFarmer.java:137`, `:138`, `:139`, `:140` | **CORRIGÉ** (`:166` manquait, §2.2) |
| 53 | `MAX_DISTANCE` : « compare en `f64` » (`f:59-63`) | `EntityAIWorkFlorist.java:167` compare deux `long` | **CORRIGÉ** (commentaire, §2.3) |
| 54 | `s:95-99` : le nom d'état affiché vient de `AbstractEntityAIBasic.java:475` | `:477` (`job.setNameTag(...)`) | **CORRIGÉ** (citation, §2.4) |
| 55 | `PlantGround::loaded` couvre `isEntityBlockLoaded` (`:369`) **et** `WorkerUtil.java:314` | `:369` = `isEntityBlockLoaded` (`WorldUtil.java:113-116`), `:314` = `isBlockLoaded` (`:50-53`) | **CORRIGÉ** (commentaire, §2.5) |
| 56 | `s:55-61` : `ALL` « dans l'ordre de déclaration de `AIWorkerState` » | l'enum déclare `IDLE`, `INIT`, `INVENTORY_FULL`, `PREPARING`… | **CORRIGÉ** (commentaire, §2.6) |
| 57 | `:270` `getFlowerDropAtPos` + `:279-282` statistique `FLOWERS_PICKED` | `:270`, `:279-282` | MANQUE (`StatsUtil` n'existe pas, `MANQUANT.md` §7) |
| 58 | `:246`/`:285` `decreaseSaturationForContinuousAction` | `:246`, `:285` | MANQUE (`WorldFacts` ne porte pas la saturation) |
| 59 | `:290-299` `holdEfficientTool` surchargé | `:290-299` | MANQUE (l'outil tenu est un geste de l'appelant) |
| 60 | `:153` `setVisibleStatus(WORKING)`, `:221`/`:263` `GARDENING` | `:153`, `:221`, `:263` | MANQUE (cosmétique) |
| 61 | `:235-236` `cleanAsync` → `NEEDS_ITEM`, `:247` `shouldRestart`, `:259` `isStartingPaused` | `:235`, `:247`, `:259` | MANQUE **dans ce module**, portés par `crate::ai::worker::register_base` (`src/ai/worker.rs:889`, `:919`, `:945`) : répartition des machines, pas une absence du port |

---

## 2. Les corrigés

### 2.1 La requête de compost ne partait que s'il y avait une fleur à cueillir

**Symptôme.** Un fleuriste dont l'inventaire est vide, dont les coffres de la hutte sont
vides, et dont aucune terre ne porte de fleur mûre ne demandait **jamais** de compost : il
passait son temps entre `NO_COMPOST` (`:195-198`) et `DECIDE` (`:200`), et la hutte ne
recevait aucune requête. À l'inverse, le même fleuriste devant une fleur mûre demandait
bien ses seize composts. La demande dépendait donc de ce que le sol donnait, alors que
Java la pose avant de regarder le sol.

**Ligne Java.**

```java
172:        final int amountOfCompostInInv = InventoryUtils.getItemCountInItemHandler(worker.getInventoryCitizen(), IS_COMPOST);
173:        if (amountOfCompostInInv <= 0)
175:            final int amountOfCompostInBuilding = InventoryUtils.hasBuildingEnoughElseCount(building, IS_COMPOST, 1);
176:            if (amountOfCompostInBuilding > 0) { ... return GATHERING_REQUIRED_MATERIALS; }
181:            else
183:                checkIfRequestForItemExistOrCreateAsync(new ItemStack(ModItems.compost, COMPOST_REQUEST_QTY));
187:        harvestPosition = areThereFlowersToGather();
```

La requête est écrite à `:183`, **avant** `:187`. Les trois sorties qui suivent
(`:190` cueillette, `:198` `NO_COMPOST`, `:200` `DECIDE`) la portent donc toutes.

**Ce qui a changé.** `florist.rs::decide` calcule `compost_requested` au même endroit
qu'avant (`:181-184`) mais l'attache maintenant aux sorties de la branche `:193-201` en
plus de la cueillette, et **avant** les `RemovePlantableGround`, dans l'ordre où Java
écrit `:183` puis `:381`. Le refus `CompostRequested` ne remplace jamais `NoCompost` : il
comble une décision qui n'a pas d'autre raison (`.because`), comme sur le chemin de la
cueillette.

**Le test ajouté** — `the_compost_request_leaves_on_every_branch_of_the_empty_inventory`
(`tests.rs`) : deux scénarios, un par sortie de la branche. Le premier (aucune terre
compostée) attend `START_WORKING` + `NoCompost` + `[RequestCompost { quantity: 16 }]` ; le
second (une terre pousse déjà, plus une terre invalide devant elle) attend `DECIDE` +
`[RequestCompost { quantity: 16 }, RemovePlantableGround { position: (1, 64, 1) }]`.

**Ce que le test a de plus que l'ancien.** L'ancien test
`no_compost_and_nothing_growing_sends_the_florist_back_to_the_start` vérifiait l'état et
le refus mais pas les ordres : c'est exactement le trou qui laissait passer l'écart. Il
n'a pas été modifié — il reste vrai.

### 2.2 La liste des durées du fermier n'avait pas la cible qui le fait quitter `START_WORKING`

**Symptôme.** `AgriTrade::Farmer.durations()` annonçait cinq lignes : l'entrée héritée
(`AbstractEntityAICrafting.java:164`) puis la table du fermier (`:137` à `:140`). Or la
machine que ce module tique (`crate::ai_gather::farmer::register`) contient une cible de
plus, `START_WORKING → decide` à `STANDARD_DELAY` — sans elle le fermier ne quitterait
jamais `START_WORKING`. Les deux listes ne coïncidaient pas : c'est le défaut (b) du
brief, et la mauvaise des deux est celle qu'un lecteur consulte pour connaître les
cadences.

**Ligne Java.**

```java
164:          new AITarget(IDLE, this::hasWorkToDo, () -> START_WORKING, TICKS_SECOND),
165:          new AITarget(IDLE, this::idle, TICKS_SECOND),
166:          new AITarget(START_WORKING, this::decide, STANDARD_DELAY),
```

`EntityAIWorkFarmer` surcharge `decide()` (`:180-189`) : c'est bien la cible `:166` que le
fermier exécute à chaque sortie de `START_WORKING`, et `STANDARD_DELAY` vaut 5
(`AbstractEntityAIBasic.java:100`).

**Ce qui a changé.** Une ligne ajoutée à `cycle.rs::durations` pour le fermier
(`"decide"`, `AbstractEntityAICrafting.java:166`, `crate::ai_gather::STANDARD_DELAY`),
placée après l'entrée et avant `:137-140`, c'est-à-dire dans l'ordre d'enregistrement de
Java (la classe de base héritée d'abord, la table du métier ensuite). Le commentaire
au-dessus de la liste dit maintenant quelles deux cibles le fermier hérite et surcharge.

**Le test touché, et pourquoi.** `the_farmer_and_the_fisherman_also_leave_idle_on_their_own_rate`
assertait `farmer[1].java == "EntityAIWorkFarmer.java:137"`, c'est-à-dire la **deuxième**
ligne de la liste. Son attente ne contredisait pas le Java : elle décrivait une liste
incomplète, et l'insertion décale les index. Je l'ai donc **réécrite** (disons-le
franchement : l'attente laissait passer l'écart) pour comparer la liste entière, ligne par
ligne — six entrées, dans l'ordre — et pour vérifier que la cadence vient bien de
`STANDARD_DELAY` et non d'un 5 recopié.

**Le double, déclaré.** `durations()` est la troisième copie des cadences du fermier et du
pêcheur (`crate::ai_gather::farmer::register` et `fisherman::register` sont les deux
autres, et ce sont elles que la machine exécute). Je n'en ai pas ajouté une quatrième :
j'ai aligné celle qui existait. La suppression du double demanderait que
`crate::ai_gather` expose ses cibles, ce qui s'écrit hors de mon dossier.

### 2.3 `MAX_DISTANCE` : un commentaire qui annonçait une comparaison en `f64`

Le commentaire de `MAX_DISTANCE` (`florist.rs:59-63`) disait « Java le déclare `long`,
`getDistance2D` rend un `long` ; le port garde le type et compare en `f64` ». Le code
compare deux `i64` (`dist_2d_sum` rend `i64`, `MAX_DISTANCE` est `i64`) — et c'est ce que
fait Java (`:167` compare deux `long`). La règle était juste, le commentaire la décrivait
à l'envers ; il est réécrit, et il dit maintenant qu'aucune distance de 50,9 n'existe ici.

### 2.4 Citation : le nom d'état affiché

La doc de `AgriState::java` (`state.rs`, aujourd'hui `s:95-97`) citait
`AbstractEntityAIBasic.java:475` pour « le nom flottant au-dessus du citoyen ». `:475` est
la déclaration de `updateVisualState()` ; la ligne qui écrit le nom est `:477`
(`job.setNameTag(this.getState().toString())`). Citation corrigée, règle inchangée.

### 2.5 Citation : deux prédicats de chargement repliés en un

`facts.rs` documentait `PlantGround::loaded` comme couvrant
`WorldUtil.isEntityBlockLoaded` (`EntityAIWorkFlorist.java:369`) **et**
`WorkerUtil.java:314`. Le second appelle `isBlockLoaded`, pas `isEntityBlockLoaded` :
`WorldUtil.java:50-53` (chunk chargé) contre `:113-116` (chunk *entity-ticking*). Le champ
est unique, donc le port ne peut pas distinguer les deux — c'est dit dans le commentaire
et listé en §3.3, au lieu d'être présenté comme une équivalence.

### 2.6 `AgriState::ALL` : un ordre annoncé qui n'était pas le bon

La doc de `AgriState::ALL` (`state.rs:55-61`) annonçait l'ordre de déclaration de
`AIWorkerState`. L'enum Java déclare `IDLE`, `INIT`, `INVENTORY_FULL`, `PREPARING`… ; le
tableau suit en réalité `GatherState::ALL` puis les deux états du fleuriste. Le commentaire
dit maintenant cela, et ajoute qu'aucune règle n'en dépend (c'est vrai : `ALL` sert à
énumérer et à tester).

---

## 3. Ce que je n'ai pas établi

### 3.1 Le vert

**Je n'ai rien compilé** (consigne de la mission : l'hôte est partagé). Les cinq fichiers
touchés sont relus, les types et les emprunts vérifiés à la main, mais le `cargo test`
reste à lancer : les 53 + 7 tests du module sont à rejouer, dont le nouveau et le réécrit.

### 3.2 `mineBlock` qui casse un bloc déjà vide

`AbstractEntityAIInteract.java:155-165` : si le bloc est de l'air (ou un bloc
indestructible), `mineBlock` rend `true` **sans** compter d'action et **sans** donner
`XP_PER_BLOCK`, alors que `harvest` continue et compte la sienne (`:284`) plus
`XP_PER_FLOWER` (`:277`). Le port compte toujours deux actions et les deux expériences.
Le cas est atteignable (la fleur cueillie par un autre entre `decide` et `harvest`) mais
`GoalAnswers` ne sait pas dire « le bloc était déjà de l'air » : ce serait un fait de
plus, pas une règle fausse. Non corrigé, non mesuré.

### 3.3 Un seul fait `loaded` pour deux prédicats Java

À la frontière d'un chunk chargé mais non *entity-ticking*, `isBlockLoaded` répond vrai et
`isEntityBlockLoaded` faux : `WorkerUtil.isThereCompostedLand` lirait le bloc et
`getFirstNotCompostedLand` le sauterait, alors que le port répond une seule chose pour les
deux parcours. Je n'ai pas mesuré à quelle fréquence cet état se produit sur un serveur
réel ; le corriger demanderait deux faits (`loaded`, `entity_loaded`) et un changement de
`FloristFacts`.

### 3.4 `compost` sur une position déchargée

Java lit `world.getBlockEntity(compostPosition)` (`:228`) : chunk déchargé, entité `null`,
donc « pas un `TileEntityCompostedDirt` » et rien n'est posé. Le port relit les faits de la
terre (`is_composted_dirt`, `flower_to_grow`, compost en main) et poserait l'ordre. En
pratique Java n'y arrive pas : `walkToWorkPos` (`:223`) échoue avant sur un chunk non
chargé. Le seul chemin est un appelant qui répond `at_target: true` pour une position
déchargée — une faute du fournisseur de faits, pas une règle du port. Non corrigé.

### 3.5 Les effets que le port ne rend pas

`getFlowerDropAtPos` + la statistique `FLOWERS_PICKED` (`:270`, `:279-282`),
`decreaseSaturationForContinuousAction` (`:246`, `:285`), `setVisibleStatus` (`:153`,
`:221`, `:263`), `holdEfficientTool` (`:290-299`), `setItemInHand(EMPTY)` (`:165`) : rien
n'existe côté port pour les exécuter (`StatsUtil`, saturation, statut visible). Ils sont
déjà dans `MANQUANT.md` §7 et §8 ; je ne les ai pas rouverts.

### 3.6 Ce qui n'est pas de mon dossier

- `ai_gather::farmer::register` enregistre la cible `START_WORKING → decide` avec
  `java: "EntityAIWorkFarmer.java:180-189"`, alors que son propre commentaire dit que la
  ligne d'enregistrement est `AbstractEntityAICrafting.java:166`. Le champ n'est pas faux
  (la méthode surchargée **est** à `:180-189`) mais il ne cite pas la ligne de la cible ;
  `ai_gather/` est hors de ma frontière d'écriture. Ma nouvelle ligne de `durations`
  cite `:166`, la ligne de la cible.
- Les `durations` du fermier et du pêcheur restent un double de `crate::ai_gather`
  (§2.2) : le supprimer demande une API là-bas.

---

## 4. Ce que ce rapport rend périmé

- `RAPPORT_RELECTURE.md` (relecture du même jour), ligne 88 : « `durations` fermier :
  4 cibles + l'entrée héritée ». La liste en compte désormais six (§2.2) — la relecture
  précédente avait vérifié la fidélité des cinq lignes écrites, pas la complétude de la
  liste contre la machine.
- `RAPPORT.md` §5 annonce « les 59 tests » : `tests.rs` en porte 53 et `state.rs` 7, soit
  **60** après l'ajout de §2.1.

---

## 5. Fichiers touchés

| Fichier | Ce qui y a changé |
| --- | --- |
| `src/ai_work_08/florist.rs` | `decide` : `RequestCompost` sur les deux sorties de la branche `:193-201`, dans l'ordre de Java (§2.1) ; commentaire de `MAX_DISTANCE` (§2.3) |
| `src/ai_work_08/cycle.rs` | `durations(Farmer)` : ajout de la cible `START_WORKING → decide` (`AbstractEntityAICrafting.java:166`, `STANDARD_DELAY`) et son commentaire (§2.2) ; en-tête de `durations` |
| `src/ai_work_08/state.rs` | citation du nametag `:475` → `:477` (§2.4) ; ordre annoncé de `ALL` (§2.6) ; doc d'`AgriWork` sur la liste d'ordres |
| `src/ai_work_08/facts.rs` | doc de `PlantGround::loaded` : deux prédicats distincts (§2.5) |
| `src/ai_work_08/tests.rs` | **un test ajouté** (§2.1) ; **un test réécrit** sur la liste complète des durées du fermier (§2.2, déclaré) |
| `src/ai_work_08/RAPPORT_AUDIT.md` | ce rapport |

Aucun autre fichier n'a été ouvert en écriture. Les sources Java et `crate::ai_gather`
n'ont pas été modifiées.

