# Audit de fidélité de `manager_03` — 18/11/2026

Contre le Java de `/workspace/minecolonies-src`. Les quatre fichiers audités :
`raid.rs`, `animal.rs`, `jobdata.rs`, `interaction.rs`.

Verdict en une phrase : **trois affirmations centrales du module étaient fausses,
et deux d'entre elles justifiaient du code.** La sauvegarde des animaux n'est pas
cassée (elle fonctionne, et le port écrivait déjà la bonne forme) ; le
`setPassThroughRaid` a un appelant ; et un `cookassistant` sauvegardé ne perd pas
son métier, il devient un chef. Le reste est de la précision de citation, plus
quatre règles qui manquaient.

## 0. Point de départ réel

`src/manager_03/RAPPORT.md` existait (pas de `RAPPORT_AUDIT.md`), plus
`MANQUANT.md` et les en-têtes `//!` des quatre fichiers. La liste de travail est
donc venue de là : les 10 prémisses numérotées de `RAPPORT.md` § « Prémisses
fausses, mesurées », les 5 sections de `MANQUANT.md`, et **chaque** doc-comment
qui cite un `fichier.java:ligne` dans les quatre sources — toutes ont été
ouvertes une par une dans `minecolonies-src`.

**Une prémisse du brief est à corriger, aussi.** Le brief décrit « état
persistant, événements de colonie, et leurs abonnés (3 572 lignes) ». Le compte de
lignes est juste ; le découpage ne l'est pas : le module porte **le raid**
(`RaidManager`, donc `core/colony/events/`), **les animaux**
(`AnimalManager` + `AnimalData`, donc l'état persistant), et **deux registres de
reconstruction** (`JobDataManager`, `InteractionResponseHandlerManager`). Il n'y
a **aucun abonné** ici : `crate::events` (module frère) a mesuré et documenté que
`core/colony/events/` ne poste rien sur le bus. Chercher un ordre de notification
d'abonnés dans ces quatre fichiers ne trouve rien — parce qu'il n'y en a pas.

## 1. Les quatre classes de défauts payées d'avance

| Classe | Trouvée | Où |
| --- | --- | --- |
| un compteur faux | **oui, deux fois** | `Verdict::removes_the_incoming` (« trois des quatre sorties » pour cinq) ; `IGNORE_BIOME_CHANCE` (« une chance sur deux » pour 2 %) |
| un refus qui ne cite qu'un de ses DEUX sites | **oui, une fois** | `Repair::NoUuid` cite `serializeNBT:155` et tait `deserializeNBT:184`, où Java invente un UUID **à la lecture** aussi |
| une doc qui dit l'inverse du champ qu'elle décrit | **oui, deux fois** | `Entry::combat_cooldown` (« borné à `[0, maxHealth]` » alors que le chemin de lecture ne bornait pas) ; `KindRefusal::BadPath` (« le jeu de caractères est `[a-z0-9_.-/]` » puis refuse `/`) |
| un argument renommé qui masque la sémantique | **oui, une fois** | `Point::raid_type` porte tantôt un chemin nu (ce que l'échelle compare) tantôt un id complet (ce que le fichier contient) ; `history_compound` écrivait le chemin nu là où Java écrit `minecolonies:<path>` |

## 2. Écarts, corrigés

### 2.1 `animal.rs` — la prémisse fausse la plus coûteuse

| # | Ce que le module affirmait | Ce que le Java dit vraiment | Correction |
| --- | --- | --- | --- |
| A1 | « **Aucun animal ne survit à un redémarrage en Java**, en silence » (`animal.rs:16-33`, `mod.rs:45-51`, `RAPPORT.md` §1, `MANQUANT.md` §2). Le lecteur chercherait `animalManager` « à l'intérieur de lui-même ». | **Faux.** `Colony.write:940` crée un compound vide, `AnimalManager.write:357` y met la clé `animalManager`, `Colony.write:942` pose ce compound sous `animalManager` — et `Colony.read:772` passe à `read` **ce compound-là**, celui qui contient la clé. `AnimalManager.read:280-285` la trouve. Les deux imbrications s'annulent : le fichier tient `{animalManager: {animalManager: {animals, nextID}}}` et la lecture défait les deux niveaux. | Noté de module réécrite (tableau des cinq lignes), `mod.rs` prémisse 3 réécrite, `RAPPORT.md` §1 et `MANQUANT.md` §2 corrigés. **Le code était déjà juste** : `Registry::write` rend exactement le compound que `Colony.write` enveloppe, `Registry::read` prend exactement celui que `Colony.read` lui passe. Deux tests le prouvent désormais. |
| A2 | `Verdict::removes_the_incoming` : « `animalEntity.remove(...)` arrive sur **trois des quatre sorties**, jamais sur `Keep` ». | Il y a **cinq** sorties explicites (`:88`, `:99`, `:108`, `:113`, `:121`) plus la fin `:129` ; le retrait de l'**arrivant** a lieu sur les quatre raisons de `Discard`, en **trois** sites (`:86`, `:98`, `:129`), et **jamais** sur `Attach` (`:104-109`), `Keep` (`:111-114`) ni `Replace` (`:116-122` — qui retire l'**autre** animal). | Doc du champ réécrite avec les trois sites et les trois verdicts non concernés. |
| A3 | `Entry::combat_cooldown` : « borné à `[0, maxHealth]` par `setCombatCooldown` » — mais `entry_from`, qui est `deserializeNBT`, lisait le `f32` brut. | `deserializeNBT:183` lit `maxHealth` (`:182`) **puis** appelle `setCombatCooldown`, qui fait `Math.min(new, maxHealth)` puis `Math.max(0, ·)` (`:406-407`). Un fichier à `combatcooldown = 99` avec `maxhealth = 20` revient donc à **20** en Java. | `entry_from` borne désormais par un `set_combat_cooldown` local, dans l'ordre de Java, NaN compris (`Math.min`/`Math.max` propagent le NaN, `f32::min`/`max` non). Test `a_saved_cooldown_is_clamped_against_the_saved_max_health`. |
| A4 | `Repair::NoUuid` : « Java invente un UUID au prochain **save** (`AnimalData.java:155`) ». | Deux sites, pas un : `:155` (écriture) **et** `:184` (lecture, `contains(TAG_UUID) ? getUUID(...) : UUID.randomUUID()`). L'identité change donc **au chargement même sans sauvegarde**. | Doc du `Repair` et note de module corrigées (les deux lignes citées). |
| A5 | `Repair::NotACompound` : « un élément de la liste qui n'est pas un compound — le `getList` typé de vanilla les filtre et Java ne les voit jamais », alors que la boucle les sautait un par un et **lisait quand même** les compounds voisins. | `AnimalManager.read:303` fait `getList(TAG_ANIMALS, Tag.TAG_COMPOUND)` ; vanilla rend une liste **vide** quand le type d'élément stocké n'est pas `TAG_COMPOUND`, et une liste NBT est homogène : Java ne lit alors **aucun** enregistrement, pas « tous sauf les mauvais ». | `read` rend `NotACompound` une seule fois (premier index fautif) et s'arrête ; le test qui affirmait le contraire est scindé et son attente est tranchée contre le Java. |
| A6 | `Registry::write` : `last_position` écrit tel quel. | `AnimalData.serializeNBT:151` écrit `getManagedAnimal().isPresent() ? entity.blockPosition() : lastPosition` — la position **vivante** quand l'entité est liée. Le port n'a pas d'entité. | Doc de `write` + `MANQUANT.md` §2 : l'appelant doit rafraîchir `Entry::last_position` depuis l'entité avant `write`. Pas de code inventé. |
| A7 | (rien — l'écart est dans **mon** test) Le cas « liste non-compound » attendait **un** `Repair` (`NotACompound`). | Deux règles indépendantes s'appliquent à ce fichier : `:291-298` remet `nextAnimalID` à 1 quand `nextID` est absent ou d'un autre type, **avant** de regarder la liste et **sans journaliser** ; `:301-335` traite ensuite la liste, et seule la branche « pas de liste » journalise (`:334`). Le port a donc raison de rendre deux `Repair`, dans l'ordre de lecture de Java. | Le test couvre les deux, dans l'ordre `NoNextId` puis `NotACompound { index: 0 }`, et un second montage porte `nextID` pour prouver que la liste seule ne produit que `NotACompound`. C'est le seul échec rouge du premier passage de compilation, et il était de mon côté, pas du code. |

Ce qui a été **vérifié et confirmé** dans `animal.rs` (aucune correction) : les
sept clés de `AnimalData` (`id` `:8`, `uuid` `:43`, `pos` `:51`, `owner` `:284`,
`animalhome` `:776`, `combatcooldown` `:778`, `maxhealth` `:779`) et les trois du
manager (`:37-39`) ; la boucle d'id `:238-246` qui ne peut pas échouer (donc
`nextAnimalID` persisté n'est jamais *utilisé* pour choisir un id — c'est un
compteur qui est recalculé, ce que la question du brief demandait) ; le javadoc
`:70` contredit par `:116` ; `nextID` restauré même sans liste (`:290-298`) ;
l'absence de mutation sans clé (`:279-283`) ; l'ordre de `sendPackets` et le
`clearDirty` de la branche « patch » (`:417-430`).

### 2.2 `raid.rs` — la difficulté enregistrée, l'appelant du pass-through, et quatre règles

| # | Citation | Ce que la ligne dit vraiment | Correction |
| --- | --- | --- | --- |
| R1 | « `setPassThroughRaid` (`:1100-1103`) n'a **aucun appelant** » (note de module, `RAPPORT.md` §8, `MANQUANT.md` §1). | **Faux** : `AbstractEntityMinecoloniesRaider.java:363` l'appelle — `onEnterChunk` → `tempColony.getRaiderManager().setPassThroughRaid()` quand un raider entre dans un chunk d'une **autre** colonie. La conséquence devient réelle en jeu : `passingThroughRaidTime > 0` reste vrai à vie (`:741`), donc cette colonie ne remet plus son compteur de nuits à zéro, **même pendant un vrai raid**. | Les trois documents corrigés, avec le site d'appel. |
| R2 | « `raiderEvent` refuse **quatre fois avant d'écrire quoi que ce soit** » (`raid.rs:18-23`, `mod.rs` prémisse 2, doc de `raider_event`). | Trois seulement (`:256`, `:260`, `:275`). La quatrième (`:317`) vient **après** l'écriture de `spawnCountAdjustedDifficulty` (`:269`, `:280-285`). Le test du module disait déjà le contraire de sa doc (il vérifiait `spawn_count_adjusted` après ce refus, mais avec la valeur par défaut — donc sans rien prouver). | Doc de module, `mod.rs`, doc de `raider_event` corrigées ; le test règle maintenant `0.25` avant l'appel et vérifie `1.0` après : la preuve que l'écriture a eu lieu. |
| R3 | `IGNORE_BIOME_CHANCE` : « Une chance sur ce nombre d'ignorer le biome ». | `:366` compare `rand < IGNORE_BIOME_CHANCE` avec `rand = random.nextInt(100)` : **2 sur 100**, et les bandes suivantes sont `> 2 && < 4`, `> 4 && < 6`, `> 6 && < 8` (`:407`, `:412`, `:417`). | Doc de la constante réécrite. |
| R4 | `history_compound` écrivait `raidtype` = le **chemin nu** (`barbarian_raid`). | `RaidSpawnInfo.write:1236` écrit `raidType.toString()`, soit **`minecolonies:barbarian_raid`** ; `fromNBT:1245` le relit par `new ResourceLocation(...)`. Le chemin nu est ce que compare l'échelle (`withExplicitType(…getPath())` `:344`/`:351`), pas ce que porte le fichier. Deux conventions dans un même champ = un port qui rouvre un fichier Java et se retrouve avec des valeurs que `known_raid_type` refuse. | `history_compound` préfixe (idempotent si déjà préfixé), `history_from` retire le namespace ; constante `RAID_NAMESPACE`. Test `a_spawn_record_is_written_as_the_full_id_and_read_back_as_the_bare_path`. |
| R5 | `read` : `nightsRaid` / `delay` / `raidhistory` traités comme absents quand leur type est le mauvais. | Java teste `contains(...)` puis lit : `getInt` rend **0** pour un mauvais type (`:1003-1011`), et `getList` rend une liste vide (`:1018`), donc la liste est **vidée**. Le port gardait la valeur en mémoire. | `read` suit la forme `contains` → `getInt`/`getList`. Tests `a_corrupt_nights_or_delay_key_resets_it_because_java_reads_zero` et la branche `NotACompound`. |
| R6 | `read` de `raidable` : tolérance déclarée lisant `Int`/`Short` comme des booléens. | `:994-1001` fait `contains` puis `getBoolean`, qui est **exact sur le type** : un `IntTag` répond **false**, il ne retombe pas sur le `true` initial. La tolérance donnait donc l'inverse de Java pour un `Int(1)`, et `true` là où Java dit `false` pour une `String`. | Tolérance retirée (`bool_at` supprimé), `matches!(tag, Tag::Byte(v) if v != 0)`. Test `a_raidability_flag_of_another_type_reads_false_like_getboolean`. |
| R7 | `raider_event` posait `difficulty` et `spawns` sur l'entrée d'historique **après** la boucle. | `:455-456` s'exécutent **dans** la boucle, par point accepté. Si le premier point est refusé (`:444`), l'entrée laissée en mémoire garde `difficulty = 0` (`:1152`) et aucun spawn (`:1157`), pas 0,89. | Affectation déplacée dans la boucle. Test `a_first_point_the_ladder_refuses_leaves_the_history_entry_bare`. |
| R8 | `colony_raid_level` : `max_citizens <= 0` → part 0. | `:852` fait `Math.min(1, citizens / maxCitizens)`. `0/0` est NaN et `(int) NaN` vaut 0, mais `3/0` est `+Infinity`, dont le `min` vaut **1** : Java compte alors tous les niveaux. Seul le NaN donne 0. | Garde remplacée par un test de NaN ; `Math.min`/`f64::min` diffèrent sur NaN et c'est dit. Test `a_colony_over_its_cap_stops_growing_and_an_empty_cap_is_the_nan_case`. |
| R9 | `Refusal::SpawnWithoutType` : le throw de `:1245` est « **en dehors** du `try` de `Colony.loadColony`, donc la colonie est perdue ». | Le `try` de `loadColony` est à `:727-744` et **englobe** `c.read(compound)` (`:736`), donc `RaidManager.read` (`Colony.java:839`). Le throw **est** attrapé : `loadColony` journalise et rend `null`, et `IColonyManagerCapability:181-187` saute les colonies nulles. La colonie n'est donc pas chargée — et la sauvegarde suivante la perd —, mais par la voie du `catch`, pas en le contournant. | Doc du refus corrigée (même conclusion, mécanisme exact). |
| R10 | Citations de lignes fausses | `isRaided` compare à `:724` (pas `:723`) ; la condition du compteur est `:741` (pas `:740`) ; `nightsSinceLastRaid == 0` est `:743` (pas `:742`) ; le `else` « Unknown Job type » est `:63-66` ; `isValidSpawnPoint` va de `:646` à `:682` (la doc donnait `:655-673` pour la fonction entière). | Toutes corrigées. |

**Vérifié et confirmé sans correction** dans `raid.rs` : les quatorze constantes
(`:81`, `:86`, `:91`, `:92`, `:97`, `:98`, `:103`, `:115`, `:120`, `:125`, `:130`,
`:140`, `:145`, `:155`) ; `Constants.java:21`/`:27` ; `BIG_HORDE_SIZE` 20 et
`SMALL_HORDE_SIZE` 5 (`ColonyConstants:86`/`:84`) ; les cinq clés de sauvegarde
(`NbtTagConstants:205`, `:210`, `:215`, et `:108-109` pour les deux privées) ;
les cinq clés de `RaidHistory`/`RaidSpawnInfo` (`:1123-1127`, `:1215`) ;
`getDistance2D` = `|dx| + |dz|` (`BlockPosUtil:423-429`) ; les multiplicateurs
7/4/8/2 et leur ordre de `if` (`:658-673`) ; `calculateRaiderAmount` (`:714-718`)
avec le `(int)` **avant** le `min` et le `+1` après ; `getRaidDifficultyModifier`
(`:934-937`) ; `raidThisNight` (`:865-876`) ; `onLostCitizen` (`:941-973`) ;
`onRaidEventFinished` lisant `get(0)` (`:1058`) et `getLostCitizen()` (la
**dernière**, `:1034`) dans la même méthode — l'incohérence est réelle et le test
la fixe ; `deadRaiders` absent de `write` (`:1165-1179`) ; le non-atomisme de
`:444` avant `markDirty` (`:458`) ; le 0,89 de `((int)(x*100))/100.0` (`:456`),
vérifié en binaire (`7/10.0 + 0.2` vaut `0.89999999999999991…`, ×100 = 89,99… →
89 → 0,89).

### 2.3 `jobdata.rs` — un métier qu'on croyait mort

| # | Ce que le module affirmait | Ce que le Java dit vraiment | Correction |
| --- | --- | --- | --- |
| J1 | `job_named` utilisait `Job::from_path` ; le test affirmait qu'un `minecolonies:cookassistant` sauvegardé « ne résout rien plutôt qu'un chef », au motif qu'il « n'a pas d'entrée à lui ». | `ModJobsInitializer.java:298-302` **enregistre** `cookassistant` avec `JobChef::new`. L'id est `@Deprecated` (`ModJobs.java:64-65`) mais le registre le connaît : Java charge un **chef**. Le port effaçait donc le métier de tous les assistants-cuisiniers d'une colonie existante — exactement le défaut « une clé qui change de nom perd la donnée ». | `job_named` passe à `Job::from_saved_path` (qui existait déjà dans `crate::jobs` pour cette raison précise, avec la même citation). Test retourné contre le Java, `cookassistant` sans namespace restant `Foreign`. |
| J2 | « écrit par `AbstractJob.java:192` (`serializeNBT`) et `:233` (`writeToBuffer`) ». | **`writeToBuffer` n'existe pas dans cet arbre.** Le chemin réseau est `serializeToView` (`:204-213`), qui écrit `getKey().toString()` par `buffer.writeUtf` (`:206`) — ce que `createViewFrom:75` relit par `readUtf(32767)`. | Citation remplacée ; la note dit maintenant que `writeToBuffer` n'existe pas. |
| J3 | « rien entre `:33` et `Colony.read` n'attrape » un `type` qui n'est pas une chaîne. | Le `catch` existe, à `Colony.loadColony:727-744` : il journalise et rend `null`, donc **la colonie n'est pas chargée** (`IColonyManagerCapability:181-187`). La conséquence est la même, le mécanisme non. | Doc corrigée. |
| J4 | Citations décalées : `:38-42` (miss registre), `:44` (l'`Optional`), `:64-67` (le `else`), `:33` (le throw), `:85` (`Optional.get`), `:76-83` (le refus réseau). | Les vraies : `:42-46`, `:48`, `:63-66`, `:32`, `:84`, `:78-82` ; `createFrom` va de `:26` à `:69`, `createViewFrom` de `:71` à `:92`. | Toutes corrigées, y compris dans les commentaires de test. |

### 2.4 `interaction.rs` — un `/` n'est pas interdit, et une option ne se saute pas

| # | Ce que le module affirmait | Ce que le Java dit vraiment | Correction |
| --- | --- | --- | --- |
| I1 | `kind_named` refusait `/` en même temps que `:` (`value.contains(':') \|\| value.contains('/')`), et la doc justifiait « le jeu de caractères est `[a-z0-9_.-/]` ». | `ResourceLocation.VALID_PATH` est `[a-z0-9/._-]+` : **le `/` est licite**. `new ResourceLocation("minecolonies", "pos/x")` réussit, puis `getValue` rend `null` et `.getProducer()` lève (`:28`) — la voie NPE, pas le throw du constructeur. Inversement une majuscule (`Pos`) lève, et le port la laissait passer comme « inconnue ». | Charset vanilla implémenté exactement ; `pos/x` → `Unknown` (nouveau test `a_slash_is_a_path_character_so_it_reaches_the_registry_instead_of_throwing`), `Pos` → `BadPath`. L'ancien test qui attendait `BadPath` pour `pos/x` est tranché contre le Java. |
| I2 | `chat_options` **sautait** un élément de liste sans clé `chatoption`. | `CitizenData.java:1501` fait `handlerTagList.getCompound(i).getCompound(TAG_CHAT_OPTION)` : `getCompound` rend un compound **vide** pour une clé absente ou d'un autre type, et `:1494` boucle sur **chaque** élément. Un élément nu donne donc une option (qui lit `standard`, faute de `handlertype`), pas zéro. Le port comptait une option de moins que Java. | `chat_options` rend une option par élément (compound vide statique) ; une liste dont les éléments ne sont pas tous des compounds est lue comme **vide**, ce que fait le `getList` typé de `:1493`. Test `one_refused_chat_option_costs_that_option_and_the_rest_are_read` mis à jour (attente tranchée contre le Java) + cas « liste d'entiers ». |
| I3 | « `SimpleNotificationInteraction` n'est produit par aucune entrée du tout » — donc `simplenotification` ne peut pas apparaître dans une sauvegarde. | Aucune **entrée de registre** ne le construit (c'est le quirk), mais deux sites le font directement : `ItemAssistantHammer.java:365` et `CitizenSleepHandler.java:274`, via `citizen.triggerInteraction(...)` (`CitizenData.java:1713-1723`) qui l'ajoute aux options et marque la colonie à sauver. Une sauvegarde **peut** donc porter `simplenotification`, une fois : au rechargement l'entrée le reconstruit en `StandardInteraction` et il se re-sauve `standard`. | Note de module corrigée : le quirk est réel, la classe n'est pas morte, et la valeur « bouge une fois ». `saved_as` reste juste (il décrit l'état **après** rechargement), et c'est dit. |
| I4 | Citations décalées : `:45-48` (le `else`), `:31-43` (le `try`), `:26-27` (le constructeur). | `:42-45`, `:31-40`, `:26`. | Corrigées (y compris `RAPPORT.md` §10). |

**Vérifié et confirmé sans correction** dans `interaction.rs` : les trois clés
(`NbtTagConstants:497`, `:498`, `:668`) ; les sept ids et leur ordre
(`ModInteractionResponseHandlers:16-22`, `ModInteractionsInitializer:21-55`) ;
les sept producteurs, `simplenotification → StandardInteraction` compris
(`:26-29`) ; les six `getType()` retournant `getPath()`
(`StandardInteraction:79-82`, `PosBasedInteraction:135-138`, …) et
`AbstractInteractionResponseHandler.serializeNBT:118` qui écrit `handlertype` ;
l'ordre résoudre → construire → restaurer ; le `try` par élément de
`CitizenData:1496-1508` qui fait qu'une option refusée coûte une option ; le
`handler.getId()` (`:1502`) non gardé dont le NPE est ce que `:1504` journalise.

## 3. Tests

**8 ajoutés** (42 → **50**), aucun supprimé, aucun désactivé, aucune attente
réécrite « pour que ça passe » :

| Test | Ce qu'il fixe | Java |
| --- | --- | --- |
| `animal::the_colony_level_wrap_is_symmetric_so_java_does_not_lose_its_animals` | les deux imbrications s'annulent, l'animal revient avec sa position | `Colony.write:940-942`, `Colony.read:772`, `AnimalManager.read:280-285` |
| `animal::a_saved_cooldown_is_clamped_against_the_saved_max_health` | 99 → 20, −4 → 0 | `deserializeNBT:183`, `setCombatCooldown:404-408` |
| `interaction::a_slash_is_a_path_character_so_it_reaches_the_registry_instead_of_throwing` | `pos/x` est un miss de registre, pas un throw | `VALID_PATH`, `:28` |
| `raid::a_corrupt_nights_or_delay_key_resets_it_because_java_reads_zero` | mauvais type → 0 ; clé absente → valeur gardée | `:1003-1011` |
| `raid::a_raidability_flag_of_another_type_reads_false_like_getboolean` | `Int(1)` → non raidable ; absent → raidable | `:994-1001` |
| `raid::a_spawn_record_is_written_as_the_full_id_and_read_back_as_the_bare_path` | `minecolonies:barbarian_raid` écrit, chemin nu relu | `:1236`, `:1245` |
| `raid::a_colony_over_its_cap_stops_growing_and_an_empty_cap_is_the_nan_case` | `3/0` → part 1 ; `0/0` → 0 | `:852-853` |
| `raid::a_first_point_the_ladder_refuses_leaves_the_history_entry_bare` | refus au premier point → `difficulty = 0`, aucun spawn | `:444`, `:455-456`, `:1152`, `:1157` |

**5 tests modifiés** parce que leur attente était fausse au regard du Java (et
non parce qu'ils échouaient après une correction) :

1. `jobdata::a_path_no_job_answers_to_is_unknown_including_the_deprecated_one` →
   `…but_the_deprecated_id_still_resolves` : `cookassistant` → `Job::Chef`
   (`ModJobsInitializer:298-302`).
2. `interaction::a_namespaced_or_empty_value_is_the_throw_java_leaves_uncaught` :
   `pos/x` n'y est plus (déplacé dans le nouveau test), `Pos` y entre.
3. `interaction::one_refused_chat_option_…` : l'élément sans `chatoption` produit
   une option `standard` (`CitizenData:1501`) + cas liste d'entiers.
4. `animal::a_missing_manager_tag_…` : le mélange `[Int(1), Compound(id 4)]`
   annonçait `ids() == [4]` ; Java lit **0** enregistrement
   (`getList(…, TAG_COMPOUND)`), donc `ids()` vide et `NotACompound { index: 0 }`.
   Le même montage omettait `nextID`, que `:291-298` remet à 1 **silencieusement** :
   le port rend donc `[NoNextId, NotACompound { index: 0 }]`, dans l'ordre de
   lecture de Java (voir A7), et un second montage avec `nextID` isole la règle
   de liste.
5. `raid::no_write_happens_before_a_refusal` → `the_three_early_refusals_write_nothing_and_the_fourth_writes_the_size` :
   même contenu, plus la preuve que `spawnCountAdjustedDifficulty` est écrit avant
   le refus `:317` (réglé à 0,25 puis vérifié à 1,0).

## 4. Divergences assumées, qui restent

- **Ordre d'itération.** `AnimalManager` marche une `HashMap` (`:44`), donc tout
  ce qu'il rend a un ordre non spécifié ; le port trie par id (`BTreeMap`) pour
  qu'un test et un paquet soient reproductibles. Déjà déclaré, conservé.
- **`sendPackets` et les joueurs.** Java envoie à `newSubscribers ∪ closeSubscribers`
  (un `HashSet`), donc sans ordre ; le port rend un `Plan` (qui envoyer, quoi
  rafraîchir) et laisse l'itération des joueurs à l'appelant. Conservé.
- **Charset de `ResourceLocation`.** Deux endroits sont plus permissifs que
  Java : un nom de métier dans `jobdata` (déjà dans `MANQUANT.md` §3) et un
  `raidtype` dans `raid::history_from`. Java lève sur une majuscule ou une
  espace, le port accepte et résout ensuite. Conservé dans les deux cas : la
  permissivité ne perd jamais de donnée, elle en lit plus.
- **`Point::raid_type`** ne peut pas dire « le type que l'échelle a produit » pour
  un point donné (Java le réécrit en cours de route, `:344`, `:351`, et
  `skyRaiders` peut sauver un type non demandé). Le port reflète le résultat, pas
  la réécriture — c'est dans `MANQUANT.md` §1 depuis le début.

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé ni testé** (consigne de la session : le verrou de
   compilation appartient à l'orchestrateur). Les 50 tests, les `static`/`const`
   ajoutés et le `matches!` sur un `&Tag` sont relus à la main, pas exécutés.
2. **`ResourceLocation` n'est pas dans cet arbre.** `VALID_PATH = [a-z0-9/._-]+`
   vient de la vanille 1.20.1, pas d'un fichier du dépôt : c'est, avec le point 3,
   l'une des deux affirmations de ce rapport qu'on ne peut pas pointer par un
   `fichier.java:ligne` **local**.
3. **Le comportement de `Component.Serializer.fromJson("")`** (une option vide,
   cas I2) décide si Java insère une interaction à `inquiry` nulle ou lève : les
   deux sont attrapés par le `try` de `CitizenData:1496-1508`, donc le coût est
   le même, mais je n'ai pas pu lire la vanille pour trancher. Le port, lui, ne
   dépend pas de cette réponse : il rend une option `Standard` et laisse le
   décodeur de l'appelant décider.
4. **Les appelants réels de `Registry::write`/`read`** : personne dans le dépôt
   (aucun module hors `manager_03` ne cite `manager_03` à ce jour). La forme
   écrite est donc validée contre le Java, pas contre un usage vivant.
5. **`RAPPORT.md` § « Vérification »** parlait de six passages de `port-check` et
   d'une crate sonde `/tmp/m03probe` : je n'ai pas relancé ces mesures, et l'état
   d'alors ne vaut plus (50 tests au lieu de 42). C'est signalé dans le fichier.

## 6. Commande de vérification (non lancée, par consigne)

```sh
ssh deb '/home/zaccou/bin/port-check manager_03'
# puis, si le vert ne couvre que le module :
ssh deb '/home/zaccou/bin/port-check manager_03 --tests'
```

Les erreurs qui citeront d'autres dossiers (`ai_work_*`, `ui_window_*`,
`manager_04`) viennent d'autres agents ; celles qui citeront `manager_03` sont à
moi. Deux retours de compilation déjà traités :

1. `raid.rs:1591` — `a_first_point_the_ladder_refuses_…` passait `&two_points()`
   (un `&Vec<Point>`) là où `raider_event` attend `&Env` : il construit maintenant
   un `Env` par le helper `env(&points)`, comme les huit autres appels du fichier
   (vérifiés un par un).
2. `animal.rs:999` — `a_missing_manager_tag_…` attendait un `Repair` là où le
   fichier en produit deux (`NoNextId` puis `NotACompound`), et les deux sont
   justes au regard de `:291-298` puis `:301-335` (voir A7). L'attente est
   corrigée et doublée d'un montage qui isole la règle de liste.
