# Les treize pas du tick lent : règle, appelant de production, apport du slot, verdict du jour

Base de mesure : `e8bf81f33265` (`.bureau/base.json:2`, `.bureau/PORT_CONTEXT.md:1`).
Re-mesure du 13/12, verdict par verdict. L'ancien audit mesurait `f9ce87ad629a` ;
ses numéros de ligne `slow.rs`/`colonie.rs` sont périmés et remplacés ci-dessous.

Écart de comptage, mesuré : le ticket parle de « douze pas », mais l'enum porte
**treize** `SlowStep::ALL` (`src/wire_tick/mod.rs:113-127`, lignes Java `source()`
`:185-200`). Les treize sont mesurés ici.

Méthode : chaque ligne porte le `fichier:ligne` greppé ou lu le jour. Greps pivots
(`src/` entier, hôte BusyBox) : `update_attacking_players`, `decide(`, `book.tick`,
`offline_seconds(`, `chunk_set_`, `wall_clock`, `add_visiting_player`,
`set_caps`, `house_with_spare_bed`, `tick_slow_with(`, et les noms de champs de
`SlowWritten` dans `src/loops/hut_tick.rs`.

Le slot, aujourd'hui : `tick_slow_with` (`src/tile_entities/slow.rs:720-734`) prend
`town_hall`, `game_time`, `watch`, `graves`, `tavern`, `barracks`, `raids`,
`citizen_manager`, `citizens`, `cap`, `alive`, `building_present`, `draw`, et rend
`SlowWritten` (`src/tile_entities/slow.rs:636-691`). Son seul appelant de production
mesuré est le slot de boucle : `tick_slow_with` appelé `src/loops/hut_tick.rs:274`
(grep `tick_slow_with(` hors `slow.rs` = cet appel seul) ; le wrapper `tick_slow`
(`slow.rs:835`) n'a aucun appelant de production mesuré. Le slot réinjecte les trois
états en mémoire (`written.barracks`/`raids`/`citizen_manager`, `hut_tick.rs:293-295`)
et réécrit les compounds de mairie, taverne et tombes (`hut_tick.rs:297-320`) ;
les plans/effets rendus (`visitor_plan`, `citizen_effects`, `raid_steps`,
`buildings_removed`, `grave_ticks`, `tavern_steps`, `barracks_transitions`) n'ont
**aucun consommateur mesuré** dans `hut_tick.rs` (grep des noms = 0, hors le
commentaire `buildings_removed` `hut_tick.rs:260`).

| Pas (Java) | Règle (`fichier:ligne`) | Appelant de production | Ce que le slot lui donne aujourd'hui | Verdict du jour |
| --- | --- | --- | --- | --- |
| `CleanUpBuildings` — `Colony.java:488` (`src/wire_tick/mod.rs:187`) | `Colony::retain_present_buildings` (`src/colony/colonie.rs:558`) via `clean_up_buildings` (`src/tile_entities/slow.rs:455`) | `hut_tick.rs:274` → `slow.rs:744-745`, une passe par appel si tranches dues | Sonde `building_present` (`slow.rs:732`), construite par `wire_tick::building_present_probe` (`src/wire_tick/mod.rs:218`) branchée au slot (`hut_tick.rs:262-272`) ; record réécrit sans les retirés (`slow.rs:483-494`, dans `SlowWritten.town_hall` `:639`) ; retirés rendus `buildings_removed` (`:690`) | **Tourne sur le record.** Plus bloqué par une API. Réserves : un bloc remplacé (non-air) reste « présent » (`mod.rs:211-217`) ; le registre `manager_05` n'est pas synchronisé (`slow.rs:452-454`) ; `buildings_removed` sans consommateur au slot. |
| `Citizens` — `Colony.java:489` (`mod.rs:188`) | `Manager::on_tick` (`src/manager_04/citizens.rs:538`) ; `Phase::of` (`:264`) compte `females` sur `Citizen.female` (`:271`) | `hut_tick.rs:274` → `slow.rs:757-758` (`advance_citizens`, `slow.rs:327`, une fois par tranche due `:340`) | `citizen_manager` en param (`slow.rs:728`) : détenteur `HutTick.citizen_manager` (`hut_tick.rs:36`), créé si mairie vue (`:223-226`), réinjecté (`:295`) via `SlowWritten.citizen_manager` (`slow.rs:671`). Genre complet : champ (`src/colony/colonie.rs:139`), clé (`:94`), `with_female` (`:165`), sérialisation (`:192`), lecture (`:216`) ; tests `Phase` `citizens.rs:665` et `:684` | **Tourne partiellement — ni le genre ni le détenteur ne manquent.** Le compteur `entities`/`Refresh` tourne (`citizens.rs:540-545`) ; le `Spawn` est éteint : `move_in=false` codé au dispatch (`slow.rs:337`, faute de lecteur `MOVE_IN`, `slow.rs:319-320`), donc la branche `females` (`citizens.rs:558`) est inaccessible. `citizen_effects` (`slow.rs:677`) rendu sans consommateur au slot. |
| `Visitors` — `Colony.java:490` (`mod.rs:189`) | `Visitors::tick_plan` (`src/manager_07/visitors.rs:511`) ; codec `read` (`:423`), `write` (`:454`), `TAG_VISITORS` (`:71`), `TAG_VISIT_MANAGER` (`:69`) | `hut_tick.rs:274` → `slow.rs:765` (`advance_visitors`, `slow.rs:383`) → `tick_visitors_of_record` (`slow.rs:515` : `read` `:523`, `tick_plan` par tranche `:526`, `write` `:529`) | Records relus/réécrits dans le `colonyStore` (`slow.rs:396-420`, forme plate `:423-427`) ; `alive` en param (`slow.rs:731`) mais le slot de production passe `&\|_\| true` (`hut_tick.rs:285`, neutre commenté `:231-235`) ; plan rendu `visitor_plan` (`slow.rs:683`), état dans `visitManager` du record réécrit au slot (`hut_tick.rs:297-301`) | **Tourne (état).** L'ancien « état à tenir au slot » est faux : nul détenteur requis, l'état vit dans le record. Réserves : `usable` toujours vrai en production et `visitor_plan` sans consommateur au slot — le pas tourne, ses sorties ne partent nulle part. |
| `Animals` — `Colony.java:491` (`mod.rs:190`) | Aucune fonction de tick : `Registry` animaux (`src/manager_03/animal.rs:299`), grep `fn tick` dans ce fichier = **0** (mesuré) | **0** (rien à appeler) | Aucun param (`slow.rs:720-734`) | **Conforme no-op.** Le libellé du port cite le no-op Java explicite (`AnimalManager.java:361-364`, `mod.rs:151-152`). Rien ne manque. |
| `AttackingPlayers` — `Colony.java:492` (`mod.rs:191`) | `AttackingPlayers::update_attacking_players` (`src/combat_threat/registry.rs:416-423`) ; livre `AttackingPlayers` (`:239`) | **0** : grep `update_attacking_players` dans `src/` = définition + appels de test (`src/combat_threat/tests.rs:435,456,476,492,515,542,565,569`) + docs ; 0 dans `tile_entities`/`loops`/`slow.rs` | Aucun param : ni livre, ni `visitors`/`subscribers`/`observed`/`claim` (`slow.rs:720-734`). `visiting_players` **existe** au record (`src/colony/colonie.rs:326`), écrivains `add/remove_visiting_player` (`:395`/`:407`) mais grep hors `colonie.rs` = 0 appelant de production (tests `colonie.rs:1061+` seuls) ; jamais persisté (`:324-326`), relu vide (`:686`). `GuardState` (`src/game_events/attacking_player.rs:266`) non assemblé | **Ne tourne pas.** L'ancien « champ à créer » est faux pour `visitingPlayers` : le champ et ses écrivains existent. Manque l'assemblage au slot (livre tenu, gardes observés, écrivain branché) — voir finale. |
| `Events` — `Colony.java:493` (`mod.rs:192`) | `Lifecycle::tick` (`src/events/raid.rs:278`). `EventBook` (`src/manager_05/events.rs:285`) n'a pas de tick ; sa doc renvoie à `Lifecycle` (`:352-354`) | `hut_tick.rs:274` → `slow.rs:772-775`, une passe par tranche due | `raids` en param (`slow.rs:727`) : détenteur `HutTick.raids` (`hut_tick.rs:29`), créé `Lifecycle::new` si mairie vue (`:210-213`), réinjecté (`:294`) via `SlowWritten.raids` (`slow.rs:663`) ; `Trace` créée au dispatch (`slow.rs:773`) | **Tourne.** `raid_steps` (`slow.rs:666`) rendu sans consommateur au slot (voir intro). |
| `Buildings` — `Colony.java:494` (`mod.rs:193`) | Pas de fonction générique : `tick_tavern` (`src/tile_entities/slow.rs:555`) et `tick_barracks` (`:600`) | `hut_tick.rs:274` → `slow.rs:786` (taverne) et `:795` (caserne) | Le slot ne ramasse que deux types : taverne `hut_tick.rs:183-184`, caserne `:186-188`. Taverne : compound (`slow.rs:725`), `citizens`/`cap` relus du record (`hut_tick.rs:236-237`), `alive` vrai (`:285`), `draw=0` (`:273`). Caserne : état tenu `HutTick.barracks` (`hut_tick.rs:23`), réinjecté (`:293`) | **Partiel.** Deux bâtiments tournent ; aucun balayage générique des modules tickants ni registre de bâtiments au slot. Chantier d'énumération, pas un champ. |
| `Graves` — `Colony.java:495` (`mod.rs:194`) | Entrée dispatchée : `Grave::on_colony_tick` (`src/tile_entities/grave.rs:134`) via `tick_grave` (`slow.rs:538`). Doublon non branché : `Graves::tick` (`src/manager_05/graves.rs:604-608`, `probe`/`rot`) | `hut_tick.rs:274` → `slow.rs:802-804` (une tombe par compound passé) | `graves` en param (`slow.rs:724`) ramassés au slot par type (`hut_tick.rs:175-177`), compounds réécrits rendus au monde (`:313-320`) ; `grave_ticks` (`slow.rs:648`) sans consommateur au slot | **Tourne par l'autre entrée.** `Graves::tick` reste non branché (grep : seul son test, `graves.rs:951`) — doublon bloqué faute de sonde `Slot`/`rot`, pas le pas. |
| `Reproduction` — `Colony.java:496` (`mod.rs:195`) | `decide` (`src/manager_06/reproduction.rs:604`) ; `Situation` (`:562`), `Gate` (`:151`), `Candidate` (`:258`) | **0** : grep `decide(` = définition + tests (`reproduction.rs:941,958,1000,1106,1115,1133,1168,1182` ; test `src/manager_06/mod.rs:129` sous `#[test]` `:117`) ; 0 dans `slow.rs`/`hut_tick.rs` | Aucun param `Situation` ; le `draw` du slot (`FnMut() -> i32`, `slow.rs:733`) n'est pas le trait `Draws` (`reproduction.rs:299-304`). Dérivables aujourd'hui : `citizens`/`initial` (record, `DEFAULT_INITIAL_CITIZENS` `src/citizens/happiness/disease.rs:94`) et `has_male`/`has_female` (`Gate:162`/`:164`, du genre `colonie.rs:139`) — l'ancien « genre absent » est faux ici aussi. Sans source au slot : `move_in` (même lecteur absent, `slow.rs:319-320`) ; faits famille `Candidate.partner:264/siblings:266/children:268/parents:270/suffix:272` absents de `Citizen` (`colonie.rs:134-148`) ; `spare_bed_house` (`:167`) — la règle `house_with_spare_bed` existe (`src/manager_05/registry.rs:536`) mais 0 appelant de production mesuré, et `Building` du record (`colonie.rs:242-246`) ne porte ni modules ni lits ; `max_citizens` via `Ceiling` (`citizens.rs:103`, `ceiling()` `:374`) mais grep `set_caps` hors `citizens.rs` = 0 ; `happiness` (`Situation:583`) sans assemblage mesuré | **Ne tourne pas — chantier.** `Situation` n'est jamais assemblée en jeu ; plusieurs faits manquent (famille, `move_in`, maison à lit libre), ce n'est pas un ticket d'une donnée. |
| `Quests` — `Colony.java:497` (`mod.rs:196`) | `QuestBook::tick` (`src/manager_09/quests.rs:418`) ; trait `Actor` (`:253-274`) | **0** : impls `Actor` mesurées = `Fake` (`quests.rs:880`) et `Blind` (`:916`) en test, `Nobody` (`src/manager_09/mod.rs:101`) sous `#[cfg(test)]` (`:89`) ; grep `book.tick(` hors tests du module = 0 | Aucun param livre/registre/acteur (`slow.rs:720-734`) ; `QuestBook::read` exige un `Registry` de templates (`quests.rs:677`, table `Registry` `:125` passée en paramètre, doc `:119-123`), non chargé dans le chemin lent | **Ne tourne pas.** Reste un ticket d'assemblage (acteur de production + livre tenu au slot + registre chargé), pas « un champ à créer » seul. |
| `OfflineTime` — `Colony.java:499-511` (`mod.rs:197`) | Règle du seuil seule : `offline_seconds` (`src/util_api/time.rs:176`, `past_millis > ONE_HOUR_MILLIS`) | **0** : grep `offline_seconds(` dans `src/` = définition + ses tests (`time.rs:319-324`) seuls | Aucun param millis murales (`slow.rs:720-734`) ; le slot a `game_time` (`hut_tick.rs:47`), pas une horloge murale. Greps du jour : `wall_clock` dans les `.rs` de `src/` = 0 appel (libellés/docs seuls), dans `.horizon/sdk` = 0 ; `lastOnlineTime` absent des champs de `Colony` (`colonie.rs:300-326` lus) | **Ne tourne pas, bloqué par une API** : horloge murale serveur absente, plus `lastOnlineTime` à créer/persister. Le seul pas restant de cette classe. |
| `ChildTime` — `Colony.java:513` (`mod.rs:198`) | `update_child_time` (`src/wire_tick/child_time.rs:46`) | `hut_tick.rs:274` → `tick_slow_with` (`slow.rs:735`) → `advance_town_hall_with` (`:233`, si dues) → `advance_child_time` (`:255`) | Tranches dues de la porte (`slow.rs:227-228`) ; record relu du `colonyStore`, `has_children` = scan du record (`src/colony/colonie.rs:370`), seul `childTime` réécrit (`slow.rs:271-290`) | **Tourne.** Aucun manque. |
| `ChunkLoadTimer` — `Colony.java:514` (`mod.rs:199`) | Aucune fonction de colonie au port qui ticke les timers/listes de chunks | **0** : grep `chunk_set_` dans `src/` = 0 appel (mentions `.md` seules, ex. `src/wire_tick/MANQUANT.md:115`) | Aucun param (`slow.rs:720-734`) ; `Watch.force_load` (`src/wire_tick/gate.rs:44`) seulement lu par `update_state` (`:165`), et `watch_from_players` le laisse à zéro : « les tickets de chunk ne sont pas posés » (`gate.rs:79-80`). État absent du record (`colonie.rs:300-326`). L'API de tickets du SDK existe : `chunk_set_mod_forced`/`chunk_set_transient_forced` (`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:924`/`:941`, grep du jour) | **Ne tourne pas.** Reste un ticket de données/câblage (timers + listes à tenir, tickets à poser) — pas une API à demander. |

## Ce qui ne fonde pas de ticket de données

Tournent déjà, avec leur appelant de production au-dessus : `CleanUpBuildings`
(record seul), `Citizens` (branche compteur), `Visitors` (état dans le record),
`Events`, `Graves` (entrée dispatchée), `ChildTime`. `Animals` est un no-op
conforme. `Buildings` est partial : l'énumération des modules tickants au-delà
de la taverne et de la caserne est un chantier, pas une donnée.

Pour `Citizens` et `Visitors`, les deux verdicts de l'ancien audit sont faux
sur `e8bf81f3` : le genre existe et `Phase::of` le compte (`colonie.rs:139`,
`citizens.rs:271`), le détenteur du `Manager` existe au slot
(`hut_tick.rs:36`) et l'état `Visitors` est relu/réécrit dans le record à
chaque passage (`slow.rs:515-530`). Restent, hors « ticket de données » :
le lecteur `MOVE_IN` absent (`slow.rs:319-320`, qui éteint le `Spawn` des
citoyens et la porte de reproduction) et les plans/effets rendus par
`SlowWritten` sans consommateur au slot (`hut_tick.rs:274-320` lus : seuls
les trois états et les compounds sont repris).

## Ce qui fonde encore un ticket

Chaque ligne garde sa mesure ; les deux lignes de l'ancien audit qui ne
tiennent plus en sortent.

- **`AttackingPlayers`** — assemblage, pas champ : `visiting_players` existe
  (`colonie.rs:326`) avec écrivains (`:395`/`:407`), mais 0 appelant de
  production de `update_attacking_players` (`registry.rs:416`, tests seuls)
  et 0 appelant de production des écrivains hors `colonie.rs`. À tenir au
  slot : le livre `AttackingPlayers` (`registry.rs:239`), les `GuardState`
  assemblés (`attacking_player.rs:266`) et l'écrivain des visiteurs.
- **`Quests`** — assemblage : aucune implémentation de production de `Actor`
  (`quests.rs:253` ; `Fake`/`Blind` en test `quests.rs:880`/`:916`, `Nobody`
  sous `#[cfg(test)]` `mod.rs:89-101`), livre et `Registry` de templates
  (`quests.rs:125`) non tenus par le slot.
- **`ChunkLoadTimer`** — données + câblage : timers/listes absents du record
  (`colonie.rs:300-326`), `force_load` jamais que lu (`gate.rs:44`/`:165`,
  laissé à 0 `gate.rs:79`), tickets SDK présents mais 0 appel port
  (`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:924`, grep `chunk_set_` = 0 appel `.rs`).

`Reproduction` fonde un **chantier**, pas ce ticket simple : `Situation`
jamais assemblée (0 appelant de `decide`, `reproduction.rs:604`), faits de
famille absents de `Citizen` (`reproduction.rs:264-272` contre
`colonie.rs:134-148`), `move_in` sans lecteur, `set_caps` et
`house_with_spare_bed` sans appelant de production mesuré.

## Bloqué par une API absente

- **`OfflineTime`** seul : règle du seuil présente (`time.rs:176`) mais
  0 appelant, 0 horloge murale (`wall_clock` = 0 dans `src/` `.rs` et dans
  `.horizon/sdk`, greps du jour) et `lastOnlineTime` absent du record
  (`colonie.rs:300-326`). À porter comme demande d'API + donnée à persister.

Note doublon : `Graves::tick` (`manager_05::graves`, `graves.rs:604-608`)
reste non branché faute de sonde `Slot`/`rot` au slot ; le pas `Graves`
tourne par `Grave::on_colony_tick` (`grave.rs:134` via `slow.rs:804`), donc
seul le doublon est bloqué, pas le pas.
