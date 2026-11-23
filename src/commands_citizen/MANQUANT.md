# Ce que `src/commands_citizen/` ne peut pas faire — et où le faire

Dix manques, chacun avec la ligne Java qui le prouve, ce que le port fait à la place, et le module
qui devrait le combler. Rien ici n'est un `unwrap` déguisé : chaque manque est un refus nommé ou un
effet que l'appelant doit exécuter.

---

## 1. `Sheet` ne porte pas l'uuid de l'entité

`PathfindingUtils.trackingMap` (`PathfindingUtils.java:51`) est un `Map<UUID, UUID>` :
**joueur → entité**, et `CommandCitizenTrack.java:66-76` compare `entityCitizen.getUUID()`.

`citizen_admin::target::Sheet` (`src/commands/citizen_admin/target.rs:234-259`) porte la position,
la vie, la position de sommeil, le métier et la nourriture — **pas d'uuid**. Le port keye donc le
suivi par `(colonie, citoyen)` (`Session::tracked`, `Effect::TrackCitizen`) :

```rust
pub fn tracked(&self, player: u128) -> Option<(i32, i32)>
```

Conséquences, dites franchement :

- un suivi **survit** à un rechargement d'entité, là où celui de Java s'arrête en silence (l'uuid
  change, la comparaison échoue) ;
- un type d'entité qui n'est pas un citoyen (le `/mc trackPath` d'entité, `CommandEntityTrack.java:53`)
  ne peut pas être suivi par ce module.

**Où le régler :** `src/commands/citizen_admin/target.rs` (dossier d'un autre agent), en ajoutant
`uuid: Option<u128>` à `Loaded`. Quand ce champ existera, `Effect::TrackCitizen` pourra porter
l'uuid et le module n'aura qu'à changer une ligne.

---

## 2. `Actor` ne distingue pas la console d'un bloc de commande

`CommandCitizenModify.java:107-119` teste **trois** sources :

| Source | Java (`:107-119`) | Port |
| --- | --- | --- |
| `MinecraftServer` (console, RCON) | autorisée | `actor.player == None` → autorisée |
| joueur en créatif | autorisée | `Session::is_creative` |
| **bloc de commande** | refusée (`COMMAND_REQUIRES_CREATIVE`) | **autorisée** — `player == None` |

`Actor` (`src/commands/rules.rs:35-44`) n'a que `player: Option<u128>` et `op: bool` : un bloc de
commande et la console sont le même `Actor`. Le port est donc **plus permissif que Java** sur une
source que personne n'utilise pour cette commande, et le documente plutôt que d'inventer un champ.

**Où le régler :** `src/commands/rules.rs`, en ajoutant une sorte de source (`Console` / `CommandBlock`
/ `Player`) à `Actor`. Aucun des six autres modules de commandes n'aurait à changer son ordre.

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
