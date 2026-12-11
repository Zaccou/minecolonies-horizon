# Ce qui manque à ces permissions, et ce que chaque manque coûte

Chaque entrée est une chose que le port **ne peut pas exprimer**, ou qu'il exprime
autrement, avec l'endroit exact où la différence se paie. Aucune n'est une note
d'intention.

---

## 1. Le masque est **calculé**, pas stocké : aucun rang n'est modifiable

`Rank::mask` (`crate::colony::permissions`) est une fonction du rang, et rien dans le port
n'écrit de masque. Trois méthodes de `IPermissions` n'ont donc pas de forme :

| Méthode | Ligne | Ce qu'elle fait |
| --- | ---: | --- |
| `setPermission(Rank, Action, boolean)` | 173 | ajoute ou retire un bit (`Permissions.java:271-289`) |
| `alterPermission(actor, rank, action, enable)` | 110 | la même, après `canAlterPermission` (`:303-312`) |
| `addRank(String)` / `removeRank(Rank)` | 182, 188 | crée un rang de plus (`:1053-1090`) |

**Conséquence.** `ui_window_15::permissions::can_alter` décide correctement qui *aurait* le
droit de changer un bit (`Permissions.java:315-323`), mais rien ne peut ensuite changer le
bit : l'écran de permissions du port est en lecture seule de fait. C'est déjà écrit dans
`ui_window_15/refusal.rs:74-79` (« le port n'a pas de rang personnalisé ») — ce module ne
le redit pas, il le cite.

**Coût.** Un serveur qui a personnalisé les droits de ses rangs dans le Java verra le port
appliquer la table par défaut. Le correctif est un `Rank` qui porte un `u64` **stocké**,
lu du NBT (`Permissions.java:353-378`) et écrit à `:588-608` ; il touche
`colony::permissions`, qui n'est pas à ce module.

## 2. Pas de noms de joueurs

`ColonyPlayer` (`api/colony/permissions/ColonyPlayer.java:10-12`) porte `id`, `name` et
`rank`. `Members` ne porte que `id → rank` (`colony::permissions`, et son `MANQUANT.md` §10
le dit).

**Conséquence.** `getOwnerName()` (`IPermissions.java:90`, `Permissions.java:894-907`),
`addPlayer(String, Rank, Level)` (`:804-844`) et la ligne de journal
`PermissionEvent.playerName` (`:195-197`) n'ont pas de source. `policy::fully_abandoned`
prend donc le nom en `&str` : la règle est portée, la donnée vient de l'appelant.

**Coût.** Le journal des refus (`PermissionEvent`) affichera `-` ou l'uuid là où le Java
affiche le pseudo ; et un `addPlayer` par nom demande une résolution profile-cache que le
SDK n'expose pas.

## 3. `getPlayersByRank` n'a pas d'accesseur dédié

`IPermissions.getPlayersByRank(Rank)` et `(Set<Rank>)` (`:30`, `:32`) se font avec
`Members::iter().filter(...)` chez l'appelant. Aucune règle ne s'y ajoute : `equals` de
`Rank` compare `id` **et** `name` (`Rank.java:113-126`), et le port compare l'énumération,
ce qui est la même chose pour les cinq rangs de stock.

**Coût.** Un appelant qui veut `getPlayersByRank(getRankOwner())` écrit un filtre ; une
ligne oubliée ne casse rien, elle rend une liste vide.

## 4. `setOwner` et `restoreOwnerIfNull` demandent le cache de profils

`Permissions.setOwner` (`:498-512`) et `restoreOwnerIfNull` (`:453-469`) résolvent un
`GameProfile` par `ServerLifecycleHooks.getCurrentServer().getProfileCache().get(uuid)`.
Le port n'a pas de cache de profils ; `game_events::attacking_player` a déjà rencontré le
même mur (`crate::commands::rules::owner`, un seul lecteur).

**Conséquence.** `setOwnerAbandoned` (`:517-529`) écrit un `UUID.randomUUID()` et le nom
`[abandoned]` : le port porte le **nom** et la **condition** (`policy::fully_abandoned`),
pas l'uuid. Un propriétaire abandonné est donc « celui dont le nom est `[abandoned]` ».

**Coût.** Une colonie abandonnée du Java se relit avec un uuid aléatoire que le port ne
sauvegarde pas ; l'abandon se reconnaît au nom, ce qui suffit tant que rien d'autre
n'écrit ce nom.

## 5. Les drapeaux d'un rang ne sont pas sauvegardés par nom

`Permissions.savePermissions` écrit `permissionMap` comme une liste de listes d'**noms**
d'actions (`:588-608`, `Action.valueOf` à la relecture `:371`). `colony::permissions` ne
sauvegarde que `owners` (id + rang).

**Conséquence.** `permissions_api::action_name` / `action_from_name` fournissent la
correspondance nom ↔ action, mais la structure `permissionMap` elle-même n'est écrite
nulle part. Un fichier du Java relu par le port garde ses rangs et perd ses
personnalisations — ce qui est le §1 vu depuis le disque.

**Coût.** Le jour où le masque devient stocké (§1), ce module a déjà la table des noms.

## 6. `FakePlayer` : la règle est portée, le déroulement ne l'est pas

`EntityUtils.getPlayerOfFakePlayer` (`:131`, `:460`) transforme une pseudo-entité en son
joueur avant de tester la permission, pour qu'une machine qui casse un bloc soit jugée sur
son propriétaire.

**Conséquence.** Le port reçoit directement `u128` dans [`Attempt`](policy.rs) : il ne sait
pas qu'une entité peut être une machine. Ce n'est pas une perte de règle, c'est un
déroulement qui appartient à l'appelant.

Le corollaire est plus important qu'il n'y paraît : `checkBlockEventDenied` refuse
seulement **si l'entité est un joueur** (`:129`) et rend `false` pour tout le reste
(`:143-148`). Un bloc posé par un entonnoir, un dispenser ou un piston n'est donc **jamais**
refusé par la permission, dans aucune colonie. `Rules::place` prend un [`Attempt`](policy.rs),
c'est-à-dire toujours un joueur : un appelant qui veut le comportement du Java pour une
machine **ne doit pas appeler** `place`, ou doit lui passer le propriétaire de la machine
(`getPlayerOfFakePlayer`, `:131`) — jamais l'uuid de la machine, qui serait `Neutral`.

**Coût.** Un appelant qui passerait l'uuid de la machine au lieu de celui du propriétaire
obtiendrait `Neutral` — et `Neutral` a `ACCESS_TOGGLEABLES`, donc certaines portes
s'ouvriraient. Le refus n'aurait pas l'air d'une erreur, d'où cette entrée.

## 7. `isFreeToInteractWith` demande deux registres que le port n'a pas

`ColonyPermissionEventHandler.isFreeToInteractWith` (`:417-420`) est
`colony.getFreeBlocks().contains(block) || block.defaultBlockState().is(ModTags.colonyProtectionException) || colony.getFreePositions().contains(pos)`.

**Conséquence.** Le port reçoit `Touch::free: bool` et `touch_entity(free, tagged)`. Il ne
décide pas si un bloc est dans `minecraft:doors` (`BlockTags.DOORS`, `:362`) ni s'il est un
`BaseEntityBlock` (`:375`) : ces trois questions demandent le registre de blocs et les
tables de tags, que le SDK expose à l'ouverture du monde (`parts/shared.rs:404-410`) et
non par clic.

**Coût.** Un appelant qui répond `free: false` par défaut rend les blocs déclarés libres
par le joueur protégés comme les autres : plus strict que le Java, jamais moins.

## 8. L'explosion : la décision et le câblage, les entités exercées par `ClaimHost`

`ExplosionEvent.Detonate` (`:276-313`) retire des entrées de `event.getAffectedEntities()`
et `event.getAffectedBlocks()`. Le hook du SDK existe et **rend les listes**
(`explosion_detonate`, contrat `collect`, `blocks`) : `explosions::detonate` les filtre,
`spares` répond pour une victime, `Manager::owner_at` pour l'appartenance.

**La lecture des genres passe par la surface publique du SDK.** `EntityRef::kind`
(`generated/mod_api_generated_host.rs:550`) rend un `EntityTypeKey`, `EntityTypeKey::id`
(`:1472`, qui lit `host/keys.rs:130`) son nom canonique, `EntityRef::classification`
(`host/entities.rs:154`) sa catégorie, `EntityRef::block_position`
(`host/entities.rs:173`) sa position. Les traits backend du même nom sont
`#[doc(hidden)]` : un mod ne les appelle pas.

**Ce qui est exercé jusqu'à l'hôte.** Le backend du faux hôte du port
(`harness::host.rs`) ne rend aucune lecture d'entité ; `ClaimHost`
(`explosion_hook.rs`) implémente donc son propre `Backend` et répond aux quatre
lectures pour les entités qu'il inscrit. La liste d'entités est ainsi filtrée de bout
en bout par `detonate_with`, en même temps que les blocs, joueur et monstre compris.
Aucun manque du SDK ne subsiste ici.

## 9. `getValidBreak` : seul le rang hostile en pvp reste sans casse valide

`BlockHutTownHall.getValidBreak()` (`:150`) lit `validTownHallBreak`, que
`getDestroyProgress` calcule (`:77-127`). Le port le calcule dans
`Rules::valid_town_hall_break` : hors pvp il est toujours vrai (`:125-127`), donc
c'est `BREAK_HUTS` qui décide de l'hôtel de ville ; en pvp le `else` du test de rang
hostile le met à vrai (`:122`), donc un rang non hostile a une casse valide. Le
câblage (`gestures.rs`) passe ce calcul à `Rules::break_hut` au lieu d'un `false`
constant.

**Ce qui reste ouvert.** En pvp, un rang hostile ne casse valablement l'hôtel de
ville qu'à minage complet (`localProgress >= hardness - 1`,
`BlockHutTownHall.java:103-105`). Le compteur `breakProgressOnTownHall` vit dans le
bloc (`:83-118`) et n'est pas porté — `crate::blocks::break_progress` ne porte que la
**vitesse** (`AbstractColonyBlock.java:105-115`).

**Coût.** Conservateur : en pvp, `valid_town_hall_break` rend `false` pour un rang
hostile, donc `break_hut` refuse l'hôtel de ville (`TownHallNotBreakable`) même à un
joueur qui a `BREAK_HUTS`. On ne supprime pas une colonie par accident (`:252-255`) ;
le jour où le compteur est porté, ce seul cas devient `true` à minage complet.

## 10. Les treize hooks sont câblés, deux sont inertes en l'état

Chacun des treize événements que `ColonyPermissionEventHandler` écoute a son hook dans
`crates/horizon-mod-vocab/src/hooks/` : `entity_place`, `break_block`, `explosion_detonate`,
`explosion_start`, `right_click_block`, `entity_interact`, `entity_interact_specific`,
`item_toss`, `item_picked_up`, `fill_bucket`, `arrow_loose`, `living_damage_pre`,
`attack_entity`. (`player_pick_item` n'en fait pas partie : c'est le pick-block,
NeoForge n'a pas cet événement — `hooks/player_pick_item.rs:3-12` — et le handler
ne l'écoute pas ; l'apparailler à `item_picked_up` dans T-0162 était faux, il n'est
donc **pas** câblé. Voir ci-dessous.)

**Câblés.** `explosion_detonate` depuis T-0038 (`explosions.rs`), et depuis T-0068
`break_block` et `entity_place` (`gestures.rs`) : un joueur sans `BREAK_BLOCKS` ne casse
plus un bloc d'une colonie — et sans `BREAK_HUTS`, ni une hutte ni un contrôleur de
décoration (T-0072) —, un joueur sans `PLACE_BLOCKS` (ou `PLACE_HUTS` pour une hutte) n'en
pose plus. Et depuis T-0167, `right_click_block` et `fill_bucket` (`clicks.rs`) : un
joueur sans le droit du geste ne clique plus un bloc protégé de la colonie — hutte,
conteneur, potion ou scan tool en main — et ne remplit plus de seau ; un clic autorisé
continue d'ouvrir la hutte (`src/lib.rs` juge avant `menu::right_click_block`, côté
serveur seulement). Et depuis T-0168, `item_toss` et `item_picked_up` (`items.rs`) :
un joueur sans `TOSS_ITEM` ne jette plus d'objet dans une colonie — et la pile lui
est **rendue** (`give_stack`, `:513` de Java), parce que le contrat du hook perd
les objets annulés ; un joueur sans `PICKUP_ITEM` ne ramasse plus d'objet d'autrui
dans une colonie (`can_pickup = False`), son propre objet jeté restant toujours
ramassable (`:527`). Et depuis T-0169, `entity_interact`, `entity_interact_specific` et
`attack_entity` (`entities.rs`) : un joueur sans `RIGHTCLICK_ENTITY` ne clique plus une
entité d'une colonie — `Fail` pour le clic simple (contrat `replace`, pas `cancel`),
annulation pour le clic précis, qui ne teste jamais le tag libre (`:438` absent de
`:491-507`) ; un joueur sans `ATTACK_CITIZEN` ni `ATTACK_ENTITY` ne frappe plus un
citoyen ni une bête de la colonie, un monstre restant frappable par tous (`:598`).
Et depuis T-0170, `arrow_loose`, `explosion_start` et `living_damage_pre`
(`damage.rs`) : un joueur sans `SHOOT_ARROW` ne tire plus de flèche dans une
colonie, jugé à sa position (`:564`) ; une explosion qui démarre au centre d'une
colonie protégée sous `DAMAGE_NOTHING` est annulée avant de partir (`:321-329`,
[`stops_explosion`](explosions.rs)) ; et le coup d'un citoyen sur un joueur est
lu pour être mis à zéro quand la colonie est raidée et que le rang du joueur
n'est pas hostile (`:576-586`, [`policy::citizen_hurts_player`](policy.rs)) —
en l'état, ce dernier refus ne se déclenche jamais, voir ci-dessous.
La décision est celle de [`policy::Rules`]; le hook ne décide rien.

**Ce que le câblage ne fait pas, et ce que ça coûte.**

- `Config::default()` : le fichier de configuration reste le trou du §11 ; la protection
  est donc `true` et `pvp_mode` `false`, quel que soit le réglage du serveur.
- L'abandon vaut `false` : le record ne porte pas de nom de propriétaire (§2), donc
  `fully_abandoned` ne se calcule pas.
- La hutte **cassée** passe par `BREAK_HUTS` (`:242-248`, `break_hut`) depuis T-0072, et le
  contrôleur de décoration (`BlockDecorationController`, `:257-264`) par
  `break_decoration`, qui demande le même bit. Les trois faits de `break_hut` se lisent sur
  l'événement et le record : `exists` est `Colony::building_at` (Java `getBuilding`,
  `:224`), `town_hall` compare l'id du bloc à `TOWN_HALL_BLOCK` (`:236`), et `valid_break`
  se calcule par `Rules::valid_town_hall_break` — vrai hors pvp
  (`BlockHutTownHall.java:125-127`), donc l'hôtel de ville y est cassable par qui a
  `BREAK_HUTS`. Seul le rang hostile en pvp reste refusé, faute du compteur de minage (§9).
- **Le garde attaqué n'est jamais reconnu** (`attack_entity`, `:612-615`) : `guard` vaut
  `false`. Le métier d'un citoyen est un fait du port (`src/citizens/employment.rs`,
  `is_guard`), pas une lecture du host pour une entité du niveau ; tant qu'aucune
  lecture ne lie un id d'entité à son métier, un garde frappé par un rang hostile est
  refusé comme un citoyen ordinaire (`ATTACK_CITIZEN`). Plus strict que Java.
- **Le tag libre des entités est lu** (`entity_interact`, `:438`) :
  `host.entity_type_in_tag(kind, "minecolonies:allowinteract")` répond — le host sait
  tester un tag d'entité (`host/items.rs:51`). `free` reste `false` (§7), et le clic
  précis ne teste pas le tag, comme son gestionnaire Java.
- Une colonie dont le compound de mairie est illisible est sautée par
  `explosions::colonies_of` : sa position ne lui appartient pas pour cette passe, et le
  geste passe.
- `player_pick_item` (pick-block) n'est volontairement pas câblé : sans événement
  NeoForge correspondant, il n'y a aucun geste Java à porter (`hooks/player_pick_item.rs:3-12`).
- Un jet refusé dont la pile est illisible (`item.stack(host)` rend `None`) n'a rien
  à rendre : le module ne devine pas de pile, et le contrat du hook perd alors
  l'objet — le seul cas où le retour de `:513` ne peut pas avoir lieu.
- **`explosion_start` est inerte sous le réglage par défaut** (§11) :
  `Config::default()` vaut `DAMAGE_ENTITIES`, la seule valeur du réglage qui ne
  soit pas `DAMAGE_NOTHING`, donc [`stops_explosion`](explosions.rs) rend toujours
  `false` tant que le fichier de configuration n'est pas branché. Le câblage est
  complet — origine ramenée à son bloc (`:325`), appartenance par `owner_at` —
  et `explosion_start_with` prouve le refus de bout en bout sous `DAMAGE_NOTHING`
  et l'autorisation sous le défaut (`damage_hook.rs`).
- **`living_damage_pre` est inerte faute de faits lisibles sur son hôte.** Le hook
  reçoit un `LevelRandomHost`, pas un `ServerHost` : il ne sait ni lister les
  joueurs, ni résoudre une entité par son id, ni nommer une dimension, ni obtenir
  le block entity d'une position. Deux conjoints du Java se lisent quand même —
  la victime est un joueur (`event.kind`, `:578`) et l'attaquant est un citoyen
  de ce port (l'attachement `CITIZEN` que `entity_join_level` pose, lu par
  `has` sur `Holder::Entity(source.causing)`, `:579`). Les autres ne se lisent
  pas : le port ne relie pas une entité citoyenne à sa colonie (aucun champ de
  colonie dans `Saved`, `wire_tick/citizen.rs:362`), donc ni la colonie du
  citoyen (`:580`), ni le rang de la victime dans cette colonie (`:581-582`,
  son id `event.entity` ne se résout en aucun UUID), ni l'état de raid (`:581` :
  `manager_03::raid::Manager::is_raided(now, events)` demande une horloge et un
  `Lifecycle`, et le record `Colony` ne porte aucun `RaidManager`). Le hook passe
  donc `rank: None` et `raided: false` à `decide_citizen_hurt` : le dégât n'est
  jamais mis à zéro (le `setCanceled(true)` du Java devient `set_new_damage(0.0)`
  le jour où les faits seront lisibles). **La règle est complète et testée** —
  refus en raid sur un rang non hostile, autorisation sinon, faits illisibles
  compris (`damage_hook.rs`, et `policy.rs:1321`) — **le câblage est inerte**,
  et c'est la vérité du SDK actuel, pas un oubli.
- **La flèche suppose le joueur qui agit installé.** `arrow_loose` ne porte ni
  joueur ni position ; `damage::arrow_loose` lit `acting_player()`, comme
  `attack_entity`, et la position du tireur par `entity().block_position`. Le
  SDK ne nomme pas ce hook dans la liste de `host/services.rs:245` : si le jeu
  ne pose pas le joueur qui agit pour ce hook, la flèche passe toujours — le
  câblage suit le patron des autres hooks d'action d'un joueur, faute de mieux.

**Conséquence.** Les treize hooks sont câblés ; deux restent **inertes** en l'état :
`living_damage_pre`, faute de rang ni d'état de raid lisibles sur son hôte (§10) ; et
`explosion_start`, sous le réglage par défaut `DAMAGE_ENTITIES` tant que le fichier de
configuration n'est pas branché (§11). Leurs règles sont complètes et testées, mais ne
se déclenchent pas sous ces défauts.

## 11. Le réglage d'explosion est le défaut, pas le fichier

`detonate` lit `Config::default().explosions`, c'est-à-dire `DAMAGE_ENTITIES`
(`ServerConfiguration.java:187`), la protection globale restant `true`. Le fichier de
configuration du serveur n'est pas branché : `src/settings_factories/` est lui-même
invisible au câblage (`MANQUANT.md` de ce module, §10 ci-dessus, décrit le même trou
pour les autres réglages).

**Coût.** Un serveur qui met `turnOffExplosionsInColonies` à `DAMAGE_NOTHING` ou
`DAMAGE_EVERYTHING` verra la valeur par défaut du port, pas la sienne. La règle,
elle, est complète et testée pour les quatre valeurs (`explosion_hook.rs`).
