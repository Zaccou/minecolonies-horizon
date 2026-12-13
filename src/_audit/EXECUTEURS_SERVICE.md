# EXECUTEURS_SERVICE — producteur, poignées, primitive exacte et site qui peut appeler pour les 32 effets du service

Base de mesure : `2313cadb0611` (`.bureau/base.json:2`, en-tête du ticket
`.bureau/TICKET.md:5`). Le corps du ticket cite une autre base,
`80260f72` (`.bureau/TICKET.md:31`) : écart consigné ici, mesure faite sur
`2313cadb0611`. Chaque `fichier:ligne` ci-dessous a été re-greppé le jour
sur cette base. Cible : les 32 variants de `ai_work_12::Effect`
(`src/ai_work_12/mod.rs:346`). Aucun code touché, aucun exécuteur promis :
c'est une mesure de la colonne d'exécution, pas un câblage.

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

- Le tick service rend bien ses effets, mais ils ne remontent pas au
  site hôte : `ServiceOutcome.effects` (`src/ai_work_12/mod.rs:573-581`)
  est consommé par `JobAi::tick` (`src/ai/worker.rs:2177-2191`) puis
  perdu, car `JobAi::tick` ne rend qu'un `Outcome` à trois champs
  (`state`/`fired`/`refusal`, `src/ai/worker.rs:832-839`, construit
  `src/ai/worker.rs:2201-2205`) et `job_ai_reporting` ne reçoit que ce
  dernier (`src/wire_tick/citizen.rs:1154`).
- Le consommateur de production actuel vit dans la branche service de
  `JobAi::tick` (`src/ai/worker.rs:2154`) : il paie l'XP
  (`scene.experience += effect.xp()`, `src/ai/worker.rs:2177-2178`),
  incrémente le compteur d'actions (`src/ai/worker.rs:2187-2189`), puis
  appelle les deux livres et ignore leurs retours booléens
  (`src/ai/worker.rs:2190-2191`). Tout autre variant garde son XP et
  rien d'autre (`src/ai/worker.rs:2185-2186`).
- Le seul site qui a un hôte est `Saved::job_ai_reporting`
  (`src/wire_tick/citizen.rs:1108-1114`, paramètre
  `host: Option<&dyn ServerHost>` et `dimension`), qui passe l'hôte aux
  faits de hutte (`src/wire_tick/citizen.rs:1128`) mais pas au tick
  (`src/wire_tick/citizen.rs:1154`). Un exécuteur SDK exige donc un canal
  d'effets nouveau (`Outcome` ou hôte descendu au tick) ; « atteignable »
  ci-dessous vaut moyennant ce canal unique.
- Résolution d'entité au site, patron de production existant :
  `host.entity(id)` (`src/citizen.rs:38`), `host.mob(entity)`
  (`src/citizen.rs:41`) ; traits `host.entity`
  (`crates/horizon-mod-vocab/src/host/entities.rs:14`),
  `host.living` (`crates/horizon-mod-vocab/src/host/living.rs:15`),
  `host.level` (`entities.rs:39`), `host.player(uuid)`
  (`crates/horizon-mod-vocab/src/host/players.rs:18`).
- Persistance déjà branchée : compteur d'actions relu après le tick
  (`src/wire_tick/citizen.rs:1176`) et écrit sous `KEY_ACTIONS_DONE`
  (`src/wire_tick/citizen.rs:1636-1637`, clé `src/wire_tick/citizen.rs:413`) ;
  mémoire de service écrite sous `KEY_SERVICE_MEMORY`
  (`src/wire_tick/citizen.rs:1598`). Les livres patient/station sont
  appliqués (`src/ai/worker.rs:2190-2191`) mais leurs
  `to_compound`/`from_compound` n'ont aucun appelant de production hors
  leurs modules (grep du jour : 0) — mutations éphémères au sein du
  passage.

## Tableau des 32

| Variant | 1. Producteur de production | 2. Poignées de la charge | 3. Primitive exacte | 4. Site qui peut appeler + verdict | 5. Ce qui manque |
| --- | --- | --- | --- | --- | --- |
| `Say` | `src/ai_work_12/enchanter.rs:172` (aussi `healer.rs:160`, `healer.rs:351`) | clé `&'static str` (`src/ai_work_12/mod.rs:349-352`) | aucune générée serveur : `chat_line`/`send_chat` sur `NetworkClientHost` (`crates/horizon-mod-vocab/src/host/network.rs:44`, `:53`, trait `:27`) ; `Messages::broadcast` trait seul (`host/services.rs:211`, trait `:196`) ; `player_send_packet` (`host/network.rs:19`, trait `:6`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *client, hors SPEC* ; Java sérialise vers le buffer client (`/workspace/minecolonies-src/src/main/java/com/minecolonies/core/colony/CitizenData.java:1080-1085`), carte « client side » (`CitizenDataView.java:120`) | envoi ciblé serveur à un joueur, absent du généré |
| `ActionsDone` | `src/ai_work_12/enchanter.rs:243` | `count: u32` (`src/ai_work_12/mod.rs:355-358`) | carnet, pas SDK : compteur de scène (`src/ai/worker.rs:2187-2189`) | déjà exécuté au tick (`src/ai/worker.rs:2187-2189`), relu `src/wire_tick/citizen.rs:1176`, écrit `src/wire_tick/citizen.rs:1636-1637` — *atteignable* | décrément de saturation Java (`incrementActionsDoneAndDecSaturation`) non porté au site |
| `EmptyMainHand` | `src/ai_work_12/enchanter.rs:107` | aucune (`src/ai_work_12/mod.rs:361`) | `LivingRef::set_hand_item` (`mod_api_generated_host.rs:G3175`, `&mut ServerHost`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | id d'entité du travailleur absent de `WorkerFacts` (`src/ai/facts.rs:237`, seul `at: Pos` `:262`) ; `Citizen.entity` (`src/colony/colonie.rs:147`) hors faits |
| `Crafted` | `src/ai_work_12/enchanter.rs:127` | `state: CraftState` (`src/ai_work_12/mod.rs:365-368`) | aucune : pas de place d'inventaire de citoyen dans `ItemPlace` (`crates/horizon-mod-vocab/src/block/item_place.rs:23` ; `PlayerSlot` `:27`, `PlayerHand` `:34` = joueur nommé par uuid ; `BlockEntity` `:48`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | place/capacité d'inventaire de citoyen ; `recipes_of_type` trait seul (`host/recipes.rs:29`), 0 dans le généré |
| `RequestItem` | `src/ai_work_12/enchanter.rs:158` | `item`, `count` (`src/ai_work_12/mod.rs:371-376`) | aucune SDK ; carnet : file de requêtes `Queue` (`src/requests/queue.rs:44`), `push` (`src/requests/queue.rs:82`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | file de requêtes de la colonie hors de la portée du site (hôte + dimension seuls, `src/wire_tick/citizen.rs:1108-1114`) |
| `FetchItem` | `src/ai_work_12/enchanter.rs:150` | `item`, `count` (`src/ai_work_12/mod.rs:379-384`) | aucune : transfert vers l'inventaire du citoyen, sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | place d'inventaire de citoyen pour recevoir l'objet |
| `SetDrainTarget` | `src/ai_work_12/enchanter.rs:201` | `at: Pos` (`src/ai_work_12/mod.rs:386-389`) | carnet : `EnchanterMemory.drain_target` (`src/ai_work_12/facts.rs:574`), persisté via `serviceMemory` (`src/wire_tick/citizen.rs:1598`) | `job_ai_reporting` via `Saved.service_memory` (`src/wire_tick/citizen.rs:1142-1144`) — *atteignable* | `StationBook::apply` refuse ce variant (`src/colony_buildings/enchanter.rs:184-195`, `_ => false`) : l'exécuteur est la mémoire portée, pas le livre |
| `MarkStationGathered` | `src/ai_work_12/enchanter.rs:352` | `at: Pos` (`src/ai_work_12/mod.rs:391-394`) | carnet : `StationBook::apply` → `set_as_gathered` (`src/colony_buildings/enchanter.rs:186-189`) | déjà appelé au tick (`src/ai/worker.rs:2191`) — *atteignable* | persistance du livre : `to_compound` sans appelant prod, livre reconstruit à chaque passage |
| `DropStation` | `src/ai_work_12/enchanter.rs:264` | `at: Pos` (`src/ai_work_12/mod.rs:396-399`) | carnet : `StationBook::apply` → `remove_worker` (`src/colony_buildings/enchanter.rs:190-193`) | déjà appelé au tick (`src/ai/worker.rs:2191`) — *atteignable* | même manque de persistance que `MarkStationGathered` |
| `Enchanted` | `src/ai_work_12/enchanter.rs:240` | `mana_spent: i32` (`src/ai_work_12/mod.rs:402-405`) | partiel : mana carnet `increment` (`src/citizen_handlers/skill.rs:157`) ; geste principal (copie de la recette enchantée) sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | transfert/copie dans l'inventaire du citoyen ; seul le retrait de mana a un carnet |
| `Drained` | `src/ai_work_12/enchanter.rs:312` | `xp`, `mana_gain`, `book_spent` (`src/ai_work_12/mod.rs:407-414`) | XP payée (`src/ai/worker.rs:2177-2178`) ; mana carnet (`src/citizen_handlers/skill.rs:157`) ; `book_spent` = extraction d'inventaire citoyen, sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | place de citoyen pour consommer le livre (XP et mana seuls atteignables) |
| `CreatePatientFile` | `src/ai_work_12/healer.rs:131` | `citizen: u32` (`src/ai_work_12/mod.rs:417-420`) | carnet : `PatientBook::check_or_create` (`src/colony_buildings/hospital.rs:244`) via `apply` (`hospital.rs:296`) | déjà appelé au tick (`src/ai/worker.rs:2190`) — *atteignable* | persistance du livre patient (aucun appelant prod de `to_compound`) |
| `DropPatientFile` | `src/ai_work_12/healer.rs:136` | `citizen: u32` (`src/ai_work_12/mod.rs:422-425`) | carnet : `PatientBook::remove` via `apply` (`src/colony_buildings/hospital.rs:297`) | déjà appelé au tick (`src/ai/worker.rs:2190`) — *atteignable* | même manque de persistance que `CreatePatientFile` |
| `SetPatientState` | `src/ai_work_12/healer.rs:190` | `patient: u32`, `state` (`src/ai_work_12/mod.rs:427-432`) | carnet : `PatientBook::set_state` via `apply` (`src/colony_buildings/hospital.rs:298`) | déjà appelé au tick (`src/ai/worker.rs:2190`) — *atteignable* | même manque de persistance que `CreatePatientFile` |
| `RequestCure` | `src/ai_work_12/healer.rs:281` | `item`, `count` (`src/ai_work_12/mod.rs:434-439`) | aucune SDK ; carnet : `Queue` (`src/requests/queue.rs:44`), `push` (`src/requests/queue.rs:82`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | file de requêtes de la colonie hors de la portée du site |
| `GiveCure` | `src/ai_work_12/healer.rs:356` | `patient: u32`, `item`, `count` (`src/ai_work_12/mod.rs:442-449`) | aucune : transfert inventaire guérisseur → inventaire patient, deux citoyens sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | deux places d'inventaire de citoyen (source et destination) |
| `CureDisease` | `src/ai_work_12/healer.rs:406` | `patient: u32` (`src/ai_work_12/mod.rs:452-455`) | carnet : `cure` du handler maladie (`src/citizens/happiness/disease.rs:482`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | handler maladie du citoyen absent de `WorkerFacts` (`src/ai/facts.rs:237`) et de `Saved` au site |
| `Treated` | `src/ai_work_12/healer.rs:315` | `patient: u32`, `xp` (`src/ai_work_12/mod.rs:462-467`) | XP payée (`src/ai/worker.rs:2177-2178`) ; statistique carnet `increment` (`src/building/behaviour/stats.rs:126`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | livre de statistiques de la hutte hors de portée ; XP seul exécuté |
| `HealedTen` | `src/ai_work_12/healer.rs:314` | `patient: u32` (`src/ai_work_12/mod.rs:471-474`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`, `&mut ServerHost`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | résolution citoyen → entité : `Citizen.entity` (`src/colony/colonie.rs:147`) absent de `WorkerFacts` (`src/ai/facts.rs:237`) |
| `HealedPlayer` | `src/ai_work_12/healer.rs:437` | `player: u32`, `amount`, `xp` (`src/ai_work_12/mod.rs:477-484`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`) ; résolution `host.player(uuid)` (`host/players.rs:18`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | `player` est un `getId()` u32 (`src/ai_work_12/facts.rs:312-313`) alors que `host.player` prend un uuid u128 (`host/players.rs:18`) : conversion absente |
| `HealedRemote` | `src/ai_work_12/healer.rs:468` | `citizen: u32`, `amount`, `xp` (`src/ai_work_12/mod.rs:487-494`) | `LivingRef::heal` (`mod_api_generated_host.rs:G3116`) via `entities.rs:14` + `living.rs:15` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | même résolution citoyen → entité absente (`src/colony/colonie.rs:147` vs `src/ai/facts.rs:237`) |
| `ClearCurrentGrave` | `src/ai_work_12/undertaker.rs:164` | aucune (`src/ai_work_12/mod.rs:497`) | carnet : `clear_current_grave` (`src/graves/building.rs:164`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | instance de hutte de cimetière hors de la portée `JobAi`/`Saved` au site |
| `KeepGraveData` | `src/ai_work_12/undertaker.rs:253` | aucune (`src/ai_work_12/mod.rs:499`) | carnet : `set_last_grave(Some)` (`src/graves/module.rs:283`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | variante sans charge (ni `GraveData` ni `Pos`, `src/ai_work_12/mod.rs:499`) et hutte hors de portée |
| `ForgetGraveData` | `src/ai_work_12/undertaker.rs:288` | aucune (`src/ai_work_12/mod.rs:501`) | carnet : `set_last_grave(None)` (`src/graves/module.rs:283`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | hutte de cimetière hors de la portée du site |
| `EmptiedGrave` | `src/ai_work_12/undertaker.rs:216` | `at: Pos` (`src/ai_work_12/mod.rs:504-507`) | partiel : côté tombe `ItemPlace::BlockEntity` (`src/block/item_place.rs:48`) ; destinataire citoyen sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | place d'inventaire de citoyen destinataire |
| `Dug` | `src/ai_work_12/undertaker.rs:251` | `at: Pos`, `xp` (`src/ai_work_12/mod.rs:510-515`) | `LevelRef::destroy_block` (`mod_api_generated_host.rs:G2241`, `&mut ServerHost`) via `host.level(dimension)` (`host/entities.rs:39`, dimension `src/wire_tick/citizen.rs:1114`) | `job_ai_reporting` après le tick, moyennant le canal d'effets — *atteignable* | XP de Force non payée : `xp()` l'exclut exprès (`src/ai_work_12/mod.rs:547-548`) et `awarded()` (`src/ai_work_12/facts.rs:913-924`) n'a aucun appelant prod |
| `Resurrected` | `src/ai_work_12/undertaker.rs:287` | `at: Pos` (`src/ai_work_12/mod.rs:517-520`) | composition générée : `LevelRef::spawn_mob` (`mod_api_generated_host.rs:G2173` ; `summon` trait seul `host/entities.rs:78` non compté), `LevelRef::set_block` (`G2210`), `BlockEntityRef::replace_data` (`G92`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | `GraveData`/données du citoyen à restaurer absentes de la charge (`at` seul, `src/ai_work_12/mod.rs:517-520`) |
| `Buried` | `src/ai_work_12/undertaker.rs:330` | `at: Pos` (`src/ai_work_12/mod.rs:522-525`) | composition générée : `LevelRef::set_block` (`mod_api_generated_host.rs:G2210`), `BlockEntityRef::merge_data`/`replace_data` (`G87`, `G92`, receveur `Compound`) via `host.level` (`host/entities.rs:39`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | le `Compound` du `GraveData` (nom/métier/NBT citoyen, `src/graves/data.rs:76-84` ; Java `/workspace/minecolonies-src/src/main/java/com/minecolonies/core/colony/buildings/modules/GraveyardManagementModule.java:339-355`) et le facing (même fichier, `:323-331`) absents de la charge (`at` seul) et des faits (booléen seul `src/ai_work_12/facts.rs:445` ; direction réduite à la position `src/ai_work_12/facts.rs:600-602`) ; même cas que `Resurrected` |
| `TotemBurned` | `src/ai_work_12/undertaker.rs:280` | aucune (`src/ai_work_12/mod.rs:527`) | partiel : `LevelRef::play_sound` (`mod_api_generated_host.rs:G2417`) ; extraction du totem de l'inventaire citoyen sans place (`src/block/item_place.rs:23`) | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *API absente* | place de citoyen pour le slot du totem ; seul le son est atteignable |
| `DumpInventory` | `src/ai_work_12/undertaker.rs:332` | aucune (`src/ai_work_12/mod.rs:530`) | carnet : `UndertakerMemory.should_dump_inventory` (`src/ai_work_12/facts.rs:599`), persisté via `serviceMemory` (`src/wire_tick/citizen.rs:1598`) | `job_ai_reporting` via `Saved.service_memory` (`src/wire_tick/citizen.rs:1142-1144`) — *atteignable* | consommateur du drapeau au site service non branché (lecture déjà là : `src/ai_work_12/mod.rs:793`) |
| `Wander` | `src/ai_work_12/undertaker.rs:176` | `range: u32` (`src/ai_work_12/mod.rs:532-535`) | `MobRef::move_to` (`mod_api_generated_host.rs:G3815`) / `MobRef::restrict_to` (`G3963`), `&mut ServerHost`, via patron `src/citizen.rs:38-41` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | poignée `MobRef` du travailleur : id d'entité absent de `WorkerFacts` (`src/ai/facts.rs:237`) |
| `WalkToHut` | `src/ai_work_12/undertaker.rs:181` | aucune (`src/ai_work_12/mod.rs:537`) | `MobRef::move_to` (`mod_api_generated_host.rs:G3815`) via patron `src/citizen.rs:38-41` | `job_ai_reporting` (`src/wire_tick/citizen.rs:1108-1114`) — *donnée absente* | même poignée `MobRef` absente ; la position de hutte seule ne suffit pas sans `MobRef` |

Comptage des verdicts : *atteignable* 9 (`ActionsDone`,
`SetDrainTarget`, `MarkStationGathered`, `DropStation`,
`CreatePatientFile`, `DropPatientFile`, `SetPatientState`, `Dug`,
`DumpInventory`) ; *donnée absente* 15 ; *API absente* 7 ;
*client, hors SPEC* 1 (`Say`). Total 32/32.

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
  `src/ai_work_12/facts.rs:928`, `src/ai_work_12/mod.rs:855`. La mention
  « tests seuls » du ticket est donc vide sur cette base.
- Les producteurs de `Dug` et des livres patient/station existent déjà
  et sont payés ou appliqués en production (`src/ai/worker.rs:2178`,
  `:2190-2191`) : y écrire un ticket d'exécution serait un doublon ; les
  manques réels sont l'XP de Force de `Dug` et la persistance des livres
  (colonnes 5).
