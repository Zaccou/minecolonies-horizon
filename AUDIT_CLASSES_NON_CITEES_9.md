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
