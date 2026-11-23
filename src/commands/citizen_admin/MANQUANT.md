# MANQUANT — ce que l'administration des citoyens réclame et que le port n'a pas

Écrit à la main pour ce dossier, comme `src/wire_commands/MANQUANT.md`. Chaque entrée dit **ce qui
manque, d'où ça vient, ce que ça coûte**, et la sortie quand elle existe.

---

## 1. Il n'y a pas de table des **classes** d'entités — `kill animals` et `kill monster` sont la réponse de l'hôte

**Ce qui manque.** `CommandKillAnimal` sélectionne par **classe** :
`getEntities(EntityTypeTest.forClass(Animal.class), e -> true)` (`CommandKillAnimal.java:25`), et
`CommandKillMonster` par `Monster.class` (`:25`). Le port n'a aucun registre de types d'entités, donc
aucune hiérarchie : il sait comparer deux chaînes, pas dire qu'une vache est un `Animal`.

**Ce que fait le module.** `animals::Filter::selects(&str)` rend `Some(true/false)` pour les quatre
filtres à **type exact** (`chicken`, `cow`, `pig`, `sheep` — `EntityType.X`, `CommandKillCow.java:24`)
et **`None`** pour `animals` et `monster`, en portant le nom de la classe Java
(`Selection::Class { java: "net.minecraft.world.entity.animal.Animal" }`). Aucune appartenance n'est
inventée : c'est l'hôte qui balaie le niveau et qui applique la classe.

**La sortie.** Une capacité « types d'entités » (identifiant → classes) ou, plus simple, un
`Registrar` qui déclare la classe d'un type au chargement. Alors `Selection::Class` deviendrait une
comparaison de données comme les autres et `selects` ne rendrait plus `None`.

---

## 2. `kill raider` n'est pas porté — il ferme un événement de colonie

**Ce qui manque.** `CommandKillRaider` fait trois choses, pas deux : `mob.die(console)` (`:33`),
`mob.remove(DISCARDED)` (`:34`), **et** `mob.getColony().getEventManager().getEventByID(...)` puis
`event.setStatus(EventStatus.DONE)` (`:36-41`). Le port n'a ni `IColonyEvent` ni `EventManager` : la
notion d'événement de colonie (raid, siège) n'est portée nulle part.

**Ce que fait le module.** Les six autres filtres, qui ne font que compter et retirer
(`CommandKillAnimal`, `Chicken`, `Cow`, `Monster`, `Pig`, `Sheep`). `animals::Filter::from_word("raider")`
rend `None`, et un test le tient (`the_six_filters_are_the_words_java_registers`).

**Ce que ça coûte.** `/minecolonies kill raider` reste une commande inconnue : un raid en cours ne
peut pas être clos par commande.

**La sortie.** Le module d'événements de colonie (statuts `EventStatus`, manager d'événements). Le
filtre est déjà écrit ; il ne manquerait que l'effet « clore l'événement ».

---

## 3. `getCivilian` ne nomme ni la colonie ni l'id — le port ajoute une ligne, et pourquoi

**Ce qui manque.** Rien du côté du SDK : c'est un choix de fidélité à trancher.
`CommandCitizenInfo.java:47`, `CommandCitizenKill.java:49`, `CommandCitizenTeleport.java:42` et
`CommandCitizenReload.java:36` répondent tous `COMMAND_CITIZEN_NOT_FOUND`
(« Wrong citizen ID, no citizen found. ») — une phrase qui **ne dit pas** quel id, ni dans quelle
colonie, a été cherché.

**Ce que fait le module.** Il garde la phrase de Java **mot pour mot** en première ligne, puis ajoute
une ligne à lui, `citizen.command.no_such_citizen` (« Colony %s has no citizen %s. »). Le refus
`Refusal::UnknownCitizen { colony, id }` porte les deux nombres, donc un journal les a même sans lire
le texte.

**La sortie.** Aucune : c'est une décision, pas un manque. Si l'orchestrateur préfère la fidélité
stricte, la deuxième ligne est une seule entrée de `port_key` à retirer, et un test à ajuster.

---

## 4. La ligne « Job: » imprime la **clé de traduction**, pas le nom du métier — bug de Java, reproduit

**Ce qui manque.** Rien : c'est Java qui est en tort, et le port le reproduit pour rester la source
de vérité.

`CommandCitizenInfo.java:107-108` passe `getWorkBuilding().getFirstModuleOccurance(WorkerBuildingModule.class)
.getJobEntry().getTranslationKey()` à `Component.translatable(...)`. `getTranslationKey()` rend la
**chaîne** `"com.minecolonies.job.<path>"` (`JobEntry.java:129-135`), et un argument `String` d'un
composant traduisible est inséré **tel quel** : le joueur lit donc `Job: com.minecolonies.job.builder`,
jamais « Builder ». L'argument aurait dû être un `Component.translatable(clé)`.

**Ce que fait le module.** `reply::info` écrit `job.translation_key()`
(`crate::jobs::job::Job::translation_key`, qui construit exactement `com.minecolonies.job.<path>`), et
un test le tient (`info_prints_javas_lines_in_javas_order`). Corriger la ligne ici serait **diverger**
de Java sans le dire.

**La sortie.** Un rapport de bug en amont (`CommandCitizenInfo`), puis la même correction des deux
côtés. Tant que Java n'est pas corrigé, le port doit rester laid.

---

## 5. Une liste d'aliments vide fait **planter** la commande `info` en Java

**Ce qui manque.** Rien : encore un comportement de Java, reproduit à l'identique.

`CommandCitizenInfo.java:131-139` concatène `"<nom>, "` pour chaque aliment puis fait
`lastEaten.substring(0, lastEaten.length() - 2)`. Avec une liste **vide**, `length()` vaut 0 et
`substring(0, -2)` lève `StringIndexOutOfBoundsException`, attrapée par le `catch (Throwable)` de
`IMCCommand.checkPreConditionAndExecute` (`:73-78`) : la commande rend **0** et la ligne aliment n'est
**jamais** envoyée — les lignes précédentes, elles, le sont déjà.

**Ce que fait le module.** `reply::info` n'émet la ligne `citizen.command.citizeninfo.food` que si
`last_eaten` n'est pas vide. Un test le tient (`the_food_line_is_printed_only_when_the_list_is_not_empty`),
et un autre vérifie que la liste pleine produit la phrase exacte.

---

## 6. Aucune de ces commandes n'est enregistrée : ce que le câblage doit encore fournir

**Ce qui manque.** `lib.rs` déclare les cinq hooks actuels mais **aucun** `register_commands` /
`run_mod_command` pour ces quinze usages. Le module est pur données : `run` prend des mots et rend une
réponse, et `Effect` nomme ce que l'hôte doit faire.

**Ce que le câblage doit fournir, effet par effet.**

| `Effect` | Ce que l'hôte doit appeler |
| --- | --- |
| `KillCitizen` | `die(damageSources().source(DamageSourceKeys.CONSOLE))` (`CommandCitizenKill.java:67`), **après** l'envoi des trois lignes (`:61-65`) ; le retrait du roster, la tombe et le deuil sont déjà `crate::entity::death` |
| `TeleportCitizen` | `moveTo(x, y, z, getViewYRot(1F), getViewXRot(1F))` — la rotation de l'entité, pas un angle par défaut — puis `getNavigation().stop()` (`CommandCitizenTeleport.java:60-61`) |
| `SpawnCitizen` | `spawnOrCreateCivilian(null, world, [], true)` (`CommandCitizenSpawnNew.java:34`), puis le nom rendu à `reply::spawn` |
| `ReloadCitizen` | `citizenData.updateEntityIfNecessary()` (`CommandCitizenReload.java:40`) |
| `Backup` | `lastBackupTime = 0; backupColonyData()` (`CommandBackup.java:22-23`), le booléen rendu à `reply::backup` |
| `KillEntities` | le balayage du niveau avec la classe ou le type du filtre, puis le compte rendu à `animals::killed` |

**Et trois faits que le `Session` attend de l'hôte** : la dimension de la source
(`CommandCitizenTeleport.java:58`), la liste des joueurs **en ligne**
(`PlayerList.getPlayer`, `CommandGetRanks.java:70`), et un `target::Sheet` par citoyen.

**Ce que ça coûte.** Aucun de ces quinze usages n'existe en jeu : le module est vérifié par ses tests,
pas par une commande tapée.

---

## 7. `Sheet.activity` ne peut être rempli par personne : il n'y a pas d'IA de citoyen

**Ce qui manque.** La ligne `COMMAND_CITIZEN_INFO_ACTIVITY` prend trois chaînes qui viennent de l'IA :
`getCitizenAI().getHistory()`, `getColonyJob().getNameTagDescription()`,
`getWorkAI().getStateAI().getHistory()` (`CommandCitizenInfo.java:113-118`). Le port n'a **aucune** IA
de citoyen (`src/jobs/mod.rs`, en-tête : « the AI, deliberately »), donc aucun appelant ne peut
remplir `target::Activity`.

**Ce que fait le module.** Il porte la structure et la ligne, et `Loaded::activity` vaut `None` par
défaut — ce qui est exactement la branche de Java quand l'entité est absente (`:110`). Un citoyen
porté par ce crate n'affichera donc jamais la ligne d'activité, et ce n'est pas un mensonge : c'est
« pas d'IA », pas « rien à faire ».

**La sortie.** Le tick par entité (`[[native.loop]]` `entity_tick_pre`) et l'IA de métier. Alors
`Sheet::activity` aurait une source.

---

## 8. `citizens modify`, `track`, `trackType`, `triggerWalkTo` : hors du socle, et pourquoi

Les quatre voisines du dossier ne sont **pas** portées, chacune pour une raison nommée :

- **`modify`** (`CommandCitizenModify.java:33-137`) : trois verrous d'un coup.
  (a) sa grammaire est cinq littéraux imbriqués (`saturation`, `=`, `+`, `-`) et une valeur `double`
  (`:57-72`) ; (b) il exige d'être la **console ou en créatif** (`:107-119`), et `Actor` ne porte pas
  le mode de jeu ; (c) il écrit la **saturation**, qui est sur `crate::entity::data::Citizen` et non
  sur `crate::colony::Citizen` — le roster de la colonie ne la tient pas. Le porter demanderait de
  faire entrer la fiche `entity` dans le chemin de commande : un détour, pas une ligne.
- **`track`** (`CommandCitizenTrack.java`) et **`trackType`** (`CommandTrackType.java`) : ils
  manipulent le suivi de l'entité par le client et un état **statique** partagé
  (`CommandTrackType.TRACKING_TYPE`) ; aucune règle de données, pas d'hôte.
- **`triggerWalkTo`** (`CommandCitizenTriggerWalkTo.java`) : il pose une destination à l'IA du
  citoyen (`getCitizenJobHandler().setWakeUp`/`getWorkAI`), donc dépend de l'IA qui n'existe pas (voir
  §7).

---

## 9. Le drapeau de diffusion (`sendSuccess(..., true)`) n'a pas d'équivalent

**Ce qui manque.** Java passe `true` à `sendSuccess` pour les lignes de `list`, `ranks`, `kill`,
`backup`, `help` et `spawn` (diffusion aux opérateurs), et `false` pour celles de `info`
(`CommandCitizenInfo.java:51` contre `CommandCitizenList.java:79`). Le vocabulaire de la réponse d'un
mod ne connaît pas ce drapeau : `CommandResult.feedback` est « success and failure messages received
by the **source** » (`.horizon/sdk/api/crates/horizon-mod-vocab/src/command/mod.rs:203-208`), point.

**Ce que fait le module.** `Answer.lines` est la réponse au demandeur ; le drapeau n'est pas porté.
Ce n'est pas une perte de règle : c'est une perte de **portée d'affichage**, et le câblage pourra la
rendre quand le hook saura à qui parler.

**La sortie.** Un champ sur la réponse, ou un paramètre du hook `run_mod_command` qui dit si le
serveur diffuse.
