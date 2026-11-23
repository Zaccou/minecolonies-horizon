# Audit de fidélité — `src/manager` contre le Java de MineColonies

Portée : `src/manager/{mod,claims,index,proximity,lifecycle,persist}.rs` (2 673 lignes avant
l'audit, 2 814 après), comparés à `core/colony/ColonyManager.java` (875 l.),
`api/colony/IColonyManager.java` (456), `api/colony/IColonyTagCapability.java` (407),
`core/colony/IColonyManagerCapability.java` (220), `core/colony/ColonyList.java` (284),
`core/util/ChunkDataHelper.java` (476), `core/colony/managers/ColonyPackageManager.java` (323),
`core/colony/Colony.java` (1 995), `core/colony/permissions/Permissions.java` (1 091),
`core/util/BackUpHelper.java`, `api/util/BlockPosUtil.java`, `api/util/ColonyUtils.java`,
`api/util/constant/{NbtTagConstants,ColonyManagerConstants,ColonyConstants,Constants,ServerConfiguration}.java`,
`core/commands/colonycommands/{CommandSetDeletable,CommandSetAbandoned,CommandDeleteColony,CommandColonyPrintStats}.java`,
`core/network/messages/server/{CreateColonyMessage,GetColonyInfoMessage}.java`,
`core/event/{EventHandler,ClientEventHandler}.java`,
`core/placementhandlers/main/SurvivalHandler.java`.

Je n'ai **rien porté de neuf** : chaque changement corrige une règle que Java écrit et que le port
écrivait autrement, ou une citation qui ne disait pas ce qu'elle prétendait. Ce que Java fait et que le
port n'a pas du tout est dans `MANQUANT.md`, jamais simulé dans le code.

---

## 0. Point de départ

Il n'y avait **ni `src/manager/RAPPORT.md` ni `src/manager/RAPPORT_AUDIT.md`** : ce fichier est le
premier. La liste de travail vient donc de deux endroits, comme la méthode le prévoit :

1. **`src/manager/MANQUANT.md`** (171 lignes avant l'audit, 218 après ; 8 entrées + 5 divergences
   assumées), dont chaque affirmation nomme un fichier Java et une ligne ;
2. **les doc-comments `//!` et `///`** des six fichiers du module, qui sont une citation Java par
   paragraphe.

Ce point de départ est lui-même un résultat. Sur les 8 entrées de `MANQUANT.md`, **une était fausse**
(§1, la prémisse du module — voir §2 ci-dessous), trois étaient exactes mais mal citées (§1 :
`:295-310` pour la sauvegarde du chunk et `ColonyUtils:170-175` ; §2 : `:36-56`), et **une affirmait
comme « exact » ce qui ne l'est pas** (§6, `next_id`). Et dans le code, sept citations pointaient des
lignes qui **n'existent pas** dans le fichier cité : `IColonyManagerCapability.java` fait 220 lignes et
était cité jusqu'à `:330`.

---

## 1. Méthode

Pour chaque règle : lire la citation, **ouvrir le Java à cette ligne**, lire la méthode entière,
re-dériver la règle, puis relire le Rust. Une citation n'est jamais crue sur parole, y compris quand
elle vient d'un document de ce dépôt.

Les citations ne sont pas vérifiées à l'œil. Un script jetable (`/tmp/audit/check_manager.py`) extrait
toutes les formes `Fichier.java:12` / `Fichier.java:12-34` des six `.rs` et de `MANQUANT.md` (ce
rapport est exclu : il cite les fausses références pour mémoire), résout chaque nom de fichier dans
l'arbre Java (index de tous les `*.java`), lit la plage citée et rend sa première ligne non vide :

```
118 citations, 0 suspect
```

Les références **nues** (`:123`) — qui reprennent le fichier Java nommé avant — sont ambiguës par
construction (un en-tête de module nomme deux fichiers et enchaîne des `:ligne` du second) : le script
ne peut pas les attribuer de façon fiable, je les ai donc vérifiées **une par une en contexte**, en
ouvrant la ligne Java correspondante. C'est de là que viennent la plupart des corrections du §4.

Une remarque de méthode qui compte pour la suite : **le décalage est systématique, pas aléatoire.**
`IColonyManagerCapability.java` est cité à `+110` lignes près partout (`:177-260` pour une classe qui
va de 125 à 219, `:279-284` pour un fichier de 220 lignes), et `IColonyTagCapability.java` à `+3`
(`:331-360` pour `writeNBT`, qui est à `:359-368`). Un agent qui a lu une *autre* version du fichier
laisse ce genre de trace ; toute citation de ces deux fichiers était donc à refaire.

---

## 2. La prémisse du module était fausse — et c'est le résultat le plus important

`mod.rs` (prémisse 1) et `MANQUANT.md` §1 affirmaient :

> « Le handle de chunk du SDK ne porte que des lectures […] et le NBT d'un chunk n'est exposé nulle
> part. Un mod wasm ne peut rien y accrocher. »

**C'est faux.** Vérifié dans le SDK livré (`port-minecolonies/.horizon/sdk/api/crates/`) :

- `Holder::Chunk([i32; 2])` est un porteur d'attachement de première classe
  (`horizon-mod-runtime/src/attachments.rs:142`, à côté de `Entity`, `BlockEntity`, `Level`) ;
- `AttachmentHolder::Chunk(ChunkRef)` en garde la portée de monde
  (`horizon-mod-vocab/src/entity/attachment_holder.rs:23`) ;
- une valeur **sauvegardée** est écrite dans les données du chunk sous `horizon:attachments`
  (`horizon/docs/modding/src/concepts/attachments.md`, *Holders and persistence* : « A saved value is
  stored under `horizon:attachments` »), donc elle voyage avec le chunk **exactement comme la
  capacité de Java**.

La sortie que `MANQUANT.md` §1 réclamait comme impossible (« une capacité de données par chunk dans le
SDK ») **existe déjà**. Conséquence : `ClaimBook` + la clé `chunkClaims` ne sont pas une contrainte
subie, c'est un **choix** du port (garder le module en données pures, testable sans `Host`), et ce choix
coûte une désynchronisation avec le chunk que le module présentait comme inévitable.

**Ce que j'ai corrigé, et ce que je n'ai pas fait.** J'ai réécrit la prémisse dans `mod.rs` et l'entrée
§1 de `MANQUANT.md` pour dire la mesure et le compromis. Je **n'ai pas** réécrit le stockage : passer à
un `AttachmentType<ChunkClaims>` sur `Holder::Chunk` demande un `Host` dans les hooks de `crate::lib`
(hors de mon dossier), une dizaine d'appels à l'hôte et la lecture au chargement du chunk. C'est une
décision d'orchestrateur, pas une correction d'audit — elle est chiffrée en §1 de `MANQUANT.md`.

Si `ClaimBook` reste, il reste pour la bonne raison (« données pures ») et plus pour la mauvaise
(« le SDK ne peut pas »).

---

## 3. Corrections de règle (comportement)

### 3.1 `Manager::closest` répondait là où Java ne répond plus

`index.rs`, `Manager::closest`. Java, `ColonyManager.getClosestColony` :

```java
483:  final LevelChunk chunk = w.getChunkAt(pos);
484:  final int owningColony = ColonyUtils.getOwningColony(chunk);
485:  if (owningColony != NO_COLONY_ID)
486:  {
487:      return getColonyByWorld(owningColony, w);   // ← peut être null, et c'est la réponse
488:  }
```

Un chunk **avec** owner ne scanne jamais, même quand la colonie n'existe plus : Java répond `null` et
s'arrête. Le port faisait `if let Ok(colony) = self.record_at(..) { return … }` puis **tombait dans le
scan de distance**, donc il répondait la colonie vivante la plus proche pour un chunk dont l'owner était
mort — l'inverse de ce que son propre doc-comment annonçait (« the owning colony of the chunk wins
outright »). C'est la classe « une doc qui dit l'inverse du champ qu'elle décrit ».

Corrigé en testant l'**existence du claim** et non la résolution du record :

```rust
if self.claims.owner(dimension, Rules::chunk(at)).is_some() {
    return self.record_at(dimension, at).ok().map(ColonyAt::of);
}
Colonies::closest(&self.records, dimension, at)
```

Effet de bord vérifié, et il est correct : `Proximity::may_settle` saute le contrôle de distance sur un
chunk à owner mort (Java aussi, `closest == null`) et refuse ensuite sur `GroundClaimed`, ce qui est la
même issue que Java par `canClaimChunksInRange` (`:200-203`).

### 3.2 Le compteur d'absence ne suivait pas la garde de Java

`lifecycle.rs`, `Attendance::update`. Java, `ColonyPackageManager.updateAwayTime` :

```java
144:  if (importantColonyPlayers.isEmpty())
145:  {
146:      if (ticksPassed >= TICKS_HOUR)
147:      {
148:          ticksPassed = 0;
149:          lastContactInHours++;
150:          colony.markDirty();
151:      }
152:      ticksPassed += UPDATE_STATE_INTERVAL;
153:  }
154:  else if (lastContactInHours != 0)      // ← la garde
155:  {
156:      lastContactInHours = 0;
157:      ticksPassed = 0;
158:      colony.markDirty();
159:  }
```

Le port traitait la branche « quelqu'un regarde » comme inconditionnelle : il remettait `ticks` à zéro
et répondait « ça a changé » même quand aucun heure n'avait encore été comptée. Java, dans ce cas, **ne
fait rien du tout** — et surtout ne remet pas `ticksPassed` à zéro, donc la part d'heure déjà passée
seule est conservée. Deux conséquences réelles :

- le port perdait jusqu'à 71 999 ticks d'absence à chaque visite (l'heure tombait à la 721ᵉ mise à jour
  après la visite au lieu de continuer le décompte) ;
- `update_away_time` / `tick_all` annonçaient un changement à sauvegarder là où Java ne salit rien.

Corrigé en gardant la garde, et le doc-comment dit maintenant ce que fait Java au lieu de dire « reset
outright ». Le quirk de la 721ᵉ mise à jour, lui, est **conservé** : il est vrai, et le test existant le
prouve.

### 3.3 L'ordre de lecture d'un compound de gestionnaire

`persist.rs`, `read`. Java, `IColonyManagerCapability.Storage.readNBT` :

```java
166:  if (!compound.contains(TAG_COLONIES))
167:  {
168:      BackUpHelper.loadManagerBackup();
169:      return;
170:  }
172:  if (overworld && !compound.contains(TAG_COLONY_MANAGER))
173:  {
174:      BackUpHelper.loadManagerBackup();     // ← pas de `return`
175:  }
```

Le port testait la partie gestionnaire **avant** la liste des colonies, donc un compound vide (les deux
manquantes) répondait `NoManagerPart` — il nommait le refus qui n'était pas la cause. Les deux tests
sont maintenant dans l'ordre de Java, et un test le prouve.

**Divergence assumée, et nommée** (elle ne pouvait pas être corrigée sans un fichier de sauvegarde) :
Java, sans partie gestionnaire, **garde les colonies** ; le port refuse tout le compound et les perd. Le
doc-comment de `LoadRefusal::NoManagerPart` le dit maintenant explicitement au lieu d'affirmer que Java
« abandonne la sauvegarde » (ce qui est faux), et c'est la divergence n° 5 de `MANQUANT.md`.

### 3.4 Un compteur faux dans un message de test

`index.rs`, test `a_deletion_unclaims_the_ground_and_answers_what_it_takes_down` : le message disait
« the 8-chunk box plus the far chunk » pour 82 chunks. Le rayon de fondation 4 est une boîte **9×9 =
81** chunks (ce que le test d'à côté prouve déjà : `radius 4 is a 9x9 box`), et la boîte de
libération est 17×17 = 289 chunks dont seuls les 82 revendiqués reviennent. Message corrigé.

---

## 4. Corrections de citation

Chaque ligne dit : où (Rust) → ce que la ligne Java citée contenait **vraiment** → ce qu'elle est
devenue. `IColonyTagCapability.java` = `ITC`, `IColonyManagerCapability.java` = `IMC`.

| # | Rust | Citation avant | Ce que la ligne disait vraiment | Corrigée en |
| ---: | --- | --- | --- | --- |
| 1 | `claims.rs` en-tête | ITC `:111-125` | `class Impl implements IColonyTagCapability` | `:115-125` |
| 2 | `claims.rs` en-tête | ITC `:128-144` | ligne vide (la méthode finit à 143) | `:128-143` |
| 3 | `claims.rs` en-tête | ITC `:146-168` | ligne vide | `:146-167` |
| 4 | `claims.rs` en-tête | ITC `:185-218` | ligne vide | `:185-217` |
| 5 | `claims.rs` en-tête | ITC `:220-283` | ligne vide | `:220-282` |
| 6 | `claims.rs` en-tête | ITC `:285-290` | `@Override` de la méthode suivante | `:285-289` |
| 7 | `claims.rs` en-tête | ITC `:170-174` | `@Override` | `:170-173` |
| 8 | `claims.rs` en-tête | ITC `Storage.writeNBT` `:331-360` | `}` puis `class Storage` : **la méthode est à 359** | `:359-368` |
| 9 | `claims.rs` en-tête | ITC `:295-310` pour « save with the chunk / applied on load » | `getOwningColony` + `getStaticClaimColonies` | `:359-368`, `:370-378`, `:312-327` |
| 10 | `claims.rs` champs | ITC `:114` / `:120` | le **doc-comment** du champ, pas le champ | `:115` / `:125` |
| 11 | `claims.rs` champs | ITC `:155` (« picks the lowest id ») | `}` de fermeture | `:158` (le `iterator().next()` des claims statiques) |
| 12 | `claims.rs` champs | ITC `:262-281` | 281 est la fin de méthode | `:259-277` |
| 13 | `claims.rs` `OwnerMoved` | ITC `:239-283` | mélange branche vide + scan | `:248-268` |
| 14 | `claims.rs` `OwnerCleared` | ITC `:227-236` | `chunk.setUnsaved(true)` | `:239-246` |
| 15 | `claims.rs` `remove_building_claim` | ITC `:237`, `:277` | `if (claimingBuildings.isEmpty())` est à 237 mais la garde est 235 ; `:277` est `}` | `:235`, `:270`, `:274-277` |
| 16 | `claims.rs` `owner()` | `ColonyUtils.java:170-175` | `getAllClaimingBuildings` | `ColonyUtils.java:157-161` |
| 17 | `claims.rs` `restore_building_claim` | ITC `:312-327` | `readFromNBT` (qui *appelle* `readClaims`) | `:334-351`, appelé `:322` |
| 18 | `claims.rs` `set_static_claims` | ITC `:320-323` | dans `readFromNBT` | `:323-326` (la réparation) |
| 19 | `claims.rs` `remove_static_claim` | ITC `:150-167` | fin de méthode | `:150-163` |
| 20 | `claims.rs` `add_static_claim` | ITC `:134-141` | `}` du `return` sur colonie nulle | `:137-141` |
| 21 | `claims.rs` test | **`ColonyManager.java:134-141`** | mauvais **fichier** : c'est `addColony` de la capacité | `ITC:137-141` |
| 22 | `claims.rs` test | ITC `:277` | `colonyIt.remove()` est à **276** | `:276` |
| 23 | `index.rs` en-tête | `ColonyUtils.java:170-175` | `getAllClaimingBuildings` | `:157-161` |
| 24 | `index.rs` `claim_static_chunk` | ITC `:134-141` | `}` | `:137-141` |
| 25 | `index.rs` `claim_building` | ITC `:185-218` | ligne vide | `:185-217` |
| 26 | `index.rs` `release_building` | ITC `:220-283` | ligne vide | `:220-282` |
| 27 | `index.rs` `remove()` | IMC `:88-91` | `return colonies.create(w, pos);` | `:91-95` (`deleteColony`) |
| 28 | `index.rs` `tick_all` | `ColonyPackageManager.java:143` | `{` | `:144` |
| 29 | `index.rs` `IdTaken` | `ColonyList.java:85-95` **un seul site** | `create` refuse aussi | `+ :51-55` |
| 30 | `index.rs` `set_auto_deletable` | « `/colony setdeletable` (`CommandSetDeletable`) » sans ligne | la commande s'écrit `setDeleteable` et le fichier est marqué `TODO: Unused` | `:32`, `:16` |
| 31 | `lifecycle.rs` `update` | `ColonyPackageManager.java:152-158` « reset outright » | `else if (lastContactInHours != 0)` : **garde** | `:154-159` |
| 32 | `lifecycle.rs` `update` | `:145-151` / `:143-151` | lignes décalées de 1 | `:146-152` / `:144-153` |
| 33 | `lifecycle.rs` `tombstone` | `colony/mod.rs:41-44` | déclarations `pub mod` | `colonie.rs:468-487` |
| 34 | `persist.rs` en-tête | IMC `:177-260` | fichier de 220 lignes | `:128-218` |
| 35 | `persist.rs` en-tête | `ColonyManagerConstants.java:10-12` | `:11` pour `TAG_DISTANCE = "dist"` | `:11` |
| 36 | `persist.rs` en-tête | ITC `:331-360` | `class Storage` | `:359-368` |
| 37 | `persist.rs` en-tête | IMC `:279-284` | n'existent pas | `:166-170` |
| 38 | `persist.rs` en-tête | IMC `:293-299` | n'existent pas | `:179-187` |
| 39 | `persist.rs` en-tête | `ColonyManagerConstants.java:25-37` | `:16-26` = `colonies.dat` + backup, `:41-46` = `colony<id>.dat[.deleted]` | `:16-26` / `:41-46` |
| 40 | `persist.rs` `KEY_MANAGER` | IMC `:188-193` | `readNBT` | `:148-153` (`if (overworld)`) |
| 41 | `persist.rs` `KEY_OWNER` | ITC `:335-350` | `readClaims` | `:362`, `:389`, `:402` |
| 42 | `persist.rs` `KEY_STATIC` | ITC `:336` | `final int id = compound.getInt(TAG_ID);` | `:363` (écrit) / `:318` (lu) |
| 43 | `persist.rs` `KEY_BUILDING_CLAIMS` | ITC `:337` | `getList(TAG_BUILDINGS, …)` — **une autre clé** | `:364` / `:322` |
| 44 | `persist.rs` `KEY_BUILDINGS` | ITC `:343-350` | branche `else` de `readClaims` | `:403` / `:337` |
| 45 | `persist.rs` `KEY_BUILDING` | ITC `:345` | `newList.add(pos);` | `:403`, lu `:339` |
| 46 | `persist.rs` `LoadRefusal` | IMC `:271-292` | n'existent pas | `:166-170`, `:172-175` |
| 47 | `persist.rs` `Skipped` | IMC `:293-299` | n'existent pas | `:179-187` |
| 48 | `persist.rs` `Duplicate` (×2) | IMC `:302-330` | n'existent pas | `:190-207` |
| 49 | `persist.rs` `read()` | IMC `:184` | `colonies.get(id)` | `:128` (le paramètre `overworld`) |
| 50 | `persist.rs` `claim_entry` | ITC `:331-360` | `class Storage` | `:359-368` |
| 51 | `persist.rs` `claims_from` (×2) | ITC `:320-325` | dans `readFromNBT` | `:323-326` |
| 52 | `persist.rs` `position()` | `BlockPosUtil.java:190-226` | couvre `read`/`readOrNull`/`writeToListNBT`, **pas** `write` (88) | `:88-96` (écrit) / `:190-197` (lu) |
| 53 | `persist.rs` `KEY_COLONIES` | IMC `:186` | `for (final Tag tag : …)` | `:146` |
| 54 | `proximity.rs` `Reach` | `BlockPosUtil.chunkDistanceSquared` `:487-492` | `distManhattan` : la vraie est à **1237** | `:1237-1242` |
| 55 | `proximity.rs` en-tête | `ChunkDataHelper.java:218-262` | la méthode va jusqu'à 269 | `:218-269` |
| 56 | `mod.rs` `NO_COLONY_ID` | `ColonyManagerConstants.java:64-67` | commentaire du constructeur privé | `:56` |
| 57 | `mod.rs` owner | ITC `:292-297` | `@NotNull @Override` de la méthode suivante | `:291-295` |
| 58 | `MANQUANT.md` §1 | ITC `:295-310`, `ColonyUtils:170-175` | idem #9 et #16 | `:359-368`/`:370-378`/`:312-327`, `:157-161` |
| 59 | `MANQUANT.md` §2 | `ColonyPackageManager.java:36-56` | `@NotNull` + `updateSubscribers` | `:33-45` (les deux champs) |
| 60 | `MANQUANT.md` §3 | `CommandSetAbandoned.java:35-56` | `}` de `onExecute` | `:25-45`, l'appel `:36` |
| 61 | `MANQUANT.md` §4 | `ColonyManagerConstants.java:25-37` | voir #39 | `:16-26` / `:41-46` |
| 62 | `MANQUANT.md` §4 | `block_entities.rs:107-120` | le doc de `merge_data` | `:116-120` |
| 63 | `MANQUANT.md` §5 | `ColonyManagerConstants.java:10-12` | `:11` | `:11` |
| 64 | `MANQUANT.md` §5 | « personne ne relit `dist` » | vrai, mais à préciser : `TileEntityColonySign.java:114` lit `TAG_DISTANCE` de **NbtTagConstants** (`"distance"`), une autre clé | nuance ajoutée |
| 65 | `MANQUANT.md` §6 | `ColonyManager.java:856-868`, « `next_id` **exact** » | la méthode est 855-868 ; `next_id` n'est pas exact (voir §7) | `:855-868`, « exact » retiré |
| 66 | `MANQUANT.md` §7 | `host/levels.rs:186` | chemin complet exigé ailleurs dans le fichier | chemin complet + file d'attente Java ajoutée |
| 67 | `MANQUANT.md` divergences | ITC `:239-283`, `:155`, `:159`, `:240` | voir #13 et #11 | `:235-278`, `:154`, `:158`, `:245`, `:250` |

---

## 5. Tests ajoutés

Aucun test existant supprimé ni désactivé ; aucun attendu réécrit pour faire passer. **Deux tests
ajoutés** et **deux renforcés** (plus un message de test faux corrigé), tous avec les lignes Java en
commentaire.

| Test | Ce qu'il fixe | Java |
| --- | --- | --- |
| `index.rs::a_chunk_whose_colony_is_gone_names_the_stale_owner` (**renforcé**) | une colonie vivante à 400 blocs ne répond **pas** pour un chunk à owner mort | `ColonyManager.java:484-488` |
| `index.rs::releasing_a_building_drops_the_claim_of_a_colony_the_store_does_not_hold` (nouveau) | un claim d'une colonie absente du store est jeté, là où Java le garde | `IColonyTagCapability.java:254-257` |
| `lifecycle.rs::a_watcher_forgets_a_counted_hour_but_keeps_a_partial_one` (nouveau) | une visite sans heure comptée ne touche à rien, `ticksPassed` compris | `ColonyPackageManager.java:154` |
| `persist.rs::the_overworld_needs_the_manager_part_and_another_level_does_not` (**renforcé**) | l'ordre des deux refus est celui de Java ; la divergence est nommée dans le message | `IColonyManagerCapability.java:166`, `:172-175` |
| `index.rs::a_deletion_unclaims_the_ground_and_answers_what_it_takes_down` (message corrigé) | 81 chunks de boîte + 1 hors boîte = 82 | `ChunkDataHelper.java:135-139` |

Le test **existant** `seventy_two_thousand_ticks_are_an_hour_and_java_counts_it_one_update_late` reste
vert après la correction de §3.2 (le quirk de la 721ᵉ mise à jour n'a pas bougé), et
`an_update_says_whether_the_saved_hour_count_changed` aussi : j'ai vérifié les deux séquences à la
main, tick par tick, avant d'écrire la garde.

**La commande que j'aurais lancée** (je ne l'ai pas lancée : l'orchestrateur compile, et deux
compilations simultanées ont déjà gelé l'hôte deux fois) :

```sh
ssh deb '/home/zaccou/bin/port-check manager'
# équivalent direct, tests de ce module seulement :
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 manager:: --lib'
```

Contrôles que j'ai pu faire sans compilateur : équilibre des délimiteurs et des littéraux des six
fichiers (script Python, 0 erreur), et vérification que `Attendance::update` n'est appelé **hors du
module** que par `wire_tick/gate.rs:64`, où sa valeur de retour est ignorée — la correction de §3.2 ne
peut donc pas casser un appelant.

---

## 6. Les quatre classes de défauts déjà payées : où elles étaient

1. **Un compteur faux.** Deux occurrences. `index.rs` annonçait « the 8-chunk box » pour 81 chunks
   (§3.4). `lifecycle.rs` répondait « le compteur a changé » là où Java ne salit rien (§3.2) — un
   compteur de changement faux, pas un nombre faux. Et `MANQUANT.md` §6 affirmait que `next_id` est
   « exact » : c'est faux (§7).
2. **Un refus qui ne cite qu'un de ses DEUX sites.** `LookupRefusal::IdTaken` ne citait que
   `ColonyList.add:85-95` ; `ColonyList.create:51-55` refuse la collision avec son propre message
   (corrigé). Le même défaut, plus grave, sur un refus entier : `LoadRefusal::NoManagerPart` décrivait
   un « moment où Java abandonne la sauvegarde » qui n'existe pas (§3.3).
3. **Une doc qui dit l'inverse du champ qu'elle décrit.** `Manager::closest` annonçait « the owning
   colony wins outright » en scannant par-dessus un owner mort (§3.1) ; `Attendance::update` annonçait
   « reset outright » pour une branche gardée par `lastContactInHours != 0` (§3.2) ; `LoadRefusal`
   annonçait « trois moments où Java abandonne » pour deux (§3.3).
4. **Un argument renommé qui masque la sémantique réelle.** **Aucune occurrence trouvée.** Les deux
   renommages du module (`isFarEnoughFromColonies` → `may_settle`, `importantColonyPlayers.isEmpty()` →
   `watched`) donnent leur nom Java dans le doc-comment, et le seul piège de nom — `Reach::
   TooFarFromCentre.distance`, qui porte une distance **au carré** — est dit dans le doc du champ. Je
   le signale plutôt que d'inventer un défaut pour remplir la case.

---

## 7. Vérifié exact, et laissé tel quel

Pour que l'audit soit lisible dans les deux sens : ces citations ont été ouvertes et sont **justes**
(rien à corriger).

`ColonyManager.java` : `:105` (setOwner), `:140-220` (deleteColony), `:142-145` (id inconnu →
silence), `:159`/`:161-165`/`:168-189`/`:174-177`/`:200-214`/`:209-213` (l'ordre d'une suppression),
`:233-242`, `:244-260`, `:263-286` + `:275` (le repli de `getBuilding`), `:289-302`, `:311-324`,
`:313` (le `Math.max`), `:353-365` + `:358` (le `>=`), `:481-507` + `:484-488`/`:490-505`/`:495`/`:498`,
`:547-564`, `:566-571`, `:586-610`, `:593`, `:656-662`, `:669`/`:696`, `:837-841`, `:855-868`.

`IColonyTagCapability.java` : `:110-125`, `:128-143`, `:137-141`, `:170-173`, `:185-217`, `:197-205`,
`:220-282`, `:222-225`, `:231-233`, `:235`, `:237-247`, `:241`/`:245`/`:265`, `:248-278`, `:254-257`,
`:270`, `:274-277`, `:285-289`, `:291-295`, `:312-327`, `:318`, `:322`, `:323-326`, `:334-351`,
`:337`, `:339`, `:359-368`, `:362`, `:363`, `:364`, `:370-378`, `:389`, `:402`, `:403`.

`ChunkDataHelper.java` : `:135-139`, `:138` (le `range * 2`), `:152-162`, `:174-207`, `:195-199`,
`:200-203`, `:218-269`, `:236-237` (le `>> 4`), `:241-243`, `:248-255`, `:299-306`, `:321-348`,
`:341-347`, `:368-373`, `:384-387`, `:432-437`, `:457-462`.

`ColonyList.java` : `:51-55`, `:63-71`, `:85-113`, `:85-95`, `:148-162`, `:259-273` (l'itérateur
ascendant, qui est bien ce qui fait gagner le plus petit id à distance égale).

`Colony.java` : `:725-745`, `:740-744`, `:828`, `:993`, `:996`, `:1361-1364`, `:1860-1874`.
`ColonyPackageManager.java` : `:141-160`, `:144-153`, `:154-159`.
`ColonyUtils.java` : `:157-161`. `BlockPosUtil.java` : `:453-481`, `:88-96`, `:190-197`, `:1237-1242`.
`ServerConfiguration.java` : `:164-166` (20 / 8 / 4, les défauts que `Proximity::DEFAULT` et
`Rules::DEFAULT` portent). `NbtTagConstants.java` : `:30`, `:41`, `:42`, `:225`.
`ColonyManagerConstants.java` : `:11`, `:16-26`, `:41-46`, `:56`. `Constants.java` : `:33`, `:55`.
`ColonyConstants.java` : `:56`. `Permissions.java` : `:518-526`. `BackUpHelper.java` : `:357-372`.
`CommandDeleteColony.java` : `:160-173`. `CommandColonyPrintStats.java` : `:63`.
`CommandSetDeletable.java` : `:16`, `:32`. `CommandSetAbandoned.java` : `:25-45`, `:36`.
`CreateColonyMessage.java` : `:115` (le `getClosestColony` d'avant fondation), `:165`.
`SurvivalHandler.java:115`. `ClientEventHandler.java:198`, `:454`. `EventHandler.java:830`.
`GetColonyInfoMessage.java:93`.

Trois affirmations de `MANQUANT.md` que j'ai vérifiées **et** confirmées : `getColoniesAbandonedSince`
n'a aucun appelant dans l'arbre (`grep` : la déclaration d'interface et l'implémentation, rien d'autre) ;
`canBeAutoDeleted` n'est lu que par `/colony printstats` (`CommandColonyPrintStats.java:63`) ; `dist`
est écrit et **jamais relu** (`TileEntityColonySign.java:114` lit un `TAG_DISTANCE` homonyme venu de
`NbtTagConstants`, qui vaut `"distance"`).

---

## 8. Ce que je n'ai pas pu vérifier, et ce que je n'ai pas corrigé

1. **Je n'ai pas compilé** (consigne, et l'hôte a déjà gelé deux fois sur deux builds simultanés). Les
   cinq tests touchés sont donc **écrits mais non exécutés**. La commande est au §5. Si un test rougit,
   il se tranche contre le Java aux lignes citées, pas en réécrivant l'attendu.
2. **`next_id` n'est pas exact, et ce n'est pas mon fichier.** `founding::Registry::next_id` répond
   `freed.first().unwrap_or(top + 1)`. Java (`ColonyList.getNextColonyID:63-71`) tire
   `nullIndices.remove(0)`, et `ColonyList.add:102-107` **amorce** `nullIndices` avec les ids libres
   *sous* l'id ajouté, en ordre décroissant. Charger une sauvegarde où seule la colonie 7 existe donne
   `nullIndices = [6,5,…,1]` → Java rend **6**, le port rend **8**. Les deux règles ne coïncident que
   si la liste des libres ne vient que de suppressions. Signalé dans `MANQUANT.md` §6 pour l'agent de
   `founding` ; je n'ai pas touché `src/founding/`.
3. **`Storage.readNBT` de Java exige `id`** (`:374` : `contains(TAG_ID)`) et **ignore** un compound qui
   ne l'a pas ; `persist::claims_from` lit les claims statiques et de bâtiment même sans `id`. Le port
   est donc plus tolérant qu'un serveur Java sur une entrée éditée à la main. Je ne l'ai pas changé :
   le format du port écrit toujours `id`, et refuser une entrée sans owner casserait un
   `LookupRefusal::StaleOwner` légitime. À trancher si un jour le port relit des fichiers Java.
4. **La file d'attente de revendication de Java n'est pas portée.** Java met en file une revendication
   sur un chunk non chargé (`ChunkLoadStorage`, `:368-373`) et l'applique au chargement
   (`applyToCap`, `:384-387`), y compris **avant** de refuser une fondation (`:195-199`). Le port
   applique immédiatement, ce qui est plus simple et sans perte de son point de vue, mais un
   `canClaimChunksInRange` du port ne voit pas de demande en attente puisqu'il n'y en a jamais. Ajouté à
   `MANQUANT.md` §7.
5. **L'avertissement `ChunkPos.ZERO` de `addBuildingClaim`** (`:187-194`, un `Log.warn` quand un
   bâtiment revendique le chunk 0 sans colonie proche) n'est pas porté : c'est de la journalisation, pas
   une règle, et le module n'a pas de logger. Non porté silencieusement, donc dit ici.
6. **Les appelants du module n'ont pas été audités.** J'ai vérifié quels modules importent
   `crate::manager` (`wire_tick/gate.rs`, `wire_founding/world.rs`, `hook_placed`, `manager_08`) et que
   la correction de §3.2 ne change rien pour `wire_tick/gate.rs`, mais la fidélité de ces appelants
   appartient à leurs propres audits. En particulier `wire_founding/world.rs:143` appelle
   `persist::write` : le raccordement lecture/écriture annoncé manquant dans `MANQUANT.md` §4 est donc
   partiellement fait ailleurs, et je ne sais pas s'il est complet.
7. **Le passage aux attachements de chunk (§2) n'est pas fait**, volontairement : c'est une réécriture
   du stockage, chiffrée et proposée, pas glissée dans un audit.
8. **`Proximity::max_colony_size` en `u32`** alors que Java lit un `int` de config et que le `0` signifie
   « pas de plafond » : la valeur est correcte, mais une config négative serait refusée par le type au
   lieu de tomber dans le `!= 0` de Java (`ChunkDataHelper.java:248`). Aucun chemin du port ne charge
   cette config aujourd'hui, donc rien à corriger ; noté.

---

## 9. Ce que l'audit a changé, en une ligne

Une prémisse fausse du module démontée et réécrite (le SDK **sait** attacher des données à un chunk),
2 règles alignées sur Java (un owner mort ne fait plus scanner `closest`, une visite ne jette plus la
part d'heure déjà comptée), 1 ordre de lecture remis dans l'ordre de Java, 67 corrections de citation
dont un mauvais **fichier** (`ColonyManager.java` pour `IColonyTagCapability.java`), 2
divergences nommées au lieu d'être cachées (`LoadRefusal::NoManagerPart`, le claim d'une colonie
disparue), 2 tests ajoutés et 2 renforcés, 4 entrées de `MANQUANT.md` corrigées et 3 ajouts (la
prémisse, `next_id`, la file de revendication).
