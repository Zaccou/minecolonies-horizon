# Audit — classes Java jamais citées, rangs 161 à 201 (41 classes)

**Verdict général : mesuré, pas opiné.** Chaque famille et chaque classe
isolée porte un compteur ou un `fichier:ligne` vérifiable. Ce document
ferme la série ouverte par `AUDIT_CLASSES_NON_CITEES.md` : c'est la suite de
`AUDIT_CLASSES_NON_CITEES_8.md` (T-0195, rangs 121-160), dans la même forme.
**Celui-ci est le dernier des neuf documents de la série** : avec lui, les
rangs 1 à 201 sont couverts, et la section finale (§ « Fin de série ») dit
combien des 81 classes des rangs 121-201 sont vraiment portables.

## Mesure

- **SHA des preuves** : `5a687d8e975dc61c4b8585d29b51591d38a2d06a`
  (base du worktree, `fusion T-0195` ; mesure du 11/12/2026) — chaque preuve
  `fichier:ligne` ci-dessous a été rouverte sur l'arbre de ce commit.
- **Compte et fraîcheur** : `etat.json` (commit `d3b3e86e`) donnait **202**
  classes jamais citées ; re-mesure sur l'arbre d'intégration au commit
  `c99ad364` (`fusion T-0190`) : **201** (`src/citizen_handlers/speech.rs`
  cite désormais `EventType.java`). Les rangs ci-dessous sont ceux de la
  table du ticket T-0196 (rangs **161-201**), non recalculés.
- **Tranche** : rangs **161-201**, soit **41 classes**. La table du ticket
  additionne **612** lignes Java ; **mon total mesuré par `wc -l` est 571**,
  soit un écart de **41 lignes, exactement 1 par classe** — le même écart
  que dans le `_8` (chaque fichier fait une ligne de moins au `wc -l`).
  Tous les compteurs « Lig. » de ce document sont les valeurs `wc -l`
  mesurées le 11/12/2026.
- **« Citée »** = définition de `port-etat.py` : `\b<Classe>\.java\b` dans
  les `*.rs` de `src/`. Compte **0** pour chacune des quarante et une classes.
- **Recontrôle des 41 d'un coup** : une seule boucle (chemin Java + `wc -l`,
  code Java épuré des commentaires, occurrences Rust du nom nu et dans les
  `MANQUANT.md`), sortie dans **`/tmp/verif.txt`** (438 lignes). Les comptes
  de fichiers Rust reproduisent la colonne de la table du ticket (ex.
  `ITickingModule` : 1 fichier Rust, la clé du conteneur ; `Status` :
  21 fichiers, tous homonymes — voir sa ligne).

## Méthode (celle des huit tranches précédentes)

Verdicts, dans cet ordre de priorité, un seul par classe :

1. `portee ailleurs` — une implémentation Rust du comportement existe
   (type, fonction) ; un nom dans une table ou un catalogue ne suffit pas ;
2. `API manquante` — un `MANQUANT.md` de l'arbre mesuré nomme le primitif
   SDK absent qui bloque la classe ;
3. `client hors SPEC` — GUI, rendu, intégration d'un autre mod
   (`projects/port-horizon/SPEC.md:28`) ;
4. `classe morte` — le nom n'apparaît nulle part hors de son propre
   fichier Java (commande `grep` et compte 0 donnés) ;
5. `a porter` sinon — résiduel, avec ce qui manque dit en une ligne.

Chemins Java relatifs à la racine Java
(`minecolonies-src/src/main/java/com/minecolonies/...`).
Un tableau par famille (une verdict, une preuve qui vaut pour la famille) ;
les classes hors famille — ou de verdict différent de leur famille de
paquet, comme la n°155 du `_8` — ont leur ligne propre, verdict et preuve
comprises. Le rang 200 (`package-info`) n'est pas une classe : une ligne.

## Les familles

### Gabarits d'objectifs de quête — `core/quests/objectives` (3 classes, 53 lig.)

`IKillEntityObjectiveTemplate` (n°161, 19), `IPlaceBlockObjectiveTemplate`
(n°162, 19), `IResearchObjectiveTemplate` (n°182, 15).

| Verdict | Preuve |
|---|---|
| `portee ailleurs` | Java : une méthode chacun — `onEntityKill` (`IKillEntityObjectiveTemplate.java:18`), `onBlockPlace` (`IPlaceBlockObjectiveTemplate.java:18`), `onResearchCompletion` (`IResearchObjectiveTemplate.java:14`). Rust : les trois callbacks sont réunis en un lieu, `Objective::observe` (`src/quests/objective.rs:671`, doc :668-670 nommant les cinq callbacks `onBlockBreak`/`onBlockPlace`/`onEntityKill`/`onBuildingUpgrade`/`onResearchCompletion`), sur les variantes `PlaceBlock` (`:346`), `KillEntity` (`:354`) et `Research` (`:387`) de l'enum `Objective` (`:330`) ; l'en-tête du module énumère les six interfaces sœurs (`:6-9`). Limites : pas de trait par gabarit — les callbacks deviennent des bras de `observe`, et la recherche déjà finie au départ est lue chez l'appelant (`src/quests/instance.rs:103-121`). |

### Constantes de sons — `api/sounds` (3 classes, 49 lig.)

`RaidSounds` (n°163, 19), `MercenarySounds` (n°174, 16), `TavernSounds`
(n°184, 14).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : que des champs `ModSoundEvents.getSoundID(...)` — 8 ids raid (`RaidSounds.java:11-18`), 6 ids `mob.mercenary.*` (`MercenarySounds.java:10-15`), 1 thème (`TavernSounds.java:13`). Rust : les trois noms ont **0** occurrence (`/tmp/verif.txt`), et les ids eux-mêmes aussi — `raid_alert`, `tavern_theme`, `mob.mercenary` : **0** fichier sous `data/`, `assets/` ou `src/` (grep du 11/12/2026). Les manques sont nommés : le son de raid n'est pas joué (`src/manager_03/MANQUANT.md:19`, « les messages et le son (`MessageUtils`, `PlayAudioMessage`, `RaidSounds`) ») et aucune déclaration d'événement sonore n'existe côté SDK (`src/entity_mobs_api/MANQUANT.md:59`, M-3 ; « aucun `declare_sound_event` », `:67`) — le seul chemin nommé est `assets/<mod>/sounds.json` (`:70-78`), non écrit. Reste : déclarer les 15 ids et leurs sites de jeu. Ce n'est pas l'`API manquante` du n°186 ni des `SoundsJson` du `_2` : un chemin contenu existe et est accepté par la clôture du paquet (`entity_mobs_api/MANQUANT.md:70-72`). |

### Modules de bâtiment à callback — `api/colony/buildings/modules` (4 classes, 67 lig.)

`IAltersRequiredItems` (n°166, 18), `ICreatesResolversModule` (n°170, 17),
`ITickingModule` (n°177, 16), `IAltersBuildingFootprint` (n°178, 16).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : une méthode chacun — `alterItemsToBeKept` (`IAltersRequiredItems.java:17`), `createResolvers` (`ICreatesResolversModule.java:16`), `onColonyTick` par défaut (`ITickingModule.java:15`), `getAdditionalCorners` (`IAltersBuildingFootprint.java:15`). Rust : les quatre ne sont que des clés du conteneur (`src/colony_modules/container.rs:41,42,47,56` : `AltersFootprint`, `AltersRequiredItems`, `CreatesResolvers`, `Ticking`) ; aucun dispatch ne les appelle — `grep -rn "on_colony_tick\|create_resolvers\|additional_corners\|alter_items" src/colony_modules` = **0**, et le manque nourriture est nommé : `alterItemsToBeKept` « absent » (`src/colony_buildings/MANQUANT.md:136`). Même constat que la famille modules du `_8` : le tick de tombe (`src/tile_entities/grave.rs:134`) est un tick de block entity, pas le `onColonyTick` de module. |

### Interfaces de job à crochet — `api/colony/jobs` (2 classes, 30 lig.)

`IJobWithExternalWorkStations` (n°165, 18), `IJobWithColonyFlag` (n°187, 12).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `getWorkStations` (`IJobWithExternalWorkStations.java:17`), corps chez `JobQuarrier.java:96` ; `onColonyFlagChanged` (`IJobWithColonyFlag.java:11`), corps chez `JobKnight.java:104`. Rust : les deux noms ont **0** occurrence (`/tmp/verif.txt`) ; `work_station`/`getWorkStations` : **0** occurrence Rust ; le motif du drapeau sur le bouclier du chevalier est dit « **non portée** » (`src/entity_ai/MANQUANT.md:292`). Reste : la liste des stations externes du carriers/quarrier et le crochet de changement de drapeau. |

### Travaux de pathfinding — `core/entity/pathfinding/pathjobs` (2 classes, 27 lig.)

`IDestinationPathJob` (n°173, 16), `ISearchPathJob` (n°190, 11).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `getDestination` (`IDestinationPathJob.java:15`), `getEndNodeScore(MNode)` (`ISearchPathJob.java:10`, implémenteurs `PathJobFindTree`, `PathJobFindWater`, `PathJobCanSee`…). Rust : le trait porté `PathJob` (`src/pathfinding_api/job.rs:49-61`) n'a ni membre destination ni membre score — `start`/`options`/`run` seulement ; seul `WalkJob` porte sa destination, en champ du job construit (`job.rs:89-91`, `Job::MoveToLocation { destination }` lu `:141`) ; les treize autres jobs « need a goal test the search cannot ask » (`job.rs:33`), coût nommé (`src/pathfinding_api/MANQUANT.md:48-60` : une seule destination exacte, `Request.goal: Pos` `:50`). La garde « job précédent sans destination » est, elle, portée chez l'appelant (`Cells.previous_loaded`, `src/navigation/admit.rs:155-161`). Reste : le membre destination du trait et le score de nœud final des jobs de recherche. |

### États de l'IA sans enum porté — `api/entity/ai`, `statemachine/states` (3 classes, 39 lig.)

`EntityState` (n°181, 16), `Status` (n°183, 15), `IStateAI` (n°198, 8).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `EntityState` est l'enum du cycle de vie (`INIT`/`ACTIVE_SERVER`/`ACTIVE_CLIENT`/`INACTIVE`, `EntityState.java:9-15`), transitions posées dans `EntityCitizen.java:269-279` ; `Status` est l'enum à 7 valeurs des AI de job (`Status.java:8-14`) ; `IStateAI` est une interface vide (`IStateAI.java:6-8`). Rust, par membre : `EntityState` n'a que deux mentions en doc (`src/citizens/state.rs:60`, `src/entity_ai/goals.rs:1356`) et `ACTIVE_SERVER`/`ActiveServer` = **0** occurrence — le cycle INIT→actif n'est branché nulle part ; `Status` est un homonyme tombé : les 21 fichiers Rust citent `citizens::state::Status` (`src/citizens/state.rs:114` : `Eat`/`House`/`Raided`/`Mourning`/`BadWeather`/`Sleep`/`Sick`/`Working`, le `VisibleCitizenStatus` des couches `:3-16`), aucun des `GETTING_ITEMS`/`NEED_ASSISTANCE`/`PATHFINDING_ERROR` Java (grep = **0**) — seul `JobStatus` (`src/ai/worker.rs:238`, trois valeurs) couvre l'usage écran ; `IStateAI` n'a que deux mentions en doc, et le registre porté ne couvre que les quatre AI de mob (`StateTask`, `src/entity_mobs_behaviour/goals.rs:201-215`). Reste : le cycle de vie d'entité, les 7 valeurs de statut de job, et le marqueur — ce dernier sans comportement propre (voir § résiduels). |

## Les classes isolées (24 classes)

| Rang | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 164 | DebugTranslationConstants | api/util/constant/translation | 18 | portee ailleurs | Java : quatre chaînes (`DebugTranslationConstants.java:11-17`). Rust : trois sont portées mot pour mot (`DEBUG_NO_CLOSE_COLONY`/`DEBUG_NEXT_COLONY`/`DEBUG_BLOCKS_FROM_CENTER`, `src/game_events/client_event_handler.rs:53-58`). Limite : la quatrième, `DEBUG_WARNING_CITIZEN_LOAD_FAILURE` (`:17`), = **0** occurrence Rust (grep `citizenloadfailure` du 11/12/2026). |
| 167 | IBuildingBrowsableBlock | api/blocks/interfaces | 18 | portee ailleurs | Java : `shouldBrowseBuildings` par défaut `true` (`IBuildingBrowsableBlock.java:14-17`), aucun implémenteur ne le surcharge (grep du 11/12/2026 : seul le défaut et le site `ClientEventHandler.java:497`). Rust : la décision complète est `browse_click(..., browsable)` (`src/game_events/client_event_handler.rs:399-408`, testée `:620-625`). Limite : le branchement reste un hook absent (`Carrier::hook("right_click_item")`, `src/game_events/table.rs:396`) et le booléen `browsable` est fourni par l'appelant. |
| 168 | ColonyConnectionModule | core/colony/buildings/modules | 17 | a porter | Java : `serializeToView` **vide** (`ColonyConnectionModule.java:13-16`), rien d'autre. Rust : une ligne de catalogue (`"colony_connections" | "ColonyConnectionModule" | data()`, `src/building/behaviour/modules.rs:317`) — insuffisante seule (méthode). Résiduel sans comportement : il n'y a rien à écrire, comme `IPersistentModule` (n°154 du `_8`). |
| 169 | AllTowersCriterionInstance | api/advancements/all_towers | 17 | portee ailleurs | Java : constructeur seul, `super(CRITERION_ALL_TOWERS, ANY)` (`AllTowersCriterionInstance.java:13-16`). Rust : la déclaration du critère est portée (`Trigger::AllBarracksTowers`, `class: "AllTowersCriterionInstance"`, `src/advancements_api/trigger.rs:317-329`), mappée depuis l'événement (`:499`) et testée (`:604-605`, `:623`). Limite : pas d'objet instance — une ligne de table de déclarations. |
| 171 | AssigningStrategy | api/colony/requestsystem/manager | 17 | a porter | Java : enum `PRIORITY_BASED`/`FASTEST_FIRST` (`AssigningStrategy.java:11,16`), défaut `PRIORITY_BASED` (`IRequest.java:37-39`), branche lue dans `RequestHandler.java:114`. Rust : `AssigningStrategy`/`priority_based`/`fastest_first` = **0** occurrence (grep du 11/12/2026) ; l'assignation portée ne connaît qu'une voie (`src/rs_management/manager.rs:84`). Reste : la branche `FASTEST_FIRST`. |
| 172 | IWorldNameableModifiable | api/inventory/api | 17 | a porter | Java : `setName` (`IWorldNameableModifiable.java:16`), seul implémenteur `CombinedItemHandler` (`:23`), corps `:329`, relu du NBT `:128`. Rust : `set_name` sous `src/inventory/` = **0** fichier (grep du 11/12/2026) ; les `Unnameable` de `src/inventory/engine.rs:118,157` nomment un id inconnu, pas un nom de conteneur. Reste : le nom du conteneur combiné et sa clé NBT. |
| 175 | IVisitorViewData | api/colony | 16 | portee ailleurs | Java : `getRecruitCost` (`IVisitorViewData.java:15`) sur la vue visiteur. Rust : le getter est porté sur la donnée (`Visitor::recruit_cost`, `src/entity/visitor/mod.rs:259`, doc `rcostqty`, setter `:264`). Limite : le transport de vue reste des octets opaques (`ColonyVisitorViewData.visitors: Vec<u8>`, `src/network/views.rs:311`, §1 `:13-33`) — le champ n'est pas décodé côté client. |
| 176 | IModEvent | api/eventbus | 16 | portee ailleurs | Java : seule méthode `getEventId` (`IModEvent.java:15`). Rust : `EventId(u64)` (`src/events/payload.rs:39`, `UNASSIGNED` `:43`) porté par chaque variante du payload (`id: EventId` dès `:195`). Limites nommées : l'id n'est plus un `UUID.randomUUID()` mais un compteur attribué au premier `post` (`src/events/MANQUANT.md:16-24` §1 ; même dette `src/building_events_api/MANQUANT.md:17`) — pas unique entre deux processus. |
| 179 | ITokenHandler | api/colony/requestsystem/management | 16 | portee ailleurs | Java : `getManager` (`:8`) et `generateNewToken` (`:15`). Rust : `Tokens` est nommé « the port's `ITokenHandler` » (`src/rs_management/requester.rs:156`) et `generateNewToken` = `Tokens::take` (`src/colony_requests/token.rs:95,113`), consommé par `for_building` (`requester.rs:162-170`). Limite : `getManager` n'a pas d'équivalent — le manager est tenu par l'appelant, pas par le jeton. |
| 180 | IGuardTypeDataManager | api/colony/guardtype/registry | 16 | portee ailleurs | Java : `getFrom(ResourceLocation)` (`IGuardTypeDataManager.java:15`) + proxy `getInstance` (`:10-13`). Rust : le lookup est porté tel quel, refus nommés compris (`get_from`, `src/manager_02/guard_type.rs:198-209`, en-tête `:1-9` citant les deux fichiers Java). Limite assumée : `getFrom` n'a aucun appelant en Java (« the guard type a building picks its guard from comes through the *job* », `guard_type.rs:23-27`) — le port ajoute `for_job` (`:215`) sans toucher l'original. |
| 185 | IColonyCampFireRaidEvent | api/colony/colonyEvents | 14 | a porter | Java : `setCampFireTime` (`IColonyCampFireRaidEvent.java:13`), appelé au coup sur le raider (`AbstractEntityMinecoloniesRaider.java:453-457`). Rust : le drapeau de la règle existe (`Outcome::Lands.campfire`, doc `src/entity_mobs/damage.rs:316`) mais personne ne le consomme — « le port n'a **ni campfire ni phase de préparation** » (`src/entity_mobs/MANQUANT.md:494`, M-16 ; signature proposée `:503-506`). Reste : l'événement de feu de camp et sa remise à zéro. |
| 186 | IJsonSerializable | core/generation | 12 | API manquante | Java : `serialize`/`deserialize` (`IJsonSerializable.java:9,11`), seul implémenteur `SoundsJson.java:13`. Rust : **0** occurrence du nom. Le primitif bloquant est nommé : la génération datagen n'a pas d'équivalent cargo (`src/game_events/MANQUANT.md:187`, « une commande `cargo horizon-mod datagen` ») — le même primitif que pour son seul implémenteur `SoundsJson` (n°42 du `_2`, déjà `API manquante` au même titre). |
| 188 | IJobRegistry | api/colony/jobs/registry | 12 | portee ailleurs | Java : `getInstance` rend le `IForgeRegistry<JobEntry>` (`IJobRegistry.java:8-11`). Rust : « **The registry is not duplicated here** » (`src/manager_03/jobdata.rs:10`) et le registre vit dans `crate::jobs::Job::from_path` (`src/jobs/job.rs:141` ; « Le registre n'est pas ici », `src/manager_03/MANQUANT.md:61`). Limite : pas de registre Forge typé — une résolution id→job. |
| 189 | DesiredActivity | api/entity/ai | 12 | classe morte | Enum `SLEEP`/`IDLE`/`MOURN`/`WORK` (`DesiredActivity.java:8-11`) que **rien** ne cite : `grep -rnw DesiredActivity minecolonies-src/src/main/java | grep -v DesiredActivity.java` = **0** fichier (mesuré, sources) ; 0 occurrence Rust et 0 dans un `MANQUANT.md` (`/tmp/verif.txt`). Porter cette classe produirait du code mort. |
| 191 | IChatPriority | api/colony/interactionhandling | 11 | a porter | Java : `getPriority` (`IChatPriority.java:10`), corps `ordinal()` chez `ChatPriority`. Rust : « l'ordre des interactions n'est pas porté ici » (`src/colony_modules/MANQUANT.md:112-114` §9) et la relecture par ordinal (`:115-118`) lève sur un entier hors 0-4. Reste : l'enum porté avec relecture en refus nommé, et le tri des interactions. |
| 192 | IRequesterFactory | api/colony/requestsystem/requester | 11 | classe morte | Interface vide `extends IFactory<Input, Output>` (`IRequesterFactory.java:8-11`) que **rien** ne cite : `grep -rnw IRequesterFactory minecolonies-src/src/main/java | grep -v IRequesterFactory.java` = **0** fichier (mesuré) ; 0 Rust, 0 `MANQUANT.md`. Ni implémenteur ni usage : classe morte. |
| 193 | IRSComponentBlock | api/blocks/interfaces | 10 | portee ailleurs | Java : interface vide (`IRSComponentBlock.java:8-10`), implémenteurs `BlockStash.java:33` et `BlockPostBox.java:20`, testée en `instanceof` à `EventHandler.java:639`. Rust : les deux blocs sont des kinds distincts hors huttes (`Kind::Postbox`/`Kind::Stash`, `src/blocks/huts.rs:344-359`) et le test devient un choix d'appelant documenté (`src/game_events/event_handler.rs:367-374`). Limite : pas de trait marqueur — le kind écrit la réponse. |
| 194 | IScepter | api/items | 9 | a porter | Java : interface vide (`IScepter.java:6-9`), un seul site de test : le refus `!(item instanceof IScepter)` de `GiveToolMessage.java:69`. Rust : les cinq sceptres sont catalogués (`src/items/mod.rs:403,448`) mais le module dit lui-même que ces contrats « have no reader » (`:10-12`), et `GiveTool` n'est qu'un transport (`src/network/buildings.rs:449-468`) — l'exécution qui refuse n'y est pas. Résiduel : le test chez l'appelant, rien d'autre. |
| 195 | AbstractBlockMinecoloniesContainer | api/blocks | 9 | portee ailleurs | Java : constructeur seul déléguant à `super` (`AbstractBlockMinecoloniesContainer.java:3-8`), sous-classe `AbstractBlockMinecoloniesDefault`. Rust : même régime que ses sœurs du `_8` — enregistrement déclaratif, « **86 blocks are registered** » (`src/blocks/mod.rs:5`), les huttes conteneurs dans la table (`src/blocks/huts.rs`). Limite : aucune classe de base typée, seulement les tables et le contenu. |
| 196 | NameConstants | api/util/constant | 9 | classe morte | Classe au corps vide : la Javadoc annonce « Array of male first names » et ne déclare rien (`NameConstants.java:5-9`), dit au `MANQUANT.md` : « vide … Les noms vivent dans `data/` » (`src/util_api/MANQUANT.md:137`). Et le nom n'apparaît nulle part ailleurs : `grep -rnw NameConstants minecolonies-src/src/main/java | grep -v NameConstants.java` = **0** fichier ; 0 Rust. Classe morte — le `MANQUANT.md` explique le vide, le grep tranche le verdict. |
| 197 | ProgressTranslationConstants | api/util/constant/translation | 9 | a porter | Java : une chaîne (`PROGRESS_SUPPLY_CHEST_PLACED`, `ProgressTranslationConstants.java:8`). Rust : `supplies_placed`/`PROGRESS_SUPPLY` = **0** occurrence dans les `*.rs` ; la ligne de progression portée est calculée sans la clé (`progress_label`, `src/ui_window_06/resources.rs:274`). Reste : la clé chez son consommateur — résiduel d'une chaîne. |
| 199 | IStateEventType | api/entity/ai/statemachine/states | 8 | portee ailleurs | Java : interface vide (`IStateEventType.java:6-8`), seul implémenteur `AIBlockingEventType` (`:6`, trois valeurs). Rust : l'implémenteur est porté tel quel — `EventType::{AiBlocking, StateBlocking, Event}` (`src/colony_modules/transition.rs:32-40`, « les trois, dans l'ordre Java » `:38`, `java_name` `:60`). Limite : pas de trait — l'enum fermé suffit, un seul implémenteur existe. |
| 200 | package-info | core/items | 6 | classe morte | Pas une classe : le fichier ne déclare que le paquet (`package-info.java:1`, `package com.minecolonies.core.items;`). Le stem est commun à **35** fichiers `package-info.java` dans l'arbre Java (mesuré : `find … -name package-info.java | wc -l` = 35). Aucun comportement à porter, dans aucun des 35. |
| 201 | IChiefSwordItem | api/items | 6 | portee ailleurs | Java : interface vide (`IChiefSwordItem.java:3-6`), seul site de test : l'aura du chef (`AbstractEntityMinecoloniesRaider.java:332`). Rust : l'item est catalogué (`chiefsword`, `src/items/mod.rs:424-426`) et le test est un booléen d'entrée (`chief_sword`, `src/entity_mobs/life.rs:282-284`, consommé par le test de l'aura `:994`). Limite : le booléen est fourni par l'appelant — pas de trait marqueur. |

## Totaux par verdict (rangs 161-201)

| Verdict | Classes | Lignes Java (`wc -l` mesurées) | Détail |
|---|---|---|---|
| `portee ailleurs` | 15 | 215 | famille objectifs (3) ; isolées n° 164, 167, 169, 175, 176, 179, 180, 188, 193, 195, 199, 201 |
| `API manquante` | 1 | 12 | n° 186 |
| `client hors SPEC` | 0 | 0 | — |
| `classe morte` | 4 | 38 | n° 189, 192, 196, 200 |
| `a porter` | 21 | 306 | familles sons (3), modules (4), jobs (2), pathjobs (2), états IA (3) ; isolées n° 168, 171, 172, 185, 191, 194, 197 |
| **Total** | **41** | **571** | |

- Contrôle de somme : 15+1+0+4+21 = **41** classes ; familles (17 classes,
  265 lignes) + isolées (24 classes, 306 lignes) = 41 classes, 571 lignes ;
  par verdict 215+12+0+38+306 = **571**. L'écart avec les 612 lignes de la
  table du ticket est les 41 lignes de `wc -l` vues en `Mesure`.
- Pourquoi zéro `client hors SPEC` : les deux candidates client de la
  tranche sont déjà portées côté décision — le clic de navigation
  (`browse_click`, n°167) et les chaînes du debug screen (n°164) vivent
  dans `src/game_events/client_event_handler.rs` ; il ne reste aucun
  renderer ni GUI dans les rangs 161-201.
- Pourquoi quatre `classe morte` d'un coup : c'est le sol de la tranche —
  un enum sans aucun citant (n°189), une interface sans implémenteur ni
  usage (n°192), une classe au corps vide (n°196) et un `package-info`
  (n°200). Les tranches précédentes n'en comptaient qu'une (n°134 du `_8`,
  et encore après ajout du verdict) parce qu'elles classaient ces cas en
  `a porter` : la queue du classement est faite de noms que Java lui-même
  n'appelle plus.

## Ce qui reste vraiment à porter (cette tranche)

Les vingt et une `a porter`, en deux groupes. Le premier a un comportement
écrit nulle part en Rust ; le second est formel — la classe est une
déclaration ou un marqueur vide, et il ne faut pas en faire un ticket.

**Vrai reste** (16 classes, 248 lignes) :

| Classe | Lig. | Manque, en une ligne |
|---|---|---|
| RaidSounds (n°163) | 19 | 8 ids `raid.*` déclarés et joués aux alertes/victoires |
| IJobWithExternalWorkStations (n°165) | 18 | `getWorkStations` des jobs à stations externes |
| IAltersRequiredItems (n°166) | 18 | `alterItemsToBeKept` — la nourriture dit le manque (`colony_buildings/MANQUANT.md:136`) |
| ICreatesResolversModule (n°170) | 17 | `createResolvers` dispatché à la création de colonie |
| AssigningStrategy (n°171) | 17 | la branche `FASTEST_FIRST` de l'assignation des requêtes |
| IWorldNameableModifiable (n°172) | 17 | `setName` du conteneur combiné et sa clé NBT |
| IDestinationPathJob (n°173) | 16 | le membre destination du trait `PathJob` (13 jobs sans test de but) |
| MercenarySounds (n°174) | 16 | 6 ids `mob.mercenary.*` sur les slots du mercenaire |
| ITickingModule (n°177) | 16 | le dispatch `onColonyTick` aux modules de bâtiment |
| IAltersBuildingFootprint (n°178) | 16 | `getAdditionalCorners` lu par le placement |
| EntityState (n°181) | 16 | le cycle `INIT`→`ACTIVE_SERVER`/`ACTIVE_CLIENT`→`INACTIVE` |
| TavernSounds (n°184) | 14 | le thème de la taverne déclaré et joué |
| IColonyCampFireRaidEvent (n°185) | 14 | `setCampFireTime(0)` consommé au coup sur le raider |
| IJobWithColonyFlag (n°187) | 12 | `onColonyFlagChanged` — le motif du bouclier du chevalier |
| ISearchPathJob (n°190) | 11 | `getEndNodeScore` des cinq jobs de recherche |
| IChatPriority (n°191) | 11 | l'ordre des interactions + relecture de sauvegarde sans crash |

**Résiduels sans comportement** (5 classes, 58 lignes) : `ColonyConnectionModule`
(n°168, `serializeToView` vide), `Status` (n°183, déclaration seule — `JobStatus`
et `VisibleCitizenStatus` couvrent les usages), `IStateAI` (n°198, marqueur vide),
`IScepter` (n°194, marqueur vide), `ProgressTranslationConstants` (n°197, une
chaîne). **Aucun écart avec le `_8`** : tranches disjointes, aucune classe
commune ; sur les deux points de méthode qui prolongent ses familles — les
blocs déclaratifs (familles du `_8` n°130/138/139 → mon n°195, même verdict,
même preuve) et les modules-clés (famille modules du `_8` → mes n°166/170/177/178,
même verdict `a porter`) — je suis ses verdicts au même type de preuve.

## Fin de série — les 81 classes des rangs 121 à 201

Les neuf documents couvrent les rangs **1 à 201** (40+30+15+8+7+10+10+40+41
classes) et **la série s'arrête ici**, parce que la liste est épuisée : les
201 classes jamais citées mesurées sur `c99ad364` ont toutes un verdict. Ce
qui suit ne lit que les rangs 121-201 (`_8` : 40 classes ; `_9` : 41).

| Verdict | `_8` (121-160) | `_9` (161-201) | Rangs 121-201 |
|---|---|---|---|
| `portee ailleurs` | 19 | 15 | **34** |
| `API manquante` | 2 | 1 | **3** |
| `client hors SPEC` | 6 | 0 | **6** |
| `classe morte` | 1 | 4 | **5** |
| `a porter` | 12 | 21 | **33** |
| **Total** | **40** | **41** | **81** |

Contrôle : 34+3+6+5+33 = **81** classes ; lignes `wc -l` mesurées
1642 = 1071 (`_8`) + 571 (`_9`), soit les **1723** lignes de la table du
ticket (`_8` 1111 + `_9` 612) moins 81 — une ligne de `wc -l` par classe.

**La réponse à la question de la série : sur les 81 classes des rangs
121-201, 24 sont portables avec un comportement réel** — 33 `a porter` moins
9 résiduels sans comportement (4 du `_8`, 5 du `_9`). Les 3 `API manquante`
(n°132, 137 du `_8` ; n°186 du `_9`) ne sont pas comptées : elles attendent
un primitif nommé. Les 24, avec le fichier Java et ce qui manque :

| Classe (rang) | Fichier Java | Ce qui manque |
|---|---|---|
| IMinimumStockModule (121) | `api/colony/buildings/modules/IMinimumStockModule.java` | la liste stockée et `add/remove/isStocked` |
| InitializedTokenFactory (122) | `api/colony/requestsystem/token/InitializedTokenFactory.java` | la fabrique de jeton aléatoire |
| RandomSeededTokenFactory (123) | `api/colony/requestsystem/token/RandomSeededTokenFactory.java` | le jeton déterministe depuis `Random(seed)` |
| IBuildingEventsModule (129) | `api/colony/buildings/modules/IBuildingEventsModule.java` | le dispatch des quatre callbacks aux modules |
| ITickable (135) | `api/tileentities/ITickable.java` | les ticks `ColonySign` et `CompostedDirt` |
| IColonyStructureSpawnEvent (136) | `api/colony/colonyEvents/IColonyStructureSpawnEvent.java` | spawns de schéma, description de navire, `maxRaiderCount` |
| IModuleWithExternalBlocks (140) | `api/colony/buildings/modules/IModuleWithExternalBlocks.java` | l'enregistrement des blocs externes et le callback de pose |
| IColonySpawnEvent (150) | `api/colony/colonyEvents/IColonySpawnEvent.java` | le point de spawn de colonie modifiable par l'événement |
| RaidSounds (163) | `api/sounds/RaidSounds.java` | les 8 ids raid déclarés et joués |
| IJobWithExternalWorkStations (165) | `api/colony/jobs/IJobWithExternalWorkStations.java` | `getWorkStations` |
| IAltersRequiredItems (166) | `api/colony/buildings/modules/IAltersRequiredItems.java` | `alterItemsToBeKept` dispatché |
| ICreatesResolversModule (170) | `api/colony/buildings/modules/ICreatesResolversModule.java` | `createResolvers` |
| AssigningStrategy (171) | `api/colony/requestsystem/manager/AssigningStrategy.java` | la branche `FASTEST_FIRST` |
| IWorldNameableModifiable (172) | `api/inventory/api/IWorldNameableModifiable.java` | `setName` du conteneur combiné |
| IDestinationPathJob (173) | `core/entity/pathfinding/pathjobs/IDestinationPathJob.java` | le membre destination du trait de job |
| MercenarySounds (174) | `api/sounds/MercenarySounds.java` | les 6 ids `mob.mercenary.*` |
| ITickingModule (177) | `api/colony/buildings/modules/ITickingModule.java` | le dispatch `onColonyTick` |
| IAltersBuildingFootprint (178) | `api/colony/buildings/modules/IAltersBuildingFootprint.java` | `getAdditionalCorners` |
| EntityState (181) | `api/entity/ai/statemachine/states/EntityState.java` | le cycle de vie d'entité INIT→actif→INACTIVE |
| TavernSounds (184) | `api/sounds/TavernSounds.java` | le thème de taverne |
| IColonyCampFireRaidEvent (185) | `api/colony/colonyEvents/IColonyCampFireRaidEvent.java` | `setCampFireTime(0)` consommé |
| IJobWithColonyFlag (187) | `api/colony/jobs/IJobWithColonyFlag.java` | `onColonyFlagChanged` (motif du bouclier) |
| ISearchPathJob (190) | `core/entity/pathfinding/pathjobs/ISearchPathJob.java` | `getEndNodeScore` |
| IChatPriority (191) | `api/colony/interactionhandling/IChatPriority.java` | l'ordre des interactions, sans le crash de relecture |

**Le rendement, pour dire si la queue valait encore un ticket.** En
`a porter` réels par classe de tranche : `_7` (rangs 111-120) 1 sur 10
(`TickingOneTimeEvent`, un branchement de retrait) ; `_8` 8 sur 40 ;
`_9` 16 sur 41. Le rendement ne s'effondre pas en queue de classement —
il monte, parce que les rangs 161-201 sont faits d'interfaces à callback
des sous-systèmes les moins branchés du port (modules de bâtiment,
requêtes, pathfinding, sons). **La queue valait donc encore un ticket de
mesure** — mais pas seize tickets de port : les 24 réels tiennent en six
chantiers (dispatch des callbacks de modules : `_8` n°121/129/140 + `_9`
n°166/170/177/178 ; requêtes et jetons : n°122/123/171 ; sons : n°163/174/184 ;
pathfinding : n°173/190 ; événements de spawn et de campfire : n°136/150/185 ;
ticks et cycles : n°135/172/181/187/191). Et la série s'arrête là pour la
raison mesurée qui compte : il n'y a plus de classe jamais citée sans
verdict — les 201 sont classées, dont **5 mortes** sur les rangs 121-201
qui ne demanderont rien à personne, en Java non plus.


