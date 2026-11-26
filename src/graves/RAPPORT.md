# graves — les tombes des colons

Mesuré le 23/11/2026 sur `/workspace/minecolonies-src` (MineColonies 1.20.1) et sur
`/workspace/port-minecolonies/src`. **Ce module n'a été écrit qu'après lecture des
quatre modules qui portent déjà des tombes** — `manager_05`, `tile_entities`,
`entity_ai`, `ai_work_12` — plus `moduleviews`, `compat_journeymap`, `events`,
`entity::death` et `manager_04`. L'audit ci-dessous dit, règle par règle, ce qui
existait déjà et ce qui manquait : c'est lui qui décide de ce qui est écrit ici.

## 1. L'audit, règle par règle

### `GraveManager.java` (332 l.) — **déjà porté, intégralement**

| Règle Java | Où dans le port | Écart |
| --- | --- | --- |
| `read` `:70-82` | `manager_05/graves.rs:496` (`Graves::read`) | aucun |
| `write` `:90-101` | `:516` (`Graves::write`) | aucun |
| `onColonyTick` `:109-133` | `:604` (`Graves::tick`) | aucun |
| `addNewGrave` `:154-170` | `:532` (`Graves::add`) | aucun |
| `removeGrave` `:177-182` | `:546` (`Graves::remove`) | aucun |
| `reserveGrave` `:191-201` | `:553` (`Graves::reserve`) | aucun |
| `unReserveGrave` `:204-211` | `:567` (`Graves::unreserve`) | aucun |
| `reserveNextFreeGrave` `:219-242` | `:580` (`Graves::reserve_next_free`) | aucun |
| `createCitizenGrave` `:254-331` | `find_site` `:241` + `Graves::fill` `:646` | aucun |

**Rien de `GraveManager` n'est récrit ici.** Ce module l'appelle : `building.rs`
utilise `Graves::unreserve` et `Graves::reserve_next_free`, `view.rs` utilise
`Graves::read` et `Graves::positions`.

### `TileEntityGrave.java` (252 l.) — **déjà porté, sauf une clé**

| Règle Java | Où | Écart |
| --- | --- | --- |
| la décomposition `:228-251` | `tile_entities/grave.rs:134` (`Grave::on_colony_tick`) **et** `manager_05/graves.rs:310-354` (`Decay`) | **portée deux fois** (voir §5) ; ce module n'en ajoute pas une troisième |
| les clés `decaytimer` / `decayed` `:145-168` | `tile_entities/grave.rs:36-39`, `:92-140` | aucun |
| le contenu et `isEmpty` `:92-138` | `tile_entities/grave.rs:176-186` | aucun |
| la clé `gravedata` `:148-153`, `:164-167` | **rien** : `tile_entities/grave.rs:23-26` dit que le tag est conservé opaque, et `tile_entities/MANQUANT.md` §9 le liste | **c'est le manque** → `data.rs` |

### `GraveyardManagementModule.java` (370 l.) — **la donnée n'existe pas**

| Règle Java | Ce qui existe | Écart exact |
| --- | --- | --- |
| `deserializeNBT` `:87-112` | `building/behaviour/modules.rs:311` déclare **la clé** `graveyard` (`data()`) ; `colony_buildings/MANQUANT.md:37` écrit « `graveyard` est déclaré sans capacité » | aucun lecteur → `module.rs::read` |
| `serializeNBT` `:114-130` | idem | aucune écriture → `module.rs::write` |
| `serializeToView` `:132-170` | le **type client** existe : `moduleviews/lists.rs:200-263` (`lists::Graveyard`, `moduleviews/mod.rs:138-139`) | **avant ce module**, le type n'avait aucun producteur : `Graveyard::new` n'était appelé que dans ses propres tests (`lists.rs:396`, `:407`, `:418`) → `module.rs::view` |
| `migrateLegacyGravePositions` `:177-184` | rien | → `module.rs::migrate_legacy` |
| `readGravePositions` / `writeGravePositions` `:191-222` | rien | → `module.rs::read_plots` / `write` |
| `getGravePositions` `:229-232` | rien | → `module.rs::plots` |
| `registerGravePosition` `:240-247` | `placement::kind::is_named_grave` sait reconnaître le bloc, mais personne ne l'appelle pour une place | → `module.rs::register_plot`, appelé par `building.rs::register_block_position` |
| `getRandomFreeVisualGravePos` `:254-273` | `ai_work_12/facts.rs:463` reçoit `burial_search: Option<Pos>` **en fait** | la règle manque → `module.rs::free_plot` |
| `setLastGraveData` / `getLastGraveData` `:279-292` | `ai_work_12/facts.rs:443` réduit ça à `last_grave_data: bool` (`ai_work_12/MANQUANT.md` §7) | la **donnée** manque → `module.rs::set_last_grave` + `data.rs` |
| `hasRestingCitizen` `:299-309` | `entity_ai/facts.rs:523` reçoit `graveyard: Option<Pos>` déjà filtré (`EntityAIMournCitizen.java:300-301`), consommé par `entity_ai/mourn.rs:99-102` | la règle manque → `module.rs::has_resting_citizen` |
| `buryCitizenHere` `:318-369` | `ai_work_12/facts.rs:469` reçoit `bury_succeeds: bool` | la règle manque → `module.rs::bury` |

### `BuildingGraveyard.java` (142 l.) — **rien n'existe**

| Règle Java | Ce qui existe | Écart exact |
| --- | --- | --- |
| `currentGrave` `:46` + `getGraveToWorkOn` `:75-94` | `ai_work_12/facts.rs:445` reçoit `grave_to_work_on: Option<Pos>` **en fait** ; `ClearCurrentGrave` n'existe que comme **effet décidé** (`ai_work_12/mod.rs:491`, `Effect::ClearCurrentGrave`) | ni le champ ni la réservation → `building.rs::grave_to_work_on` |
| `keepX` pelle + totem `:57-58` | la **forme** de la carte est `buildings_core/container.rs:231-300` (`Kept`), et rien n'y met les règles du cimetière | → `building.rs::kept`, `keeps_shovel`, `keeps_item` |
| `currentGRAVE` `:40`, `:96-121` | rien | → `building.rs::read` / `write_current` |
| `getSchematicName` `:125-128`, `getMaxBuildingLevel` `:130-134` | `building/kind.rs:90` (nom), `colony_buildings/catalog.rs:137` (niveau 5) | rien à refaire : `building.rs::schematic()` et `max_level()` lisent ces deux tables |
| `registerBlockPosition` `:136-141` | rien | → `building.rs::register_block_position` |
| la répartition `building_modules` `AbstractBuilding.java:349-361` | rien : le port n'a aucun routage de NBT de module | → `building.rs::module_compound` |

### `GraveManagerView.java` (99 l.) — **rien n'existe**

| Règle Java | Ce qui existe | Écart |
| --- | --- | --- |
| `read` `:32-47` | le **serveur** : `manager_05/graves.rs:496` | la face client manque ; le port la fait lire par `Graves::read` au lieu de recopier la boucle → `view.rs::GraveView::read` |
| les 8 mutateurs inertes `:49-98` | rien | → `view.rs` |

### `FieldDataModifier.java` — **hors sujet**

`core/colony/FieldDataModifier.java` (69 l.) est le modificateur de bonheur des
**champs du fermier** (`canFarm`, `numberDaysInactive`), pas une tombe. Le brief le
range dans « les tombes » ; ce module ne le lit pas.

## 2. Ce que le brief annonçait, et ce que la mesure dit

Le brief donne trois morceaux « mesurés le 23/11 comme **jamais cités** dans le
port ». Faux pour les trois :

| Morceau | Occurrences mesurées (`grep -o "grave\|Grave" \| wc -l`) | Ce qui y est |
| --- | --- | --- |
| `GraveManager.java:254-331` | `manager_05` : **181** | la carte, la réservation, `createCitizenGrave` en entier |
| `TileEntityGrave.java:228-251` | `tile_entities` : **123** | la décomposition (deux fois, voir §5) |
| le cimetière | `entity_ai` : **139** | le deuil, la tombe nommée lue par son texte |
| le croque-mort | `ai_work_12` : **212** | les six états, les efforts, la chance, les 13 refus |
| la fenêtre | `moduleviews` : **59** | le type de vue et ses comptes de places |

Les compteurs du brief (54 / 40 / 35 / 30) ne sont pas les miens : la commande
ci-dessus compte les **occurrences des deux mots** dans tous les `.rs` du dossier,
y compris les tests et la documentation. Le classement, lui, est le même — et il
dit que la logique existait déjà.

## 3. Ce qui est livré — **seulement le manque de §1**

| Fichier | Contenu | Tests |
| --- | --- | --- |
| `data.rs` | `GraveData` / `IGraveData` : trois champs nullables, `read`/`write` qui n'écrivent que le non-nul, `plaque()` (le découpage du nom de `:339-349`) | 7 |
| `module.rs` | `GraveyardModule` : les quatre données, `read`/`write`/`migrate_legacy`, `register_plot`, `has_resting_citizen`, `free_plot`, `bury` (journal ordonné + `CitizenBuried`), `view` (remplit le type existant) | 14 |
| `building.rs` | `GraveyardBuilding` : `currentGrave`, `grave_to_work_on` (branché sur `manager_05::graves`), les deux `keepX`, `currentGRAVE`, la répartition `building_modules` | 8 || `view.rs` | `GraveView` : `read` délégué à `Graves::read`, et les huit mutateurs inertes | 4 |
| `nbt.rs` | les lectures de tags partagées (sixième copie, voir §4) | 3 |
| `mod.rs` | la carte du module, les raccords, deux tests de bout en bout | 2 |

**38 tests**, tous verts (`module-check graves`). Mesure du 23/11/2026 :
**2 299 lignes** de fichier, dont **1 420 hors tests** et **699 de code pur** (hors commentaires et lignes vides). La moitié du
poids est la documentation, et chaque règle y cite sa ligne Java.

## 4. Ce que ce module n'écrit pas, parce que ça existe déjà

- la carte des tombes, la réservation, `createCitizenGrave` : `manager_05::graves` ;
- la décomposition : `manager_05::graves::Decay` et `tile_entities::grave::Grave` ;
- le contenu d'une tombe et sa taille : `tile_entities::grave` (54 slots) ;
- les trois lignes d'une tombe nommée **stockées** : `tile_entities::named_grave` ;
- la fenêtre du cimetière **comme type** : `moduleviews::lists::Graveyard` ;
- les décisions du croque-mort (six états, trois efforts, chance, refus) : `ai_work_12` ;
- la mort d'un colon (`grave`, `drops`, `mourns`) : `entity::death:120-124` ;
- le deuil (`updateCitizenMourn`) : `manager_04::citizens:288-290` ;
- `graves_dug` et `citizens_resurrected` : `util_api::stats:143-144` ;
- la forme de l'événement `CitizenBuried` : `events/payload.rs:264-277` ;
- les waypoints JourneyMap sur les tombes : `compat_journeymap::deathpoints:69-72` ;
- `/minecolonies citizens kill` : `commands::citizen_admin` — la commande appelle
  `die(...)` (`CommandCitizenKill.java:67`), donc **aucune règle de tombe propre** ;
- le placement des blocs `grave` / `namedgrave` : `placement::kind:44-47`, `:185-192`.

**Et six choses que ce module lit au lieu de les nommer une fois de plus.** C'est
la deuxième moitié de la consigne (« ne duplique pas ce qui existe »), prise dans
l'autre sens — une constante ou un type déjà porté n'est pas réécrit ici :

| Ce dont `graves` a besoin | Ce qui le portait déjà | Où |
| --- | --- | --- |
| la clé `building_modules` | `persistence::format::KEY_BUILDING_MODULES` | `persistence/format.rs:118` (la copie de `building/instance.rs:56` est privée à `crate::building`) |
| la clé du module (`graveyard`) | `ModuleKey::Graveyard.key()` | `colony_buildings/key.rs:242` |
| le nom du schéma | `crate::building::Kind::Graveyard.name()` | `building/kind.rs:90` — même chaîne que `BuildingGraveyard.java:30` pour cette hutte |
| le niveau maximal (5) | `catalog::spec_of(..).max_level` | `colony_buildings/catalog.rs:56`, `:137` |
| la carte `keepX` | `buildings_core::container::Kept` | `buildings_core/container.rs:231-300` |
| le prédicat d'outil et son plafond | `ToolKind::accepts`, `jobs::max_equipment_level`, `TOOL_LEVEL_WOOD_OR_GOLD` | `jobs/tool.rs:167`, `:206`, `:41` |

Le `nbt.rs` de ce module est en revanche une **sixième copie** assumée :
`colony::nbt`, `building::nbt`, `requests::nbt`, `manager_04::nbt` et
`manager_05::nbt` sont tous `mod nbt;`, donc privés à leur module, et élargir l'un
d'eux serait une écriture hors de `src/graves`.

## 5. Ce que la lecture des modules existants a trouvé

1. **La décomposition est portée deux fois, et les deux ne prennent pas le même
   délai.** `manager_05/graves.rs:338` fait `tick(delay: i32)` ;
   `tile_entities/grave.rs:134` fait `on_colony_tick(delay: f64)` — c'est le type
   de Java (`TileEntityGrave.java:228`), et c'est celui qui reproduit la
   troncature `int -= double`. `manager_05` ne modélise que le délai entier de
   `MAX_TICKRATE` (500). Pour tout appel entier les deux tombent d'accord ; pour
   un délai fractionnaire, seul `tile_entities` dit la vérité. Ce module n'ajoute
   pas de troisième copie et ne tranche pas à la place des deux propriétaires.
2. **`entity_ai` et `data.rs` ne découpent pas le nom de la même façon.** Java
   écrit sur la plaque `StringUtils.split(name)[0]` puis
   `name.replaceFirst(firstName, "")` (`GraveyardManagementModule.java:339-340`),
   soit `"Ada"` et `" Lovelace"` — **avec l'espace de tête**. Le deuil refait le
   même calcul pour retrouver la tombe (`EntityAIMournCitizen.java:189-203`), donc
   Java est cohérent avec lui-même. Le port, lui, a `entity_ai/facts.rs:556-563` :
   `full.split_once(' ')` rend `"Lovelace"` **sans** l'espace, et compare aux
   lignes de la plaque (`grave_of_deceased`). Avec les lignes que ce module écrit
   — fidèles à Java — le deuil ne reconnaîtra pas la tombe. **L'écart est dans
   `entity_ai`, pas ici** : la correction est de découper comme Java (premier mot,
   puis le reste **tel quel**), et ce rapport la signale sans toucher au dossier.
3. **`hasRestingCitizen` n'était pas seulement absent : son appelant attend un
   fait.** `EntityAIMournCitizen.java:300-301` interroge le premier cimetière dont
   la liste contient un des morts du citoyen. Le port a le consommateur
   (`entity_ai/mourn.rs:99-102`) et un fait déjà filtré (`entity_ai/facts.rs:523`) ;
   `module.rs::has_resting_citizen` est la règle qui manquait entre les deux.
4. **`/minecolonies citizens kill` n'ajoute aucune règle de tombe.**
   `CommandCitizenKill.java:67` appelle `die(...)` avec une source `CONSOLE` : le
   chemin est celui de `EntityCitizen.die`, donc `entity::death` décide (tombe si
   le colon est dans sa colonie et visible). Il n'y a rien à porter.

## 6. Quatre choses que la lecture du Java a trouvées

1. **`buryCitizenHere` plante sur un nom sans mot.** `:339` fait
   `StringUtils.split(name)[0]` : un nom nul donne une `NullPointerException`, un
   nom fait d'espaces une `ArrayIndexOutOfBoundsException`, **après** que le bloc
   a été cassé (`:329`) et la plaque posée (`:330-331`). Le port nomme le refus
   (`Refusal::Nameless`) et rend les pas déjà écrits (`Stopped::done`) ; un test
   vérifie qu'il y en a deux.
2. **`replaceFirst` est une expression régulière.** `:340` retire le prénom avec
   `String.replaceFirst(firstName, "")` : un nom contenant `(`, `[` ou `\` lève
   une `PatternSyntaxException`. Le port retire la première occurrence
   **littérale** — même texte pour tous les noms que ce mod génère, aucune
   exception. Divergence déclarée, testée.
3. **La migration efface ce qu'elle ne trouve pas.** `migrateLegacyGravePositions`
   (`:177-184`) appelle `readGravePositions`, qui commence par
   `gravePositions.clear()` (`:193`). Un fichier portant à la fois l'ancienne liste
   à plat et celle du module voit la neuve **perdue**. Java le fait, le port
   aussi, et le test le dit.
4. **`serializeToView` n'a pas d'ordre stable.** `gravePositions` est un
   `HashSet<Tuple<…>>` (`:78`) écrit tel quel (`:165-169`) : deux passages peuvent
   produire deux paquets différents. Le port trie — ensemble identique, séquence
   fixe — ce qui est aussi ce qui rend le test possible.

## 7. Ce qui reste (détail et coût dans `MANQUANT.md`)

1. `serializeToView` tel quel : il écrit dans un `FriendlyByteBuf`, que le SDK n'a
   pas. La **décision** est livrée (la `lists::Graveyard` remplie).
2. `IMinecoloniesAPI.getEventBus()` : l'événement est construit et rendu ; c'est
   `crate::events` qui l'identifie et le poste.
3. `blockGrave` / `blockNamedGrave` : le port reçoit `is_named_grave` et `placed`
   en booléens et ne place aucun bloc.
4. `citizenData.serializeNBT()` : le NBT du citoyen est **transporté, jamais
   interprété** ; la résurrection est `crate::ai_work_12` (`Effect::ForgetGraveData`).
5. `Direction.byName` : la source vanilla n'est pas dans l'arbre ; le port accepte
   les six noms dans les deux casses (tolérance déclarée, testée).
6. `IBuildingEventsModule` : le module Java l'implémente et n'écrase **aucune** de
   ses quatre accroches (`IBuildingEventsModule.java:13-30`) — mesure, pas manque.
