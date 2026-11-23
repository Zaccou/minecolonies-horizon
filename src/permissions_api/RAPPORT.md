# Les permissions de colonie : la décision, pas la table

Module : `src/permissions_api`. Mesure du 23/11/2026, contrôle `module-check` en fin de fichier (§8).

## 1. Ce qui était demandé, et ce qui est vrai

La consigne : « porte la table complète : chaque action et **qui** y a droit — propriétaire, officier,
membre, allié, hôte, inconnu. **Explosions** dit quelles explosions sont autorisées selon le réglage de la
colonie. » Et : `IPermissions` (191 lignes) et `Explosions` (9 lignes) n'ont aucune occurrence dans le port.

**Deux prémisses à corriger, tout de suite.**

1. **La table des rangs est déjà portée, et bien portée.** `src/colony/permissions.rs` (583 lignes) porte
   `Permissions.loadRanks` avec son `switch` **à fall-through** (`Permissions.java:173-219`), les 27 bits
   d'`Action` (`Action.java:9-43`), `Members::may`, `may_invite`, `may_expel` et la lecture NBT. La
   consigne demandait de la porter ; la porter une seconde fois aurait été le défaut. Ce module la
   **teste** (27 tests, un par action, `actions.rs`) et **s'appuie dessus** : `Rank::allows` est la seule
   lecture du masque dans tout le module.
2. **Six rôles n'existent pas.** Java a **cinq** rangs (`OldRank.java:6-13` : `OWNER, OFFICER, FRIEND,
   NEUTRAL, HOSTILE`), et un inconnu n'est pas un sixième rôle : `getRank(uuid)` rend `Neutral`
   (`Permissions.java:789-792`). « Propriétaire, officier, membre, allié, hôte, inconnu » se replie donc
   sur : propriétaire = `Owner`, officier = `Officer`, membre/allié = `Friend`, hôte/inconnu = `Neutral`,
   plus `Hostile`. C'est le mapping que les tests utilisent, pas une invention de rangs.

**Ce qui manquait vraiment**, mesuré : `IPermissions` n'a aucune occurrence, et surtout
`ColonyPermissionEventHandler.java` (**632 lignes**) — la classe qui décide, pour chaque événement du jeu,
si un geste est annulé — n'avait **aucune** occurrence non plus. C'est elle que ce module porte, plus les
trois clauses que `Members::may` ne peut pas exprimer (§3).

## 2. Les fichiers Java de la tranche

| Fichier | Lignes | État |
| --- | ---: | --- |
| `api/colony/permissions/IPermissions.java` | 191 | **ce module** (résolution) + `colony::permissions` (masque) |
| `api/colony/permissions/Explosions.java` | 9 | **ce module** (`explosions.rs`) |
| `api/colony/permissions/Action.java` | 64 | `colony::permissions::Action` (déjà) |
| `api/colony/permissions/Rank.java` | 177 | `colony::permissions::Rank` (déjà) |
| `api/colony/permissions/OldRank.java` | 13 | `colony::permissions::Rank` (déjà, mêmes ordinaux) |
| `api/colony/permissions/ColonyPlayer.java` | 61 | `colony::permissions::Members` (id → rang ; les noms manquent, `MANQUANT.md` §2) |
| `api/colony/permissions/PermissionEvent.java` | 158 | `job_views::buildings::PermissionEvent` (déjà) |
| `core/colony/permissions/Permissions.java` | 1 091 | `colony::permissions` (masque, NBT) + **ce module** (les 3 clauses, §3) |
| `core/colony/permissions/ColonyPermissionEventHandler.java` | 632 | **ce module** (`policy.rs`) |
| `core/colony/pvp/AttackingPlayer.java` | 154 | `game_events::attacking_player` (déjà) |

Total `api/colony/permissions/` : **673 lignes sur 7 fichiers** (`wc -l`, `package-info.java` absent).

## 3. Les trois clauses que `Members::may` ne peut pas dire

`colony::permissions.rs:96-103` le dit lui-même : `Rank::allows` est le masque et **rien d'autre**. Or
`hasPermission` a trois étages de plus, et ils décident ici :

| Clause | Java | Où |
| --- | --- | --- |
| `Neutral` n'a jamais `EDIT_PERMISSIONS` ni `TELEPORT_TO_COLONY`, quel que soit son masque | `Permissions.java:641-644` | `policy::Rules::may` |
| colonie **abandonnée** : tout sauf 5 actions est ouvert à tout le monde | `:60-82` (le drapeau), `:646-648` (la lecture) | `policy::abandoned_allows` |
| **bypass opérateur** : créatif + permission ≥ 2 → la table `OP_RANK` | `:124-147`, `:700-704` | `policy::op_allows`, `Config::bypass_level` |

Le bypass opérateur n'est **pas** « tout » : `OP_RANK` porte **21** des 27 actions et laisse de côté
`EDIT_PERMISSIONS`, `RECEIVE_MESSAGES`, `EXPLODE`, `HURT_CITIZEN`, `HURT_VISITOR` et `MAP_DEATHS`
(`Permissions.java:126-146`). Un test l'épingle (27 actions × la table).

## 4. Ce que `policy.rs` porte, branche par branche

`ColonyPermissionEventHandler` écoute quinze événements Forge. Le module garde la règle et jette le
`Event` : chaque fonction prend des **faits** et rend une `Decision` (`Allow(Allowance)` / `Deny(Denial)`),
pour qu'une permission refusée ne soit jamais un `false` nu.

| Événement | Java | Fonction |
| --- | --- | --- |
| `EntityPlaceEvent` | `:102-113`, `:125-149` | `Rules::place` |
| `BreakEvent`, hutte | `:222-256` | `Rules::break_hut` |
| `BreakEvent`, contrôleur de décoration | `:257-264` | `Rules::break_decoration` |
| `BreakEvent`, bloc ordinaire | `:265-268` | `Rules::break_block` |
| `ExplosionEvent.Detonate` | `:276-313` | `explosions::spares` |
| `ExplosionEvent.Start` | `:321-329` | `explosions::stops_explosion` |
| `PlayerInteractEvent` (bloc) | `:339-408` | `Rules::touch_block` |
| `PlayerInteractEvent.EntityInteract(Specifique)` | `:430-444`, `:491-499` | `Rules::touch_entity` |
| `ItemTossEvent` | `:509-515` | `Rules::toss_item` |
| `EntityItemPickupEvent` | `:525-530` | `Rules::pickup_item` |
| `FillBucketEvent` | `:540-552` | `Rules::fill_bucket` |
| `ArrowLooseEvent` | `:562-565` | `Rules::shoot_arrow` |
| `LivingHurtEvent` (citoyen → joueur) | `:576-586` | `policy::citizen_hurts_player` |
| `AttackEntityEvent` | `:596-631` | `Rules::attack` |
| `checkEventCancelation` (le passe-partout) | `:456-482` | `Rules::cancel` |

## 5. La trouvaille qui compte : deux sorties de refus, pas une

`ColonyPermissionEventHandler` refuse de deux façons, et **elles ne se valent pas** :

- `cancelEvent(...)` (`:161-207`) annule, point. Utilisé par le placement (`:111`), la hutte de l'hôtel de
  ville (`:238`), `OPEN_CONTAINER` (`:378`), `USE_SCAN_TOOL` (`:404`), `ACCESS_HUTS` (`:351`), l'attaque
  (`:622`, `:628`) et l'explosion (`:327`).
- `checkEventCancelation(...)` (`:456-482`) annule **sauf** si `pvp_mode` est actif et que la colonie
  reconnaît le joueur comme attaquant valide (`:471-474`). Utilisé par `BREAK_HUTS` (`:244`),
  `BREAK_BLOCKS` (`:267`), `RIGHTCLICK_BLOCK` (`:371`), `RIGHTCLICK_ENTITY` (`:384`, `:443`, `:498`),
  `TOSS_ITEM` (`:511`), `PICKUP_ITEM` (`:529`), `FILL_BUCKET` (`:551`), `SHOOT_ARROW` (`:564`).

Conséquence, et elle est plus fine qu'elle n'en a l'air. En guerre, un attaquant valide
**casse un bloc, casse une hutte, casse un contrôleur de décoration, jette un objet, ramasse,
remplit un seau, tire à l'arc et touche une entité** ; il **ne pose rien**, ne casse pas
l'hôtel de ville (`:238`), et **n'attaque ni citoyen ni animal** (`:622`, `:628`). Pour un
conteneur, la réponse dépend de son rang, parce que `:369-373` **sort de la méthode** après
l'appel :

- un rang qui **a** `RIGHTCLICK_BLOCK` (ami et au-dessus) arrive jusqu'à `OPEN_CONTAINER`,
  refusé par `cancelEvent` (`:378`) : le coffre reste fermé — et le scanner, lui, passe,
  parce que `USE_SCAN_TOOL` est un bit d'ami (`:194`) ;
- un rang qui ne l'a pas (`Neutral`, `Hostile`) voit `checkEventCancelation(RIGHTCLICK_BLOCK)`
  ne pas annuler **et le `return` de `:372` partir quand même** : `OPEN_CONTAINER`, l'entité
  du bloc, la potion et le scanner ne sont jamais testés. Un attaquant de rang `Neutral` en
  guerre **ouvre donc n'importe quel coffre de la colonie**.

C'est plus permissif que la table des rangs ne le laisse croire, c'est ce que le Java fait, et
c'est la seule chose de cette tranche qui m'a surpris. Le port le garde (`Rules::touch_block`
rend sur le bloc, comme Java) et le test
`a_stranger_in_war_slips_past_the_container_check_because_java_returns` l'épingle, `return` cité.

Une seconde asymétrie, plus discrète : la hutte de l'hôtel de ville est refusée **avant** la
permission (`:236-240`), donc même le propriétaire ne la casse pas — sauf en créatif ou avec un
`validTownHallBreak` (`BlockHutTownHall.java:150`), qui n'est mis à `true` que par le minage en
pvp (`:105`, `:122-127`). Hors pvp, `validTownHallBreak` est **toujours** vrai : la branche ne
peut donc refuser que dans le seul mode où casser l'hôtel de ville supprime la colonie
(`:252-255`).

## 6. `Explosions` : quatre valeurs, une inversion de sens

Le réglage s'appelle `turnOffExplosionsInColonies` (`ServerConfiguration.java:92`) et ses valeurs
s'appellent `DAMAGE_*` : elles disent **ce qui prend encore des dégâts dans la colonie**, pas ce qui est
protégé. Défaut : `DAMAGE_ENTITIES` (`:187`).

| Réglage | Blocs | Joueurs | Monstres | Llamas | Autres entités |
| --- | --- | --- | --- | --- | --- |
| `DAMAGE_NOTHING` | épargnés | **touchés** | épargnés | épargnés | épargnés |
| `DAMAGE_PLAYERS` | épargnés | touchés | touchés | épargnés | épargnés |
| `DAMAGE_ENTITIES` | épargnés | touchés | touchés | touchés | touchés |
| `DAMAGE_EVERYTHING` | touchés | touchés | touchés | touchés | touchés |

Deux choses que la lecture naïve rate, et que les tests épinglent :

1. **un joueur n'est jamais épargné**, pas même à `DAMAGE_NOTHING` : le filtre est
   `.filter(entity -> !(entity instanceof ServerPlayer))` (`:298`) et il s'applique aux deux branches
   d'entités ;
2. **la clause llama est morte** : `(!(entity instanceof Enemy) || (entity instanceof Llama))` (`:286`)
   — un `Llama` n'implémente pas `Enemy` (`net.minecraft.world.entity.animal.horse.Llama` descend
   d'`AbstractHorse`), donc la seconde moitié ne change jamais la première. Le port garde la clause et un
   test montre qu'elle ne décide rien.

`ExplosionEvent.Start` n'est annulé que si **les trois** sont vrais : protection active, réglage
`DAMAGE_NOTHING`, et origine **dans** la colonie (`:323-328`).

## 7. `IPermissions` : les 24 membres, un par un

Aucune occurrence dans le port au 23/11. Voici où chacun vit maintenant — la colonne « ailleurs » est une
citation, pas une réécriture.

| Membre | Ligne | Où |
| --- | ---: | --- |
| `OWNER_RANK_ID` … `HOSTILE_RANK_ID` | 22-26 | `colony::permissions::Rank::id` (0..4) |
| `hasPermission(Rank, Action)` | 28 | `Rank::allows` + `policy::Rules::may` (les 3 clauses) |
| `hasPermission(Player, Action)` | 84 | `policy::Rules::may` (créatif + niveau op) |
| `getPlayersByRank(Rank)` | 30 | `Members::iter` filtré — pas d'accesseur dédié, `MANQUANT.md` §3 |
| `getPlayersByRank(Set<Rank>)` | 32 | idem |
| `getRanks()` / `getRank(int)` | 38, 50 | `Rank::ALL`, `Rank::from_id` |
| `getRankOwner/Officer/Hostile/Neutral/Friend` | 54-76 | `Rank::from_id(0..4)` — cinq constantes, pas cinq méthodes |
| `addPlayer(String, Rank, Level)` | 86 | `Members::set` (pas de résolution nom → uuid, `MANQUANT.md` §2) |
| `addPlayer(UUID, String, Rank)` | 88 | `Members::set` |
| `addPlayer(GameProfile, Rank)` | 141 | `Members::set` |
| `getOwnerName()` | 90 | **absent** — pas de noms (`MANQUANT.md` §2) |
| `isColonyMember(Player)` | 99 | `Members::contains` |
| `alterPermission` / `canAlterPermission` | 110, 124 | `ui_window_15::permissions::can_alter` (déjà) |
| `setPermission(Rank, Action, bool)` | 173 | **absent** — le masque est calculé, pas stocké (`MANQUANT.md` §1) |
| `getOwnerEntry()` / `getOwner()` | 113, 131 | `Members::iter().find(rank == Owner)` |
| `setOwner(Player)` | 115 | **absent** (`MANQUANT.md` §4) |
| `setOwnerAbandoned()` | 128 | la règle est `policy::fully_abandoned`, l'uuid anonyme manque |
| `getPlayers()` | 137 | `Members::iter` |
| `setPlayerRank` | 139 | `Members::set` |
| `getRank(UUID)` / `getRank(Player)` | 147, 152 | `Members::rank_of` (inconnu → `Neutral`) |
| `restoreOwnerIfNull()` | 154 | **absent** — demande le cache de profils (`MANQUANT.md` §4) |
| `removePlayer(UUID)` | 175 | `Members::remove` |
| `addRank` / `removeRank` | 182, 188 | **absent** — cinq rangs, pas de rang personnalisé (`MANQUANT.md` §1) |
| `getFilteredPlayers(Predicate)` | 190 | `Members::iter` + le prédicat de l'appelant |

## 8. Les vérifications de rang déjà écrites ailleurs : équivalentes, ou plus strictes ?

La consigne supposait que `src/colony_modules` « porte déjà des vérifications de rang
dispersées ». **Mesuré : aucune.** `grep -rn "Rank\|Action::\|permission" src/colony_modules/`
rend cinq occurrences, toutes `transition::Action` — l'énumération d'une machine à états, qui
n'a rien à voir avec les permissions. Le module ne lit pas un seul rang.

Les vérifications dispersées sont ailleurs, et il y en a quatre. Toutes utilisent
`Rank::allows` ou `Members::may`, c'est-à-dire **`hasPermission(Rank, Action)`** :

| Site | Ligne | Java | Verdict |
| --- | --- | --- | --- |
| `blocks::Facts::may_open_huts` | `blocks/mod.rs:955-957` | `AbstractColonyBlock.java:222` | égal à `hasPermission(Rank, …)`, **plus strict** que `hasPermission(Player, …)` |
| `blocks::build_tool` | `blocks/mod.rs:1220` | `AbstractBlockHut.java:328` | idem |
| `tile_entities::building::access` | `tile_entities/building.rs:220` | `TileEntityColonyBuilding.java:542` | idem |
| `ui_window_15::permissions::can_alter` | `ui_window_15/permissions.rs:142` | `Permissions.java:322` | idem |

**Ce que « plus strict » veut dire, exactement.** Les quatre sites répondent comme le Java
pour un joueur normal : c'est la même table de bits, et le test
`the_resolution_agrees_with_the_mask_when_the_three_extra_clauses_are_off` le prouve pour les
27 actions et les cinq rangs. Ils divergent dans **deux cas seulement**, tous deux dans
`Permissions.hasPermission(Player, Action)` (`:694-706`) :

1. **opérateur créatif** de niveau ≥ `permissionEventMinBypassPermLevel` (2 par défaut) :
   Java ouvre les 21 actions de `OP_RANK` ; les quatre sites du port refusent. Un opérateur
   en créatif ne peut donc pas ouvrir une hutte ni en poser une ;
2. **colonie abandonnée** : Java ouvre tout sauf cinq actions (`:646-648`) ; les quatre sites
   du port ne voient que le masque du rang, donc un inconnu est refusé là où Java le laisse
   passer.

Aucun des quatre n'est **plus permissif** que le Java : dans les deux cas, c'est un refus en
plus, jamais une permission en trop. C'est le sens de l'erreur qui ne casse rien — mais un
opérateur qui se plaint de ne pas pouvoir casser une hutte dans sa propre colonie vient de
là, et le remède est une ligne : appeler [`policy::Rules::may`] au lieu de `Rank::allows`.
Ce module **n'a pas** touché aux quatre sites : ils appartiennent à d'autres agents, et les
réécrire depuis ici aurait été une seconde réponse à la même question.

## 9. Ce qui est livré, fichier par fichier

| Fichier | Lignes | Tests | Ce qu'il porte |
| --- | ---: | ---: | --- |
| `mod.rs` | 202 | 2 | les 27 actions dans l'ordre de `Action.values()` (`ACTIONS`, que `colony::permissions` n'a pas), `action_name` / `action_from_name`, ré-exports |
| `policy.rs` | 1 511 | 30 | `Config`, `Attempt`, `Rules::may` (les 3 clauses), `cancel` / `deny` (les deux sorties), les douze gestes, `abandoned_allows`, `op_allows`, `fully_abandoned`, `citizen_hurts_player` |
| `explosions.rs` | 252 | 9 | les quatre valeurs, `spares` (le tableau du §6), `stops_explosion` |
| `actions.rs` | 232 | 28 | les 27 actions × 5 rangs, valeur par valeur, plus les cinq comptes par rang |
| `MANQUANT.md` | 154 | — | dix manques mesurés |
| `RAPPORT.md` | ce fichier | — | — |

**69 tests au total**, dont un par action et par rang (`actions.rs`) et un par branche de
gestionnaire (`policy.rs`). Le code de production fait **≈ 870 lignes** hors tests (dont une
large part de documentation, chaque règle portant sa ligne Java) et les tests **≈ 1 320**,
parce que la consigne demandait un test par action et par rang et que cette table mérite
d'être pinée exhaustivement.

Rien n'est réécrit : `Rank::allows`, `Members`, `Colony`, `PermissionEvent`,
`ui_window_15::permissions::can_alter`, `combat_threat::registry::AttackingBook` et
`game_events::attacking_player` sont **cités**, et `policy::Rules::may` a un test qui prouve
qu'il répond exactement `Rank::allows` quand les trois clauses supplémentaires sont
éteintes (27 actions × 5 rangs).

## 10. Contrôle

```
$ ssh deb '/home/zaccou/bin/module-check permissions_api'
test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 9041 filtered out
module-check: VERT (permissions_api)
```

Deux passages. Le premier a rendu **ROUGE** sur deux attentes de test, pas sur du code :

1. `a_hut_click_asks_access_huts_before_the_free_exception` attendait `Allow(Rank)` pour un
   ami sur une hutte déclarée libre ; le Java répond `Allow(FreeToInteract)`, parce que
   `:357-360` est testé **après** la hutte et avant tout le reste. L'attente était fausse,
   pas le code : c'est le test qui a été corrigé, en citant la ligne.
2. `the_operator_bypass_...` attendait `Grant::Operator` sur `MAP_BORDER`, que `Neutral`
   porte déjà (`:208`) : la première porte répond, le bypass n'est jamais consulté. Le test
   a été corrigé et porte maintenant deux assertions, dont celle qui dit que l'ordre des
   portes compte.

Le second passage est **VERT**.
