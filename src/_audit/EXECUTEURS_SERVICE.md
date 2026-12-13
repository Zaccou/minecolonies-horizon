# EXECUTEURS_SERVICE — producteur, poignées, primitive exacte et site qui peut appeler pour les 32 effets du service

Base de mesure : `79b9d4e7c3b2e21c0af48d3207bc455db7599cb4` (HEAD du jour
2026-12-13, branche `bureau/T-0369-les-trois-pages-de-faits-disent-l-integr`).
Re-mesure T-0369 de l'ancienne page (base `2313cadb0611`) : chaque `fichier:ligne`
ci-dessous a été re-greppé le jour sur cette base ; la prémisse de l'ancienne page
(« les effets ne remontent pas au site hôte ») est périmée depuis T-0361 et corrigée
ci-dessous, sans recopier aucun verdict de l'ancienne base. Cible : les 32 variants de
`ai_work_12::Effect` (`src/ai_work_12/mod.rs:360`). Aucun code touché, aucun exécuteur
promis : c'est une mesure de la colonne d'exécution, pas un câblage.

## Méthode et verdicts (colonne 4)

- *atteignable* : il existe un site nommé qui, moyennant le canal d'effets
  unique décrit ci-dessous, réunit hôte + poignées + primitive (SDK exacte
  du fichier généré, ou fonction carnet existante).
- *donnée absente* : la primitive existe, mais une poignée n'est ni portée
  ni résoluble au site (fait manquant dans `WorkerFacts`, `Saved`, ou id
  d'un mauvais type).
- *API absente* : aucune primitive appelable dans le généré ; les seules
  déclarations de trait `host/*.rs` ne comptent pas (exigence du ticket).
- *client, hors SPEC* : le geste est une interaction client côté Java,
  sans équivalent serveur généré.

Le fichier généré lu est
`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated_host.rs`
(lignes citées `G…` ; le lien `.horizon` du worktree pointe un chemin
absent du conteneur, lu via `/workspace/port-minecolonies/.horizon/…`).

## Les canaux d'appel, mesurés une fois

- **Le canal d'effets existe désormais** (T-0361) : `Outcome.effects`
  (`src/ai/worker.rs:858`) est rempli par le tick service (`worker.rs:2212`,
  `effects: service_outcome.effects`, depuis `ServiceOutcome`
  `src/ai_work_12/mod.rs:587-595`), et `job_ai_reporting`
  (`src/wire_tick/citizen.rs:1108-1115`) rend `Some(outcome)`
  (`citizen.rs:1219-1220`). L'ancienne prémisse « effets consommés puis perdus »
  est retirée.
- Le consommateur de production vit dans `JobAi::tick_service_branch`
  (`src/ai/worker.rs:2428`) : boucle `for effect in &outcome.effects`
  (`worker.rs:2468`) qui paie l'XP (`scene.experience += effect.xp()`,
  `:2469`), incrémente le compteur d'actions (`ActionsDone`, `:2478`),
  collecte les soins joueur (`HealedPlayer`, `:2485-2486` →
  `take_service_heals`, `worker.rs:1138`), puis appelle les deux livres
  patient/station (`:2488-2489`) et ignore leurs retours booléens.
  Tout autre variant garde son XP et rien d'autre.
- Le seul site qui a un hôte est `Saved::job_ai_reporting`
  (`src/wire_tick/citizen.rs:1108-1115`, paramètre `host` et `dimension`),
  qui applique les soins collectés par `heal_players` (`citizen.rs:1577`,
  appelée `:1213-1215`). Les exécuteurs SDK des autres variants exigeraient
  de descendre l'hôte au même site ; « atteignable » ci-dessous vaut
  moyennant ce canal unique, désormais présent pour la liste elle-même.
- Résolution d'entité au site, patron de production existant :
  `heal_players` résout l'id u32 du joueur via `host.entity(player)` +
  `host.living` (`citizen.rs:1577` s.), pas via `host.player(uuid)`.
- Persistance déjà branchée : compteur d'actions relu après le tick
  (`src/wire_tick/citizen.rs:1190`) et écrit sous `KEY_ACTIONS_DONE`
  (`src/wire_tick/citizen.rs:1737`, clé `src/wire_tick/citizen.rs:413`) ;
  mémoire de service écrite sous `KEY_SERVICE_MEMORY`
  (`src/wire_tick/citizen.rs:1699`, clé `:380`). Les livres patient/station
  sont appliqués (`src/ai/worker.rs:2488-2489`) mais leurs
  `to_compound`/`from_compound` n'ont aucun appelant de production hors
  leurs modules (`src/colony_buildings/hospital.rs:308`,
  `src/colony_buildings/enchanter.rs:135`, définitions seules) —
  mutations éphémères au sein du passage.

## Tableau des 32

| Variant | 1. Producteur de production | 2. Poignées de la charge | 3. Primitive exacte | 4. Site qui peut appeler + verdict | 5. Ce qui manque |
| --- | --- | --- | --- | --- | --- |
| `Say` | `src/ai_work_12/enchanter.rs:172` (aussi `healer.rs:160`, `healer.rs:351`) | clé `&'static str` (`src/ai_work_12/mod.rs:363-366`) | aucune générée serveur : `chat_line`/`send_chat` sur `NetworkClientHost` (`crates/horizon-mod-vocab/src/host/network.rs:44`, `:53`, trait `:27`) ; `Messages::broadcast` trait seul (`host/services.rs:211`, trait `:196`) ; `player_send_packet` (`host/network.rs:19`, trait `:6`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *client, hors SPEC* ; Java sérialise vers le buffer client (`/workspace/minecolonies-src/src/main/java/com/minecolonies/core/colony/CitizenData.java:1080-1085`), carte « client side » (`CitizenDataView.java:120`) | envoi ciblé serveur à un joueur, absent du généré |
| `ActionsDone` | `src/ai_work_12/enchanter.rs:243` | `count: u32` (`src/ai_work_12/mod.rs:369-372`) | carnet, pas SDK : compteur de scène (`src/ai/worker.rs:2478`) | déjà exécuté au tick (`src/ai/worker.rs:2478`), relu `src/wire_tick/citizen.rs:1190`, écrit `src/wire_tick/citizen.rs:1737` — *atteignable* | décrément de saturation Java (`incrementActionsDoneAndDecSaturation`) non porté au site |
| `EmptyMainHand` | `src/ai_work_12/enchanter.rs:107` | aucune (`src/ai_work_12/mod.rs:375`) | `LivingRef::set_hand_item` (`mod_api_generated_host.rs:G3175`, `&mut ServerHost`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | id d'entité du travailleur absent de `WorkerFacts` (`src/ai/facts.rs:237`, seul `at: Pos` `:262`) ; `Citizen.entity` (`src/colony/colonie.rs:147`) hors faits |
| `Crafted` | `src/ai_work_12/enchanter.rs:127` | `state: CraftState` (`src/ai_work_12/mod.rs:379-382`) | aucune : pas de place d'inventaire de citoyen dans `ItemPlace` (`crates/horizon-mod-vocab/src/block/item_place.rs:23` ; `PlayerSlot` `:27`, `PlayerHand` `:34` = joueur nommé par uuid ; `BlockEntity` `:48`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | place/capacité d'inventaire de citoyen ; `recipes_of_type` trait seul (`host/recipes.rs:29`), 0 dans le généré |
| `RequestItem` | `src/ai_work_12/enchanter.rs:158` | `item`, `count` (`src/ai_work_12/mod.rs:385-390`) | aucune SDK ; carnet : file de requêtes `Queue` (`src/requests/queue.rs:44`), `push` (`src/requests/queue.rs:82`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | file de requêtes de la colonie hors de la portée du site (hôte + dimension seuls, `src/wire_tick/citizen.rs:1108-1115`) |
| `FetchItem` | `src/ai_work_12/enchanter.rs:150` | `item`, `count` (`src/ai_work_12/mod.rs:393-398`) | aucune : transfert vers l'inventaire du citoyen, sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | place d'inventaire de citoyen pour recevoir l'objet |
| `SetDrainTarget` | `src/ai_work_12/enchanter.rs:201` | `at: Pos` (`src/ai_work_12/mod.rs:400-403`) | carnet : `EnchanterMemory.drain_target` (`src/ai_work_12/facts.rs:574`), persisté via `serviceMemory` (`src/wire_tick/citizen.rs:1699`) | `job_ai_reporting` via `Saved.service_memory` (`src/wire_tick/citizen.rs:1108-1115`) — *atteignable* | `StationBook::apply` refuse ce variant (`src/colony_buildings/enchanter.rs:184`, `_ => false`) : l'exécuteur est la mémoire portée, pas le livre |
| `MarkStationGathered` | `src/ai_work_12/enchanter.rs:352` | `at: Pos` (`src/ai_work_12/mod.rs:405-408`) | carnet : `StationBook::apply` → `set_as_gathered` (`src/colony_buildings/enchanter.rs:99,187`) | déjà appelé au tick (`src/ai/worker.rs:2489`) — *atteignable* | persistance du livre : `to_compound` sans appelant prod, livre reconstruit à chaque passage |
| `DropStation` | `src/ai_work_12/enchanter.rs:264` | `at: Pos` (`src/ai_work_12/mod.rs:410-413`) | carnet : `StationBook::apply` → `remove_worker` (`src/colony_buildings/enchanter.rs:91,191`) | déjà appelé au tick (`src/ai/worker.rs:2489`) — *atteignable* | même manque de persistance que `MarkStationGathered` |
| `Enchanted` | `src/ai_work_12/enchanter.rs:240` | `mana_spent: i32` (`src/ai_work_12/mod.rs:416-419`) | partiel : mana carnet `increment` (`src/citizen_handlers/skill.rs:157`) ; geste principal (copie de la recette enchantée) sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | transfert/copie dans l'inventaire du citoyen ; seul le retrait de mana a un carnet |
| `Drained` | `src/ai_work_12/enchanter.rs:312` | `xp`, `mana_gain`, `book_spent` (`src/ai_work_12/mod.rs:421-428`) | XP payée (`src/ai/worker.rs:2469`) ; mana carnet (`src/citizen_handlers/skill.rs:157`) ; `book_spent` = extraction d'inventaire citoyen, sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | place de citoyen pour consommer le livre (XP et mana seuls atteignables) |
| `CreatePatientFile` | `src/ai_work_12/healer.rs:131` | `citizen: u32` (`src/ai_work_12/mod.rs:431-434`) | carnet : `PatientBook::check_or_create` (`src/colony_buildings/hospital.rs:244`) via `apply` (`hospital.rs:294`) | déjà appelé au tick (`src/ai/worker.rs:2488`) — *atteignable* | persistance du livre patient (aucun appelant prod de `to_compound`) |
| `DropPatientFile` | `src/ai_work_12/healer.rs:136` | `citizen: u32` (`src/ai_work_12/mod.rs:436-439`) | carnet : `PatientBook::remove` (`src/colony_buildings/hospital.rs:255`) via `apply` (`hospital.rs:294`) | déjà appelé au tick (`src/ai/worker.rs:2488`) — *atteignable* | même manque de persistance que `CreatePatientFile` |
| `SetPatientState` | `src/ai_work_12/healer.rs:190` | `patient: u32`, `state` (`src/ai_work_12/mod.rs:441-446`) | carnet : `PatientBook::set_state` (`src/colony_buildings/hospital.rs:262`) via `apply` (`hospital.rs:294`) | déjà appelé au tick (`src/ai/worker.rs:2488`) — *atteignable* | même manque de persistance que `CreatePatientFile` |
| `RequestCure` | `src/ai_work_12/healer.rs:281` | `item`, `count` (`src/ai_work_12/mod.rs:448-453`) | aucune SDK ; carnet : `Queue` (`src/requests/queue.rs:44`), `push` (`src/requests/queue.rs:82`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | file de requêtes de la colonie hors de la portée du site |
| `GiveCure` | `src/ai_work_12/healer.rs:356` | `patient: u32`, `item`, `count` (`src/ai_work_12/mod.rs:456-463`) | aucune : transfert inventaire guérisseur → inventaire patient, deux citoyens sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | deux places d'inventaire de citoyen (source et destination) |
| `CureDisease` | `src/ai_work_12/healer.rs:406` | `patient: u32` (`src/ai_work_12/mod.rs:466-469`) | carnet : `cure` du handler maladie (`src/citizens/happiness/disease.rs:482`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | handler maladie du citoyen absent de `WorkerFacts` (`src/ai/facts.rs:237`) et de `Saved` au site |
| `Treated` | `src/ai_work_12/healer.rs:315` | `patient: u32`, `xp` (`src/ai_work_12/mod.rs:476-481`) | XP payée (`src/ai/worker.rs:2469`) ; statistique carnet `increment` (`src/building/behaviour/stats.rs:126`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | livre de statistiques de la hutte hors de portée ; XP seul exécuté |
| `HealedTen` | `src/ai_work_12/healer.rs:314` | `patient: u32` (`src/ai_work_12/mod.rs:485-487`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`, `&mut ServerHost`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | résolution citoyen → entité : `Citizen.entity` (`src/colony/colonie.rs:147`) absent de `WorkerFacts` (`src/ai/facts.rs:237`) |
| `HealedPlayer` | `src/ai_work_12/healer.rs:437` | `player: u32`, `amount`, `xp` (`src/ai_work_12/mod.rs:491-499`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`) ; résolution `host.entity(player)` + `host.living` dans `heal_players` (`src/wire_tick/citizen.rs:1577`) | **déjà exécuté** : collecté au tick (`src/ai/worker.rs:2485-2486`, `take_service_heals:1138`), appliqué par `heal_players` (`citizen.rs:1577`, appelée `:1213-1215` depuis `job_ai_reporting`) — *atteignable* | aucun pour le geste cœur du joueur ; l'id u32 se résout en entité au site (pas d'uuid requis). L'ancien verdict *donnée absente* (« conversion u32→uuid absente ») est retiré : le site résout l'entité, pas le joueur nommé |
| `HealedRemote` | `src/ai_work_12/healer.rs:468` | `citizen: u32`, `amount`, `xp` (`src/ai_work_12/mod.rs:501-509`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | même résolution citoyen → entité absente (`src/colony/colonie.rs:147` vs `src/ai/facts.rs:237`) |
| `ClearCurrentGrave` | `src/ai_work_12/undertaker.rs:164` | aucune (`src/ai_work_12/mod.rs:511`) | carnet : `clear_current_grave` (`src/graves/building.rs:164`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | instance de hutte de cimetière hors de la portée `JobAi`/`Saved` au site |
| `KeepGraveData` | `src/ai_work_12/undertaker.rs:253` | aucune (`src/ai_work_12/mod.rs:513`) | carnet : `set_last_grave(Some)` (`src/graves/module.rs:283`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | variante sans charge (ni `GraveData` ni `Pos`, `src/ai_work_12/mod.rs:513`) et hutte hors de portée |
| `ForgetGraveData` | `src/ai_work_12/undertaker.rs:288` | aucune (`src/ai_work_12/mod.rs:515`) | carnet : `set_last_grave(None)` (`src/graves/module.rs:283`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | hutte de cimetière hors de la portée du site |
| `EmptiedGrave` | `src/ai_work_12/undertaker.rs:216` | `at: Pos` (`src/ai_work_12/mod.rs:518-521`) | partiel : côté tombe `ItemPlace::BlockEntity` (`src/block/item_place.rs:48`) ; destinataire citoyen sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | place d'inventaire de citoyen destinataire |
| `Dug` | `src/ai_work_12/undertaker.rs:251` | `at: Pos`, `xp` (`src/ai_work_12/mod.rs:524-529`) | `LevelRef::destroy_block` (`mod_api_generated_host.rs:G2241`, `&mut ServerHost`) via `host.level(dimension)` (`host/entities.rs:39`, dimension `src/wire_tick/citizen.rs:1108-1115`) | `job_ai_reporting` après le tick, moyennant le canal d'effets désormais présent (`Outcome.effects`, `src/ai/worker.rs:858`) — *atteignable* | XP de Force non payée : `xp()` l'exclut exprès (`src/ai_work_12/mod.rs:566`) et `awarded()` (`src/ai_work_12/facts.rs:913`) n'a aucun appelant prod |
| `Resurrected` | `src/ai_work_12/undertaker.rs:287` | `at: Pos` (`src/ai_work_12/mod.rs:531-534`) | composition générée : `LevelRef::spawn_mob` (`mod_api_generated_host.rs:G2173` ; `summon` trait seul `host/entities.rs:78` non compté), `LevelRef::set_block` (`G2210`), `BlockEntityRef::replace_data` (`G92`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | `GraveData`/données du citoyen à restaurer absentes de la charge (`at` seul, `src/ai_work_12/mod.rs:531-534`) |
| `Buried` | `src/ai_work_12/undertaker.rs:330` | `at: Pos` (`src/ai_work_12/mod.rs:536-539`) | composition générée : `LevelRef::set_block` (`mod_api_generated_host.rs:G2210`), `BlockEntityRef::merge_data`/`replace_data` (`G87`, `G92`, receveur `Compound`) via `host.level` (`host/entities.rs:39`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | le `Compound` du `GraveData` (nom/métier/NBT citoyen, `src/graves/data.rs:76-84` ; Java `/workspace/minecolonies-src/src/main/java/com/minecolonies/core/colony/buildings/modules/GraveyardManagementModule.java:339-355`) et le facing absents de la charge (`at` seul) et des faits (booléen seul `src/ai_work_12/facts.rs:469`) ; même cas que `Resurrected` |
| `TotemBurned` | `src/ai_work_12/undertaker.rs:280` | aucune (`src/ai_work_12/mod.rs:541`) | partiel : `LevelRef::play_sound` (`mod_api_generated_host.rs:G2417`) ; extraction du totem de l'inventaire citoyen sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *API absente* | place de citoyen pour le slot du totem ; seul le son est atteignable |
| `DumpInventory` | `src/ai_work_12/undertaker.rs:332` | aucune (`src/ai_work_12/mod.rs:544`) | carnet : `UndertakerMemory.should_dump_inventory` (`src/ai_work_12/facts.rs:599`), persisté via `serviceMemory` (`src/wire_tick/citizen.rs:1699`) | `job_ai_reporting` via `Saved.service_memory` (`src/wire_tick/citizen.rs:1108-1115`) — *atteignable* | consommateur du drapeau au site service non branché (lecture déjà là : `src/ai_work_12/mod.rs:824`) |
| `Wander` | `src/ai_work_12/undertaker.rs:176` | `range: u32` (`src/ai_work_12/mod.rs:546-549`) | `MobRef::move_to` (`mod_api_generated_host.rs:G3815`) / `MobRef::restrict_to` (`G3963`), `&mut ServerHost`, via patron `heal_players` (`src/wire_tick/citizen.rs:1577`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | poignée `MobRef` du travailleur : id d'entité absent de `WorkerFacts` (`src/ai/facts.rs:237`) |
| `WalkToHut` | `src/ai_work_12/undertaker.rs:181` | aucune (`src/ai_work_12/mod.rs:551`) | `MobRef::move_to` (`mod_api_generated_host.rs:G3815`) via patron `heal_players` (`src/wire_tick/citizen.rs:1577`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1115`) — *donnée absente* | même poignée `MobRef` absente ; la position de hutte seule ne suffit pas sans `MobRef` |

Comptage des verdicts, re-compté le jour : *atteignable* 10 (`ActionsDone`,
`SetDrainTarget`, `MarkStationGathered`, `DropStation`,
`CreatePatientFile`, `DropPatientFile`, `SetPatientState`, `HealedPlayer`,
`Dug`, `DumpInventory`) ; *donnée absente* 14 ; *API absente* 7 ;
*client, hors SPEC* 1 (`Say`). Total 32/32. Depuis l'ancienne mesure
(9 / 15 / 7 / 1), seul `HealedPlayer` a changé de colonne : exécuté
(`heal_players`, T-0355) sur le canal `Outcome.effects` (T-0361).

## Les 44 autres variants (ligne collective, non re-mesurés)

Les 44 autres variants des autres enums d'effets sont couverts par
T-0325 (`src/_audit/EFFETS_EXECUTES.md:5`, périmètre `:67`, section
`:232`) et ne sont pas re-mesurés ici : `ai_work_06::Effect`,
`ai_work_03::TradeAction`, `ai_work_13::ConcreteAct`,
`ai_work_05::PupilAsk`, `ai_work_11::Effect`, `ai_work_08::AgriWork`
(déclarations citées `src/_audit/EFFETS_EXECUTES.md:71-77`, bases
antérieures, à re-grepper avant tout ticket).

## Ce qui ne fonde pas de ticket

- `Say` (*client, hors SPEC*) : interaction client côté Java
  (`CitizenData.java:1080-1085`, `CitizenDataView.java:120`) ; aucun
  envoi ciblé serveur dans le généré (`host/network.rs:44`, `:53` sont
  `NetworkClientHost`). Ne pas ouvrir de ticket d'exécution serveur.
- Les transferts d'inventaire de citoyen (*API absente*) :
  `Crafted`, `FetchItem`, `Enchanted` (geste principal), `Drained`
  (`book_spent`), `GiveCure`, `EmptiedGrave`, `TotemBurned`
  (extraction) — la place de citoyen n'existe pas dans `ItemPlace`
  (`crates/horizon-mod-vocab/src/block/item_place.rs:23` : joueur nommé
  `:27`/`:34`, bloc `:48`, entité `:66`, équipement `:77`, jamais un
  inventaire de citoyen). Un ticket ne se justifie que par une demande
  d'API nouvelle, pas par un exécuteur.
- Variant sans producteur : aucun. Les 32 variants ont un producteur de
  production mesuré en zone prod (32/32, colonne 1) ; les zones test
  commencent à `src/ai_work_12/enchanter.rs:401`,
  `src/ai_work_12/healer.rs:547`, `src/ai_work_12/undertaker.rs:402`,
  `src/ai_work_12/facts.rs:928`, `src/ai_work_12/mod.rs:886`. La mention
  « tests seuls » du ticket est donc vide sur cette base.
- Les producteurs de `Dug`, des livres patient/station et de
  `HealedPlayer` existent déjà et sont payés ou appliqués en production
  (`src/ai/worker.rs:2469`, `:2485-2489`) : y écrire un ticket
  d'exécution serait un doublon ; les manques réels sont l'XP de Force
  de `Dug` et la persistance des livres (colonnes 5).
