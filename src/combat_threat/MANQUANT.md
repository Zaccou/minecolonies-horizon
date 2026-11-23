# MANQUANT — ce que ce module voudrait faire et que le SDK ou le port n'ont pas

Écrit pour `src/combat_threat/`, porté de `Colony.java:277, :660-685, :1699-1713,
:1722-1726, :1737-1768, :1775-1778`, `IThreatTableEntity.java`, et les trois sites
d'appel (`ColonyPermissionEventHandler.java:457-477`, `:606-625`,
`AbstractEntityAIGuard.java:807-847`, `EntityCitizen.java:1303-1344`).

**Deux choses d'abord, parce qu'elles changent la lecture de ce fichier.**

1. **Le SDK ne manque de rien ici.** Ce module n'importe pas `mod_api` : il décide et
   n'exécute pas, comme tout `src/entity_ai`. Aucune des entrées ci-dessous n'est une
   signature absente du SDK ; ce sont des **faits de monde** que l'appelant doit
   fournir, et un seul vrai trou (l'envoi d'un message de colonie).
2. **`src/entity_ai/threat/MANQUANT.md` §1 et `src/game_events/MANQUANT.md` §18 ne
   sont pas répétés.** Ce module les consomme : la table de menace n'est pas
   persistée par entité (threat §1), et le port ne va pas d'un citoyen à son entité ni
   d'une entité à sa colonie (game_events §18.2, §18.3). Ici, `Settlement` arrive en
   argument pour la même raison.

---

## 1. `visitingPlayers` — `Colony.java:272`

**Voulu.** `addGuardToAttackers` (`:1758`) refuse un joueur qui n'est pas dans
`visitingPlayers`, et `updateAttackingPlayers` (`:662-672`) en retire ceux qui ne sont
plus abonnés. Les deux lisent la liste.

**Ce qui existe.** `crate::colony::Colony` (`src/colony/colonie.rs:211-228`) n'a pas
ce champ. `src/wire_tick/mod.rs:122` le dit déjà : « absent : visitingPlayers n'est pas
porté ».

**Fait à la place.** La liste entre en **argument** (`visitors: &[u128]`), et
[`Sweep::visitors_to_remove`](../combat_threat/registry.rs) rend les identifiants à en
retirer, comme `refresh_list` rend les gardes retirés. Le module ne possède donc pas
un champ d'un autre module, et le jour où `crate::colony` ajoute `visiting_players`,
il n'y a qu'un appel à brancher.

**Coût réel.** Aucun aujourd'hui : une liste vide fait répondre
`Refusal::NotVisiting` à tout, ce qui est le comportement de Java quand personne n'est
visiteur. Le jour où la liste existera, elle portera la règle d'entrée
(`addVisitingPlayer`, `:1629-1647`, qui exclut les managers et dépend du réglage
`ENTER_LEAVE_MESSAGES`) — cette règle n'est pas ici et ne doit pas y être.

---

## 2. `getLastContactInHours()` — `Colony.java:1701`, `:1723`

**Voulu.** `> 1` interdit toute attaque : c'est la protection d'une colonie hors ligne.

**Ce qui existe.** `ColonyPackageManager.java:60` (le champ), `:78-81` (le getter),
`:142-151` (`updateAwayTime`, qui monte d'un par `TICKS_HOUR` sans « important
player »). Aucune des trois n'est portée : la recherche de `last_contact` sur `src/`
ne rend rien.

**Fait à la place.** L'entier arrive en argument, et [`is_away`] porte le seuil avec
sa ligne. La valeur 1 est dans `AWAY_LIMIT` (`Tuned`, source citée), donc un test
épingle la borne (`0` et `1` ne sont pas absents, `2` l'est).

**Coût réel.** Nul pour la règle ; c'est le **compteur** qui manque, et il demande une
horloge murale que le port n'a pas non plus (déjà noté `wire_tick` pour l'étape
`OfflineTime`). Tant qu'il n'existe pas, l'appelant doit passer `0`, ce qui rend les
colonies attaquables en permanence : c'est plus permissif que Java, et c'est le seul
écart de comportement de ce fichier.

---

## 3. Envoyer un message à une colonie — `MessageUtils.format(...).sendTo(this).forManagers()`

**Voulu.** Trois messages : `COLONY_ATTACK_START_MESSAGE` (`:1765`),
`COLONY_ATTACK_GUARD_GROUP_SIZE_MESSAGE` (`:1750`), `COLONY_DEFENDED_SUCCESS_MESSAGE`
(`:681`). Deux vont aux **managers** seulement (`forManagers()`), le premier est aussi
le seul à nommer le joueur.

**Ce que le SDK offre.** Des messages au joueur qui exécute une commande, et rien qui
vise « les managers d'une colonie » : la notion de manager est une donnée de
`crate::colony::Members` (`Rank::is_manager`, `src/colony/permissions.rs:69-74`), côté
serveur, et un message de chat adressé à un ensemble de joueurs n'existe pas dans les
hooks rivés de cette révision.

**Fait à la place.** [`Notice`] rend la **clé de traduction** et ses arguments (le
joueur, la taille du groupe), avec la ligne Java de chaque envoi. L'appelant qui aura
le canal choisit les destinataires ; le module n'envoie rien et n'invente pas de
destinataire.

**Coût réel.** Les trois clés sont recopiées de `TranslationConstants.java:248-252`
mais **le texte n'est pas dans `data/`** : ce module ne peut pas écrire hors de son
dossier, et une clé sans texte s'afficherait telle quelle. À traiter avec la vague
`lang`, pas ici.

---

## 4. La liste des monstres de la colonie — `CompatibilityManager.getAllMonsters()`

**Voulu.** La première branche de `isAttackableTarget` (`:813`) :
`getAllMonsters().contains(key) && !module.isEntityInList(key)`.

**Ce qui existe.** Rien : `grep -rn all_monsters src/` ne rend rien. La table vient de
`CompatibilityManager.java:596`, construite au chargement des recettes et des
étiquettes d'entités.

**Fait à la place.** [`AttackSubject::monster_on_list`] est un booléen fourni, et
[`AttackSubject::listed_out`] l'est aussi (`EntityListModule.isEntityInList`, la liste
`HOSTILE_LIST` de `AbstractBuildingGuards.java:152`). La combinaison est ensuite celle
de [`crate::entity_ai::combat::guard_attackable_target`], qui porte déjà la règle —
ce module ne la réécrit pas.

**Coût réel.** Un appelant qui passe `false` par défaut rend les gardes aveugles aux
monstres. La primitive exacte serait `colony_monsters() -> &HashSet<String>` sur le
compatibility manager, qui n'est pas porté du tout.

---

## 5. Les trois lectures d'entité de `refreshList` — déjà couvertes, listées pour mémoire

`citizen.isDead()` et `citizen.blockPosition()` sont couverts
(`living_alive`, `entity_block_position`) **si l'on a le handle**, et
`colony.isCoordInColony` est `Claim::owner_at` (`src/colony_world/guard.rs:156-159`).
Ce qui manque est le lien citoyen → entité, et il est déjà écrit dans
`src/game_events/MANQUANT.md` §18.3 : ce fichier ne le redit pas. Conséquence ici :
[`AttackingPlayers::update_attacking_players`] prend `&[GuardState]` et `&impl Claim`.

---

## 6. Ce qui n'est **pas** manquant, et qu'on aurait pu croire tel

- **`Members::set(player, Rank::Hostile)` existe** (`src/colony/permissions.rs:270`).
  L'inscription de `EntityCitizen.java:1315-1319` est donc exécutable par l'appelant :
  [`citizen_versus_citizen`] rend l'identifiant à inscrire, et l'écriture est une ligne
  de l'appelant. Ce n'est pas un trou.
- **`ThreatTable::add_threat` existe et accepte zéro** (`:38-41` du Java : le cadeau de
  distance et de PV compte quand même). L'inscription de `:196` est donc portée en
  entier par [`register_owner`], pas simulée.
- **`AttackingPlayer` est entier** (`src/game_events/attacking_player.rs`) : ce module
  ne refait ni `isValidAttack`, ni `guards`, ni `removeGuard`. Il tient le **livre**
  qui les contient.
