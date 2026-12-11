# Audit — classes Java jamais citées, rangs 121 à 160 (40 classes)

**Verdict général : mesuré, pas opiné.** Chaque famille et chaque classe
isolée porte un compteur ou un `fichier:ligne` vérifiable. Ce document ne
porte aucune classe : c'est la suite de `AUDIT_CLASSES_NON_CITEES_7.md`
(rangs 111-120), dans la même forme, avec les tableaux par famille demandés
par le ticket T-0195. La tranche suivante (rangs 161-201) écrira
`AUDIT_CLASSES_NON_CITEES_9.md` ; son contenu n'est pas anticipé ici.

## Mesure

- **SHA des preuves** : `c99ad36461863e64e40393176b2a378dc2606ac3`
  (`bureau/integration`, fusion T-0190, base du worktree ; mesure du
  11/12/2026) — chaque preuve `fichier:ligne` ci-dessous a été rouverte sur
  l'arbre de ce commit.
- **Compte et fraîcheur** : `etat.json` a été généré sur le commit
  `d3b3e86e` (`fusion T-0189`, 2026-12-11T05:08Z) : **2062** classes Java,
  **1860** citées, **202 jamais citées**. Re-mesure sur `c99ad364` :
  **201 jamais citées** (`src/citizen_handlers/speech.rs`, T-0190, cite
  désormais `EventType.java`). Les rangs ci-dessous sont ceux de la table
  du ticket (rangs **121-160**), non recalculés.
- **Tranche** : rangs **121-160**, soit **40 classes**. La table du ticket
  additionne **1111** lignes Java ; **mon total mesuré par `wc -l` est
  1071**, soit un écart de **40 lignes, exactement 1 par classe** : chaque
  fichier mesuré sous `minecolonies-src/src/main/java/...` fait une ligne
  de moins que la table (ex. `IMinimumStockModule.java` : 33 lignes
  mesurées, dernière ligne `}` suivie d'un saut de ligne, contre 34 dans
  la table). Tous les compteurs « Lig. » de ce document sont les valeurs
  `wc -l` mesurées le 11/12/2026, et les sommes par famille et par verdict
  sont celles de ces valeurs.
- **« Citée »** = définition de `port-etat.py` : `\b<Classe>\.java\b` dans
  les `*.rs` de `src/`. Compte **0** pour chacune des quarante classes.
- **Recontrôle des 40 d'un coup** : une seule boucle (chemin Java + `wc -l`,
  fichiers Java autres citant le nom, fichiers Rust citant le nom nu,
  occurrences dans les `MANQUANT.md`), sortie dans **`/tmp/verif.txt`**
  (234 lignes). Les comptes de fichiers Java autres et de fichiers Rust
  reproduisent la colonne de la table du ticket pour les 40 classes
  (ex. `IBuildingEventsModule` : 20 fichiers Java autres, 3 Rust ;
  `ColonyProgressType` : 0 et 0).

## Méthode (celle des sept tranches précédentes, une verdict ajouté)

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
les classes hors famille ont leur ligne propre, verdict et preuve comprises.

## Les familles

### Modules de bâtiment sans objet — `api/colony/buildings/modules` (4 classes, 113 lig.)

`IMinimumStockModule` (n°121, 33), `IBuildingEventsModule` (n°129, 31),
`IModuleWithExternalBlocks` (n°140, 28), `IPersistentModule` (n°154, 21).

| Verdict | Preuve |
|---|---|
| `a porter` | Les quatre ne sont que des clés du conteneur Rust (`src/colony_modules/container.rs:45,52-54` : `BuildingEvents`, `MinimumStock`, `ExternalBlocks`, `Persistent`) ; aucun n'a d'objet Rust portant ses méthodes. Par membre : n°121 `addMinimumStock`/`removeMinimumStock`/`isStocked` (Java `:17,25,32`) absents — seul le plafond par niveau est porté (`STOCK_PER_LEVEL = 5`, `src/colony_buildings/capacity.rs:49-51`) ; n°129 les quatre callbacks par défaut (Java `:13-30`) ne sont pas dispatchés — « le port n'a pas de modules typés avec callbacks » (`src/manager_04/building_events/MANQUANT.md:42`) ; n°140 `onBlockPlacedInBuilding`/`getRegisteredBlocks` (Java `:21,27`) : `grep -rn "on_block_placed_in_building\|registered_blocks" src` = **0** occurrence Rust ; n°154 `serializeNBT`/`deserializeNBT` sont des défauts vides (Java `:14,20`) et `grep serial src/colony_modules/*.rs` ne rend que la clé (`container.rs:54`) — la sérialisation existe par module ailleurs, sans contrat commun. |

### Fabriques de jetons — `api/colony/requestsystem/token` (2 classes, 66 lig.)

`InitializedTokenFactory` (n°122, 33), `RandomSeededTokenFactory` (n°123, 33).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `InitializedTokenFactory.getNewInstance` rend `new StandardToken()` (`:16-18`), `RandomSeededTokenFactory` tire un `UUID` de `new Random(input)` (`:14-18`). Rust : les deux noms ne sont qu'au catalogue déclaré (`src/rs_factory/init.rs:44-49`, doc « This is a list, not a claim » `:44-46`) ; `install_in_scope` n'enregistre que deux fabriques sur 59 (`init.rs:512-524`, 57 absentes) et le module le dit : « Ce n'est pas une API manquante, c'est du travail qui n'est pas fait » (`src/rs_factory/MANQUANT.md:72-77`, jetons nommés `:74`). Le jeton lui-même est porté (`Token`, `src/colony_requests/token.rs:33` ; source fraîche `Tokens::take` `:113`), pas l'étape fabrique — ni le jeton aléatoire, ni la graine `Random(seed)`. |

### Overlay d'item tenu en main — rendu + interface (2 classes, 62 lig.)

`ItemOverlayBoxesRenderer` (n°126, 31, `core/client/render/worldevent`),
`IBlockOverlayItem` (n°128, 31, `api/items`).

| Verdict | Preuve |
|---|---|
| `client hors SPEC` | Le renderer dessine les boîtes de l'item tenu en main (`ItemOverlayBoxesRenderer.java:17-25` : `renderLineBox` sur `OverlayBox` `:21`), l'interface n'existe que pour ce rendu (« render overlays while the player is holding the item », `IBlockOverlayItem.java:12-21`, record `OverlayBox` `:30`). Côté Rust, `OverlayBox` n'a qu'une occurrence, en doc (`src/render/overlay.rs:7`, liste des renderers Java de référence) ; aucun type ne porte les boîtes. Rendu client : `projects/port-horizon/SPEC.md:28`. |

### Modules de fenêtre — `core/client/gui/modules` (2 classes, 58 lig.)

`IWindowModule` (n°127, 31), `IWindowWithLayoutModule` (n°141, 27).

| Verdict | Preuve |
|---|---|
| `client hors SPEC` | Paquet `core/client/gui/modules` (Java `:1` des deux fichiers) ; méthodes par défaut `onOpened`/`onUpdate`/`onClosed`/`onButtonClicked` (`IWindowModule.java:13,18,23,30`), `onLayoutMounted`/`getLayout` pour la seconde (`IWindowWithLayoutModule.java:18,26`). Le port ne les compte que comme fichiers « qui ne sont pas des fenêtres » (`src/client_gui/mod.rs:95-98`), aucun comportement Rust derrière. GUI client : `projects/port-horizon/SPEC.md:28`. |

### Bases d'enregistrement des blocs — `api/blocks`, `api/blocks/interfaces` (3 classes, 88 lig.)

`IBlockMinecolonies` (n°130, 31), `AbstractBlockMinecoloniesHorizontal`
(n°138, 29), `AbstractBlockMinecolonies` (n°139, 28).

| Verdict | Preuve |
|---|---|
| `portee ailleurs` | Java : le contrat est `registerBlock`/`registerBlockItem`/`getRegistryName` (`IBlockMinecolonies.java:16,24,30`), implémenté tel quel par les deux classes abstraites (`AbstractBlockMinecolonies.java:17-26`, `AbstractBlockMinecoloniesHorizontal.java:18-27`, cette dernière héritant le `facing` de `HorizontalDirectionalBlock` `:10`). Dans le port, l'enregistrement est déclaratif : « **86 blocks are registered** » et les 86 fichiers de contenu existent (`src/blocks/mod.rs:5` ; `ls data/minecolonies/horizon/block \| wc -l` = **86**, mesuré), le `facing` de la plantation-field est dans ses `state_properties` (`data/minecolonies/horizon/block/blockhutplantationfield.json`, `facing` + `mirror`). Limites : aucune méthode `registerBlock`/`registerBlockItem` en Rust (`grep -rn register_block src/blocks` = 0) — pas de contrat typé, seulement les tables `src/blocks/` et le contenu. |

### Événements de spawn de colonie — `api/colony/colonyEvents` (2 classes, 53 lig.)

`IColonyStructureSpawnEvent` (n°136, 30), `IColonySpawnEvent` (n°150, 23).

| Verdict | Preuve |
|---|---|
| `a porter` | Java : `getSchematicSpawns`/`getShipDesc`/`setMaxRaiderCount` (`IColonyStructureSpawnEvent.java:18,23,29`), `setSpawnPoint`/`getSpawnPos` (`IColonySpawnEvent.java:15,22`). Rust : les deux noms ont **0** occurrence dans les `*.rs` (`/tmp/verif.txt` : `rust_files=0` pour les deux), et les concepts correspondants aussi — `schematic_spawns`, `ship_desc`, `setSpawnPoint` : aucune occurrence Rust (grep du 11/12/2026). Le `max_raiders` de `src/manager_03/raid.rs:354` est la configuration du raid porté depuis `RaidManager`, pas cette interface d'événement. Reste : les spawns de schéma, la description du navire et le point de spawn modifiables par l'événement. |

### Événements de colonie du bus — `api/eventbus/events/colony` (6 classes, 126 lig.)

`ColonyViewUpdatedModEvent` (n°146, 26), `ColonyNameChangedModEvent`
(n°156, 20), `ColonyDeletedModEvent` (n°157, 20),
`ColonyTeamColorChangedModEvent` (n°158, 20), `ColonyCreatedModEvent`
(n°159, 20), `ColonyFlagChangedModEvent` (n°160, 20).

| Verdict | Preuve |
|---|---|
| `portee ailleurs` | Les six entrées sont contiguës dans la table des sujets (`src/events/topic.rs:157-171`, noms Java, paquet `…api.eventbus.events.colony`, famille `AbstractColonyModEvent`, bus `Mod` — `ColonyViewUpdated` notant la vue côté client `:168-171`), et les six variantes existent dans le payload (`src/events/payload.rs:205,208,211,214,226,230` : `ColonyCreated`, `ColonyDeleted`, `ColonyFlagChanged`, `ColonyNameChanged`, `ColonyTeamColorChanged`, `ColonyViewUpdated`, chacune `{ id, colony }`). Limites : `IColony` devient un `i32` d'identifiant ; les sites Java d'émission ne sont pas branchés (`ColonyDeletedModEvent` : « aucun destinataire au bus », `src/manager/MANQUANT.md:177-179` ; création : `src/wire_founding/MANQUANT.md:78`). |

<!-- SUITE -->
