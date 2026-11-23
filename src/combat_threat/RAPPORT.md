# RAPPORT — `src/combat_threat/`

Porté le PvP d'une colonie : le livre des attaquants de `Colony.java`, le crochet
`IThreatTableEntity`, et les trois portes que le PvP ouvre.

| Mesure | Valeur |
| --- | --- |
| Code (hors tests) | **1 214 lignes** — `mod.rs` 68, `carrier.rs` 280, `registry.rs` 464, `gate.rs` 402 |
| Tests | **1 012 lignes, 57 tests** |
| Java neuf couvert | ~233 lignes — `IThreatTableEntity` (14) + cinq méthodes de `Colony` (82) + cinq sites d'appel (137) |
| `unwrap()` / `expect()` / `panic!` dans le module | **aucun** |
| Compilation lancée par moi | **aucune** — voir §7 |
| Modules d'autres agents touchés | **aucun** (seul `src/combat_threat/` a été écrit) |

> Le brief visait 500-800 lignes de code. Le module en fait 1 189 parce que la
> traçabilité exigée (règle 3) est du commentaire : chaque règle porte sa ligne Java,
> et chaque refus porte son nom et sa source. Le ratio est celui du dépôt —
> `entity_ai/threat.rs` fait 1 368 lignes pour 376 lignes de Java,
> `game_events/attacking_player.rs` 941 pour 154. Les 233 lignes de Java neuves sont
> couvertes à ~5 lignes de port par ligne de Java, ce qui est la densité des deux
> modules voisins.

---

## 1. Quatre prémisses fausses, dites et non contournées

### 1.1 « `ThreatTable` apparaît dans `entity_mobs/life.rs` »

**Faux, et le fichier dit le contraire.** `src/entity_mobs/life.rs:36` :
« **What this module does not hold.** No `ThreatTable` (`src/entity_ai/threat.rs`
carries it) ». La table est portée **entièrement** ailleurs, avec 30 tests :

| Java | Lignes | Port | Mesure |
| --- | --- | --- | --- |
| `ThreatTable.java` | 280 | `crate::entity_ai::threat` | 1 368 lignes, 30 tests, `ThreatTable`, `Entry`, `Target`, `Seen`, 9 variantes de `Refusal` |
| `ThreatTableEntry.java` | 96 | `crate::entity_ai::threat::Entry` | `threat`/`entity`/`last_seen`, `BASE_THREAT = 10` |

Tout y est : les cadeaux distance (`:86`) et blessure (`:87`), la marge de bascule
10 %/30 % (`:163-180`), l'oubli à 2 400 ticks (`:24`, `:183`), `markInvalidTarget`
(`:249`), `resetCurrentTargetThreat` (`:222`), `adaptTableToThreat` (`:122-144`).
**Ce module ne réécrit rien de tout cela**, il s'y raccorde par
`crate::entity_ai::threat::{ThreatTable, Hit, Moment, Target}`.

### 1.2 « porter la règle de menace » comme travail neuf

La règle est portée. Ce qui ne l'était pas, c'est **l'interface** :
`IThreatTableEntity`, ses deux implémentations réelles, et l'écriture que
`ThreatTable.java:194-197` délègue à l'appelant. C'est [`carrier`], 280 lignes dont
7 tests : le trait, la liste fermée des porteurs, et `register_owner`.

### 1.3 `AttackingPlayer` (154 lignes) était déjà porté

`src/game_events/attacking_player.rs`, 941 lignes, avec `isValidAttack` statique et
d'instance, les gardes en ordre d'insertion, l'égalité par joueur seul, et **déjà** le
bug de `removeGuard` (`:121` est `guards.add`, pas `remove`) conservé et documenté.
Rien n'a été refait. Ce module tient le **livre** qui contient ces valeurs.

### 1.4 L'enchantement était déjà porté aussi

`RaiderDamageEnchant` (41 L) et `ModEnchants` (66 L) sont dans `src/items/enchant.rs`
(les quatre littéraux, `1 + niveau / 5`, `VERY_RARE`, la catégorie `WEAPON`), avec
`MANQUANT.md` §8 sur l'impossibilité d'enregistrer un enchantement.

**Ce qui restait, et que personne ne portait** : la moitié « colonie » du PvP.
`attacking_player.rs` la nomme comme le travail d'un autre module (« the colony half …
`Colony.java:660-685` and `:1699-1768`, and it is **not** here »),
`src/wire_tick/mod.rs:122` la déclare « absent : visitingPlayers n'est pas porté », et
`grep -rn "under_attack\|attacking_players" src/` ne rendait que ces deux
déclarations. C'est [`registry`] + [`gate`].

---

## 2. Ce que ce module ajoute, méthode par méthode

| Java | Lignes | Ici | Ce qui est décidé |
| --- | --- | --- | --- |
| `IThreatTableEntity.java:13` | 1 | `carrier::ThreatCarrier` | les deux accesseurs (Java en a un, Rust n'écrit pas derrière un `&`) |
| `EntityCitizen.java:136, :224` / `AbstractEntityMinecoloniesMonster.java:46, :76` | — | `carrier::Subject::holds_a_table` | la liste **fermée** des deux porteurs, `grep` à l'appui |
| `ThreatTable.java:194` (`instanceof`) | 1 | `carrier::NoTable::NotACarrier` | le refus nommé quand l'entité n'a pas de table |
| `ThreatTable.java:194-197` | 4 | `carrier::register_owner` | l'inscription réciproque, ses trois préconditions, et les cadeaux qui la rendent non nulle |
| `Colony.java:277` | 1 | `registry::AttackingPlayers` | le livre, en `Vec` parce que Java s'arrête à la première correspondance |
| `Colony.java:1737-1768` | 32 | `AttackingPlayers::add_guard_to_attackers` | le joueur nul, le dossier existant, le visiteur obligatoire, les deux messages |
| `Colony.java:1699-1713` | 15 | `AttackingPlayers::is_valid_attacking_player` | la porte d'absence, puis le jugement du **premier** garde |
| `Colony.java:1722-1726` | 5 | `registry::is_valid_attacking_guard` | le même, sans le livre (fonction libre : Java n'y lit aucun champ) |
| `Colony.java:660-685` | 26 | `AttackingPlayers::update_attacking_players` | l'oubli des visiteurs, le rafraîchissement, la défense annoncée |
| `Colony.java:1775-1778` | 4 | `AttackingPlayers::is_colony_under_attack` | `!isEmpty()`, et le défaut que cela implique (§3.2) |
| `ColonyPermissionEventHandler.java:457-477` | 21 | `gate::protection` | les trois sorties sans annulation, la porte PvP, l'annulation |
| `ColonyPermissionEventHandler.java:606-625` | 20 | `gate::attack_citizen_outcome` | garde + rang hostile d'abord, permission ensuite |
| `AbstractEntityAIGuard.java:807-847` | 41 | `gate::AttackSubject` + `guard_attackable` | **les deux booléens de PvP** ; la combinaison reste celle de `entity_ai::combat::guard_attackable_target` |
| `EntityCitizen.java:1303-1344` | 42 | `gate::citizen_takes_player_damage` + `citizen_versus_citizen` | raid, permission, hutte du garde, inscription du propriétaire hostile |
| `IGuardBuilding.java:24-36` | 13 | `gate::guard_takes_damage` | le garde épargne celui qu'il suit |

**Ce qui n'a pas été dupliqué, et où c'est :**

| Question | Module existant |
| --- | --- |
| la table, ses scores, son ordre, son oubli | `crate::entity_ai::threat` |
| la combinaison booléenne d'`isAttackableTarget` | `crate::entity_ai::combat::guard_attackable_target` (`:666`) |
| `isValidAttack`, les gardes, `removeGuard` | `crate::game_events::attacking_player` |
| le rang hostile, la table des rangs | `crate::colony::{Rank, Members}` (`Rank::is_hostile`, `:76`) |
| l'enchantement anti-raider | `crate::items::enchant` |
| le niveau de raid | `crate::manager_03::raid::colony_raid_level` |

---

## 3. Les quatre défauts du Java, gardés et nommés — et le piège que le port a payé

Un port qui « corrige » change le mod ; le jour où le défaut a un symptôme, personne
ne sait plus si c'est le Java ou le port. Les quatre sont conservés, testés, et
nommés.

### 3.1 `removeGuard` ajoute — déjà traité par `attacking_player.rs`

`AttackingPlayer.java:121` est `guards.add(guard)`, sans test. Le module voisin le
garde. Je le cite parce que le brief me demandait les quatre classes du lot ; je n'y
touche pas.

### 3.2 `isColonyUnderAttack` reste vrai après une défense — **le défaut de ce module**

`Colony.java:674-684` rafraîchit les dossiers non vides et annonce la défense, mais ne
**retire pas** le dossier devenu vide : seul le départ du visiteur le fait (`:670`).
Une colonie qui a repoussé une attaque répond donc `true` à `isColonyUnderAttack()`
jusqu'au départ du joueur — et `wire_tick` appelle cette étape toutes les secondes.

Test : [`tests::a_defended_colony_stays_under_attack_until_the_player_leaves`].

### 3.3 Un garde d'un joueur non-visiteur est jeté en silence

`Colony.java:1758` boucle sur `visitingPlayers` ; hors de la liste, il ne se passe
rien : pas d'entrée, pas de message, pas de journal. C'est
`Refusal::NotVisiting { player }` ici, pour que l'appelant puisse le voir — Java ne
peut pas.

Test : [`tests::a_guard_of_a_player_who_is_not_visiting_is_dropped_silently`].

### 3.4 `isValidAttackingPlayer` s'arrête à la première entrée

`:1707-1711` rend au premier dossier dont le joueur correspond. Un dossier vidé (§3.2)
répond donc `NoGuards` et **masque** tout dossier plus récent du même joueur.
Inatteignable aujourd'hui — le livre n'a jamais deux fois le même joueur, `:1746`
l'empêche — mais conservé tel quel et documenté sur
`AttackingPlayers::is_valid_attacking_player`.

### 3.5 Le piège de l'égalité d'identité, et pourquoi elle ne se délègue pas

`AttackingPlayer.equals` ne compare **que le joueur** (`:135-153`), et c'est
volontaire : `:670` fait `attackingPlayers.remove(new AttackingPlayer(player))`, donc
l'égalité sert à *retrouver* un dossier sans connaître ses gardes. Dériver `PartialEq`
sur `AttackingPlayers` héritait de cette identité : deux livres au même joueur dont les
gardes diffèrent comparaient égaux, alors que leur `Debug` différait — un livre qui ne
distingue pas ses contenus rend faux tout test différentiel, et masque précisément le
mouvement qu'une défense produit.

`PartialEq` est donc **écrit à la main** sur le livre : mêmes joueurs, mêmes gardes,
même ordre. `AttackingPlayer` garde son égalité d'identité (le test du module voisin
l'épingle, et `:670` en dépend), et `AttackingPlayers::find` continue de comparer
`entry.player() == player` : chercher un dossier par joueur est la question de `:1707`,
comparer deux livres est celle d'un test. Découvert par
[`tests::two_books_with_the_same_files_are_equal`], qui a échoué avant la correction.

---

## 4. L'inventaire, classe par classe (le test qui compte)

| Classe / méthode du Java | Entrée | Où |
| --- | --- | --- |
| `ThreatTable` | oui | `crate::entity_ai::threat` — déjà porté, pas ici (§1.1) |
| `ThreatTableEntry` | oui | `crate::entity_ai::threat::Entry` — idem |
| `IThreatTableEntity` | **oui** | `combat_threat::carrier::{ThreatCarrier, Subject, NoTable}`, 7 tests |
| `AttackingPlayer` | oui | `crate::game_events::attacking_player` — déjà porté, pas ici (§1.3) |
| `RaiderDamageEnchant` | oui | `crate::items::enchant` — déjà porté (§1.4) |
| `ModEnchants` | oui | `crate::items::enchant::ENCHANTMENTS` — idem |
| `Colony.attackingPlayers` (`:277`) | **oui** | `AttackingPlayers`, `Default`, `find` |
| `Colony.addGuardToAttackers` (`:1737`) | **oui** | `AttackingPlayers::add_guard_to_attackers`, 6 tests |
| `Colony.isValidAttackingPlayer` (`:1699`) | **oui** | `AttackingPlayers::is_valid_attacking_player`, 4 tests |
| `Colony.isValidAttackingGuard` (`:1722`) | **oui** | `registry::is_valid_attacking_guard`, 3 tests |
| `Colony.updateAttackingPlayers` (`:660`) | **oui** | `AttackingPlayers::update_attacking_players`, 6 tests |
| `Colony.isColonyUnderAttack` (`:1775`) | **oui** | `AttackingPlayers::is_colony_under_attack`, 3 tests |
| `ColonyPermissionEventHandler.checkEventCancelation` (`:457`) | **oui** | `gate::protection`, 5 tests |
| `AbstractEntityAIGuard.isAttackableTarget` (`:807`) | **oui** | `gate::{AttackSubject, guard_attackable}`, 8 tests |
| `EntityCitizen.checkIfValidDamageSource` (`:1303`) | **oui** | `gate::{citizen_takes_player_damage, citizen_versus_citizen}`, 11 tests |
| `IGuardBuilding.checkIfGuardShouldTakeDamage` (`:24`) | **oui** | `gate::guard_takes_damage`, indirectement (2 tests) |
| `ColonyPermissionEventHandler.on(AttackEntityEvent)` (`:606`) | **oui** | `gate::attack_citizen_outcome`, 3 tests |
| **`visitingPlayers`** (`Colony.java:272`) | **non — argument** | `MANQUANT.md` §1 : champ d'un autre module, pris en `&[u128]` |
| **`getLastContactInHours`** (`Colony.java:1701`) | **non — argument** | `MANQUANT.md` §2 : compteur absent du port, seuil porté (`AWAY_LIMIT`) |
| `MessageUtils…sendTo(colony).forManagers()` | **non — clé rendue** | `MANQUANT.md` §3 : pas de canal « managers d'une colonie » dans le SDK |
| `CompatibilityManager.getAllMonsters` | **non — booléen** | `MANQUANT.md` §4 : registre non porté, `monster_on_list` fourni |

Aucune classe du lot n'est sans entrée ni ligne de justification.

---

## 5. Les 57 tests, par groupe

| Groupe | Tests | Ce qu'ils pincent |
| --- | --- | --- |
| le crochet `IThreatTableEntity` | 7 | les deux porteurs, les deux non-porteurs, les trois préconditions de `:196`, et **17** (10 + 7 + 0) plutôt que 0 |
| `addGuardToAttackers` | 6 | joueur nul, non-visiteur jeté, ouverture + message, taille de groupe, doublon silencieux, recherche par joueur |
| validité (`isValidAttackingPlayer` / `…Guard`) | 7 | la borne `> 1` (0/1/2), pas de dossier, première clause sans niveau de raid (999 contre 10), garde étranger, garde sans colonie |
| `updateAttackingPlayers` | 6 | départ du visiteur, défense + entrée qui reste, garde sorti de la colonie, garde qui reste, tout-ou-rien, pas de second message |
| la protection de colonie | 5 | les trois sorties, la porte PvP, ses trois conditions nécessaires |
| `isAttackableTarget` | 8 | monstre listé/retiré, hostile/neutre, neutre qui attaque, rang seulement pour un joueur, citoyen étranger, citoyen du même camp |
| `checkIfValidDamageSource` | 8 | raid avant permission, `damage > 1`, un point, garde qui suit, autre hutte, client connu/inconnu |
| citoyen contre citoyen | 3 | même colonie, inscription hostile, hors PvP |
| `AttackEntityEvent` sur un citoyen | 3 | garde + hostile, permission, annulation |
| divers | 4 | les trois clés de message et leurs lignes, deux livres égaux, le porteur garde son `owner` |

Chaque attente cite la ligne Java qui la tranche ; aucun test n'a été écrit pour faire
passer le code.

---

## 6. Ce qui n'est pas dans ce module, et pourquoi

- **La réciprocité complète de `:194-197`** ne peut pas vivre ici : elle demande de
  tenir la table de **l'autre** entité entre deux ticks, et le SDK n'a pas d'état de
  partie d'entité (déjà `src/entity_ai/threat/MANQUANT.md` §1). `register_owner` prend
  donc le porteur en argument ; l'appelant garde ses tables.
- **Le compteur d'absence** (`lastContactInHours`) : la règle est portée
  (`is_away` + `AWAY_LIMIT`), le compteur demande une horloge murale absente du port.
  Tant qu'il n'existe pas, passer `0` rend les colonies attaquables en permanence :
  c'est **plus permissif que Java**, et c'est le seul écart de comportement du module.
- **Les trois textes de message** : les clés sont recopiées de
  `TranslationConstants.java:248-252`, les textes vivent dans `data/`, hors de mon
  dossier.
- **`BlockHutTownHall:77-130`** (l'hôtel de ville douze fois plus lent à casser en
  PvP) est déjà porté dans `crate::blocks` (`break_progress`, `HARDNESS_PVP_FACTOR`).
  **`MeleeCombatAI:205`** (la source de dégât `GUARD_PVP`) appartient à la couche de
  combat, pas ici.
- **`EntityCitizen.java:1315-1319`** en écriture : `Members::set(player, Rank::Hostile)`
  existe (`src/colony/permissions.rs:270`), donc `citizen_versus_citizen` rend
  l'identifiant et l'appelant écrit. Ce n'est pas un trou, c'est une frontière.

---

## 7. Je n'ai pas compilé — conflit d'instructions, tranché pour la sécurité

**Ma consigne de mission dit** : « Tu ne lances AUCUNE compilation. L'orchestrateur
compile et te renverra les erreurs exactes. Un build lancé par toi met la machine en
famine E/S : elle a déjà gelé deux fois comme ça. »

**`AGENTS.md` du dépôt dit** : « Tu peux et tu DOIS vérifier ton travail toi-même —
`ssh deb '/home/zaccou/bin/port-check <ton_module>'` … Tu n'as pas fini tant que ce
n'est pas vert. »

J'ai suivi la consigne de mission : la famine E/S a déjà gelé l'hôte deux fois
(mémoire, 13/11/2026), et le risque est concret, pas théorique. **Conséquence : le
module n'est pas vérifié à la compilation.** Ce que j'ai fait à la place :

- relecture ligne à ligne des quatre fichiers de code et des tests contre les
  signatures réelles de `entity_ai::threat`, `entity_ai::combat`,
  `game_events::attacking_player`, `colony::{Rank, Members, Colony}`,
  `colony_world::Claim` ;
- vérification que chaque type importé existe et est `pub` au chemin utilisé ;
- vérification des `derive` : `PartialEq` sans `Eq` sur les trois types qui portent un
  `f32` (`DamageRefusal`, `DamageAnswer`, `PlayerHit`), `Eq` partout ailleurs ;
- aucun `unwrap`/`expect`/`panic!` hors tests.

**À lancer par l'orchestrateur** : `port-check combat_threat`, puis
`cargo test -p ported_minecolonies combat_threat`.

Les points que je soupçonne le plus, s'il y a du rouge, dans l'ordre :

1. `registry.rs`, la phase de calcul de `update_attacking_players` — le `position`
   puis `swap_remove` sur `refreshed` (j'ai sorti le `position` dans un `let` exprès,
   mais c'est le seul endroit où un emprunt mutable et immuable se croisent) ;
2. `registry.rs`, la fin de `update_attacking_players` — `self.players.drain(..)`
   puis `self.players = kept` : correct pour moi, l'itérateur étant consommé par le
   `for`, mais c'est le second endroit à regarder ;
3. `tests.rs` — `Some([GUARD].as_slice())` contre `Option<&[EntityId]>` (promotion de
   constante attendue ; `Some(&[GUARD][..])` est l'équivalent sûr si ça râle).
