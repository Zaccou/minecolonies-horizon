# Ce que `src/commands_citizen/` ne peut pas faire — et où le faire

Dix points, chacun avec la ligne Java qui le prouve, ce que le port fait à la place, et le module
qui devrait le combler (§1 est réglé côté données, il ne reste que son câblage). Rien ici n'est un
`unwrap` déguisé : chaque manque est un refus nommé ou un effet que l'appelant doit exécuter.

---

## 1. L'uuid de l'entité est là ; il manque encore le câblage de `/mc trackPath <entity>`

`PathfindingUtils.trackingMap` (`PathfindingUtils.java:51`) est un `Map<UUID, UUID>` :
**joueur → entité**, et les deux toggles comparent des uuid d'entité
(`CommandCitizenTrack.java:66`, `CommandEntityTrack.java:53`).

Réglé côté données : `citizen_admin::target::Loaded` porte
`uuid: Option<u128>` (`src/commands/citizen_admin/target.rs`, `Loaded::with_uuid`), et le suivi
est un [`TrackTarget`] — `Citizen { colony, citizen, uuid }` ou `Entity(u128)` pour n'importe
quelle entité — porté par `Session::tracked` et `Effect::TrackCitizen`
(`src/commands_citizen/mod.rs`). Le toggle est le même des deux côtés
(`toggle_track`, `src/commands_citizen/track.rs`) : même uuid ⇒
`Effect::UntrackCitizen` (la ligne, le retrait, et le `SyncPathMessage` vide de
`CommandEntityTrack.java:56-58`) ; autre uuid ou aucune entrée ⇒ le `put` seul
(`:63`), sans rien retirer. `execute_track_entity` est la moitié « hors
citoyens » de ce toggle, testée sur les trois branches.

Ce qui reste, dit franchement :

- **aucune route ne l'expose** : `/mc trackPath <entity>` est enregistré sur la racine
  (`EntryPoint.java:104-105`), pas sous `citizens`, et `src/wiring.rs` ne route que
  `commands::run` (§10). `execute_track_entity` reçoit l'entité déjà résolue — la collection
  vide (`COMMAND_ENTITY_NOT_FOUND`, `CommandEntityTrack.java:45-52`) reste donc au futur
  appelant qui lira `EntityArgument.getEntities`, comme le garde-fou de source sans joueur
  (`:38-41`), que `execute_track_entity` prend pour prouvé ;
- **`uuid: None` reste un repli** : un appelant qui n'a pas d'uuid d'entité à donner tombe sur
  la comparaison de la paire `(colonie, citoyen)` (`TrackTarget::is_same_entity`), là où Java
  compare toujours deux uuid — un suivi ainsi enregistré survit à un rechargement d'entité
  (l'uuid réel a changé, la paire non), ce que la branche `Some` ne fait plus.

**Où le régler :** `src/wiring.rs` pour la route racine ; le repli disparaît le jour où tout
appelant remplit `Loaded::with_uuid`.

---

## 2. La source d'un `modify` : bloc et wagonnet réglés, fonction ouverte

`CommandCitizenModify.java:107-119` teste la console (`:107`, `instanceof MinecraftServer`), le
joueur en créatif (`:111`), et refuse tout le reste (`:115-117`) :

| Source | Java (`:107-119`) | Port |
| --- | --- | --- |
| `MinecraftServer` (console, RCON) | autorisée | autorisée (`Actor::console`) |
| joueur en créatif | autorisée | `Session::is_creative` |
| joueur en survie | refusée (`COMMAND_REQUIRES_CREATIVE`) | `RequiresCreative` (`modify::execute`) |
| **bloc de commande** | refusée (`:115-117`) | **`RequiresCreative`** |
| **wagonnet à bloc de commande** | refusée (`:115-117`) | **`RequiresCreative`** |
| fonction | refusée par le même `else` | comportement actuel conservé — ouvert, ci-dessous |

**Réglé (bloc, wagonnet).** `Actor` (`src/commands/rules.rs:35-44`) n'a que `player` et `op` : un
bloc au niveau 4 y est le même acteur que la console, donc la sorte voyage à côté —
`rules::SourceKind` (`Player` / `Console` / `CommandBlock` / `CommandBlockMinecart` / `Function`),
lu depuis le `CommandSource` du SDK (`command/mod.rs:10-46`) par `wiring::source_kind`, porté par
`Session::with_source` (défaut `Player`, le comportement des appelants qui ne le déclarent pas), et
refusé dans la branche `Modify` de `commands_citizen/mod.rs` après `officer_gate` : Java lit la
précondition, puis le switch (`:101-105`, contourné par le niveau 4 qu'un non-joueur apportant la
preuve de l'avoir passé détient déjà), puis ce `else`. Pas de champ sur `Actor` : il casserait les
littéraux des autres modules de commandes (`src/commands/mod.rs:846`, `src/loot_supply/reset.rs:314`,
`src/colony_commands/mod.rs:1868,1925`).

**Ouvert (fonction).** `CommandSource::Function` (`command/mod.rs:39-45`) ne porte que l'`id` et la
permission, pas la source qui l'a appelée : refuser « la fonction » serait inventer ce fait. Le port
garde donc le comportement d'aujourd'hui pour elle (jugée sur `Actor` seul, comme avant ce réglage),
et c'est le jour où le SDK exposera l'appelant que `wiring::source_kind` le recopiera dans la sorte.

---

## 3. L'enregistrement de colonie n'a pas d'état « actif »

`CitizenData.decreaseSaturation` ne fait **rien** si la colonie n'est pas active :

```java
if (colony != null && colony.isActive()) { this.saturation = Math.max(MIN_SATURATION, …); }
```
`CitizenData.java:1166-1170`

`crate::colony::Colony` (`src/colony/colonie.rs:211-228`) n'a aucun champ d'activité. Le port prend
la réponse de l'appelant : `Session::with_active(bool)`, vrai par défaut — donc une colonie
« fraîchement créée » se comporte comme une colonie active, ce qui est le cas courant, et le jour où
l'appelant sait, il le dit.

**Où le régler :** `src/colony/`.

---

## 4. L'enregistrement de colonie n'a pas de saturation

La valeur lue et écrite par `modify` est `CitizenData.saturation` (`CitizenData.java:93`, lue `:1193`,
écrite `:1201`), une donnée **de citoyen**. `src/citizens` porte les besoins (`needs.rs`) mais pas de
saturation persistée, et `Colony.citizens` n'a que `id` et `name` (`colonie.rs:112-117`).

Le port prend la valeur de l'appelant (`Session::with_saturation(colonie, citoyen, valeur)`) et refuse
quand elle manque, **avec le refus du voisin** `citizen_admin::Refusal::NoFacts`, plutôt que de partir
de zéro — un zéro aurait remplacé la faim réelle du citoyen par un chiffre inventé.

**Où le régler :** `src/citizens/` (la saturation appartient à `needs`).

---

## 5. `trackByType` est écrit mais jamais lu

`CommandTrackType` ne fait qu'écrire la carte. C'est `PathResult.checkDebugging`
(`PathResult.java:229-268`) qui la consomme, avec trois règles que le port n'a pas :

1. la correspondance est **insensible à la casse et par sous-chaîne** sur le nom simple de la classe
   du job (`job.getClass().getSimpleName().toLowerCase().contains(entry.getKey().toLowerCase())`) ;
2. le joueur doit être à **moins de 400 blocs** (distance de Manhattan) du point de départ du job
   (`:243-245`) ;
3. une entrée dont le joueur n'est plus connecté est **supprimée** au passage (`:234-238`).

`crate::entity_pathfinding` n'a ni job, ni nom de classe, ni table de suivi (`grep tracking` : rien).
`Effect::TrackType` et `Effect::ClearTrackedTypes` disent donc tout ce que la commande peut dire.

**Où le régler :** `src/entity_pathfinding/`, dans le futur module qui portera le job de pathfinding.

---

## 6. L'événement AI de `walk`, et le plantage de Java sur la console

`CommandCitizenTriggerWalkTo.java:81-102` construit un `AIOneTimeEventTarget`, l'ajoute aux
transitions du citoyen et le fait s'auto-évaluer à chaque tick : `walkToPos(…, 4, true)` tant que la
destination n'a pas changé, puis `setPauseTicks(100)`. Aucun de ces trois appels n'existe ici : le
port n'a pas d'AI de citoyen (`src/citizens/mod.rs` : pas de tick par entité, `entity_tick_pre` est
global).

`Effect::Walk { order: Walk::JobEvent { player, start, deadline, reach, pause_ticks } }` porte donc
**les paramètres exacts** (départ, échéance `start + 20*60*3`, portée 4, pause 100) mais rien ne les
consomme. Un câblage qui les lit devra respecter l'ordre de Java : les lignes d'abord (il n'y en a
pas), l'ordre ensuite.

**Le plantage.** `:76` et `:141` écrivent `sender == null ? UUID.fromString("unknown") : …`.
`UUID.fromString("unknown")` lève `IllegalArgumentException: Invalid UUID string: unknown` — ce n'est
pas une `CommandSyntaxException`, donc Brigadier ne la traduit pas : la commande échoue avec l'erreur
générique du serveur. Le port nomme la règle (`Refusal::NotAnEntity`) au lieu de reproduire un
plantage, et **seulement** là où Java plante : `walk` sur un citoyen **avec** métier, et `walk stop`.
`walk` sur un citoyen **sans** métier passe par `moveTo` (`:106`), qui ne lit pas l'uuid : la console
y est donc autorisée, et un test le tient.

**Où le régler :** `src/citizens/` pour l'AI ; le plantage, lui, ne se « corrige » pas — c'est un
défaut de Java que le port refuse de copier.

---

## 7. Le contenu du `SyncPathMessage`

`CommandCitizenTrack.java:70-71` envoie, quand le suivi s'arrête, un message dont les **six** ensembles
sont vides :

```java
new SyncPathMessage(new HashSet<>(), new HashSet<>(), new HashSet<>(), new HashSet<>(), new HashSet<>(), new HashSet<>())
```

Le port dit l'action (`Effect::UntrackCitizen`) et non sa sérialisation : la forme du message
appartient à `src/network`.

**Où le régler :** `src/network/` (messages client).

---

## 8. Les silences de Java, que le port garde — et un qu'il ne garde pas

Deux commandes répondent **1 sans rien dire**, et le port fait pareil (c'est testé) :

| Cas | Ligne |
| --- | --- |
| `trackPath` depuis une source sans entité | `CommandCitizenTrack.java:42-46` |
| `trackPathType` depuis une source de niveau 4 sans entité | `CommandTrackType.java:25-28` |
| `walk` dans une autre dimension | `CommandCitizenTriggerWalkTo.java:72` |
| `walk` réussi (aucun message dans tous les cas) | `:110` |

Le seul endroit où le port **ajoute** une phrase est la précondition d'officier
(`IMCColonyOfficerCommand.java:30-34` renvoie `false` sans message) : elle devient
`Refusal::NotAPlayer` / `Refusal::NotManager` et une ligne. C'est la décision que
`commands/citizen_admin/RAPPORT_AUDIT.md` (K1) a déjà prise pour le même interface ; ce module s'y
aligne au lieu d'inventer une seconde convention.

---

## 9. L'indice de nœud de `modify`

`CommandCitizenModify.java:84` lit le nom du champ dans l'arbre analysé :

```java
final String type = context.getNodes().get(5).getNode().getName();
```

Le chemin est `minecolonies → citizens → modify → colonyID → citizenID → saturation → opération →
valeur`, donc l'indice 5 est **`saturation`** et l'opération est à 6. Le port n'a pas d'arbre de nœuds :
il porte le littéral dans `Command::Modify` et passe `FIELD` à `reply::modify_success`. Un test
(`the_modify_line_names_the_field_not_the_operation`) fige la conséquence visible.

**Où le régler :** nulle part, sauf si le champ est renommé — auquel cas `FIELD` et sa ligne Java
changent ensemble.

---

## 10. Aucune de ces commandes n'est enregistrée

`wiring.rs:75-83` n'enregistre que les usages de `/colony` (`commands::usages()`), et
`wiring.rs:85-99` ne route que `commands::run`. Rien n'enregistre `/minecolonies citizens …` :

- les onze chaînes à donner à `Command::new` sont `commands_citizen::usages()` (dix commandes plus
  `citizens walk stop`) ;
- l'appelant d'un `run_mod_command` doit router `words[0] == "citizens"` vers
  `commands_citizen::run(&session, actor, config, &words[1..])`, avec un `Session` qui porte les sept
  réponses du monde (§3, §4, §6, et les quatre du voisin : flotte, dimension, joueurs en ligne,
  fiches).

**Où le régler :** `src/wiring.rs` (hors de mon dossier).
