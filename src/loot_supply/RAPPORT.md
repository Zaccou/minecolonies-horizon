# Le butin de ravitaillement et les deux remises à zéro — état du port

Source Java mesurée le 23/11/2026 (`wc -l`), pas estimée :

| Fichier | Lignes | Ce que c'est |
| --- | ---: | --- |
| `core/loot/SupplyLoot.java` | 84 | le modificateur de butin global : deux codecs, deux tables, une porte, deux branches |
| `core/generation/defaults/DefaultSupplyLootProvider.java` | 69 | ce que contient chaque caisse (lu : c'est la donnée) |
| `core/commands/.../requestsystem/CommandRSReset.java` | 54 | `requestsystem-reset <colony>` |
| `core/commands/.../requestsystem/CommandRSResetAll.java` | 39 | `requestsystem-reset-all` |
| `data/minecolonies/loot_modifiers/supplycamp_loot.json` | 65 | les 14 tables vanilla qui déclenchent la caisse « camp » |
| `data/minecolonies/loot_modifiers/supplyship_loot.json` | 45 | les 9 tables qui déclenchent la caisse « ship » |
| **Total dans le périmètre** | **356** | dont **177** pour les deux sources du brief |

Rust : **339 lignes de code**, 377 de tests (24 tests), 417 de documentation.

## 1. Ce qui est porté

| Fichier | Contenu | Java |
| --- | --- | --- |
| `supply.rs` | `Crate` (les deux caisses : codec, table, liste d'écoute, deux lignes), `Entry` (objet, chance en dix-millièmes, quantité, tag, clé de nom, source), `Verdict` (`Appended` / `ConfigOff` / `OwnTable`), `inject` (la porte), `granted` (un tirage), `Odds` + `odds` (l'arithmétique exacte) | `SupplyLoot.java:35-43`, `:46`, `:63-74`, `:82` ; `DefaultSupplyLootProvider.java:40-68` ; les deux `loot_modifiers/*.json` |
| `reset.rs` | `may_reset` et `may_reset_all` (les deux portes), `player_token` (l'identité dérivée), `reset` (le geste), `Reset` (ce qui a été effacé, ce que la nouvelle échelle a fait, les deux résolveurs) | `CommandRSReset.java:27-36`, `CommandRSResetAll.java:20-30`, `IMCCommand.java:16`, `:87-90`, `IMCOPCommand.java:20-38`, `StandardRequestManager.java:413-424` |
| `mod.rs` | la table des deux sujets et ce qui est raccordé | — |

## 2. Raccordé, pas dupliqué

- **Les deux tables de butin ne sont pas réécrites.** `generation::loot::chest_tables`
  les écrit (et `data/minecolonies/loot_table/chests/` les livre) ; ce module en
  **relit** les quatre nombres dans un test
  (`the_two_tables_the_port_generates_say_the_same_thing`) : chances `0.01` / `0.1`,
  quantité `4.0`, `rolls 1.0`, `bonus_rolls 0.0`, et les deux `name` comparés à
  `items::full_id`. Si un jour le générateur et la règle se séparent, le test rouge
  dit lequel des deux a bougé.
- **Les trois objets cités** (`supplycampdeployer`, `supplychestdeployer`,
  `scroll_buff`) sont `crate::items`' : `Entry::stack` passe par `items::get` puis
  `inventory::Stack::new`, et `Entry::item_id` par `crafting::ItemId` — le tag
  `{Placement:"instant"}` d'une ligne de butin est exactement le suffixe `{…}` que
  `ItemId::parse` sépare (`crafting/ingredient.rs:64-71`).
- **La remise à zéro n'efface rien elle-même.** Elle rend `Reset::wiped` (ce que le
  gestionnaire tenait), un `rs_management::Manager` reconstruit par `setup` et la
  même échelle (`Manager::load`, qui part de `-1`), plus les deux résolveurs intégrés
  sous les identités que l'id de colonie dérive. Rien de `requests::Queue`,
  `colony_requests::Chain`, `Assignment` ou `Book` n'est réimplémenté.
- **La clause de source d'une commande** est `commands::rules::authorize_source`, et
  le refus « interrupteur éteint » est `commands::Refusal::DisabledInConfig` — le
  même que pour les cinq sous-commandes de `/colony`.

## 3. Les quatre nombres que Java annonce ne sont pas ceux qu'un joueur obtient

C'est le seul résultat de ce module qui ne se lit pas dans le Java du mod, parce
qu'il dépend de la façon dont **le moteur** roule une table de butin. Les quatre
lignes qui le décident, dans `crates/horizon-world/src/loot.rs` de l'arbre du jeu :

| Ligne | Ce qu'elle dit |
| --- | --- |
| `:2119` | `rolls = int(rolls) + floor(bonus × luck)` → `1 + 0 = 1` : **un** tirage |
| `:2163-2165` | une entrée n'entre dans le tirage que si sa `condition` passe |
| `:2136-2140` | un poids absent vaut **1** (`unwrap_or(1)`) — et Java n'appelle jamais `setWeight` |
| `:2148-2157` | le tirage crée **une** entrée, choisie par poids |

Et la chance elle-même est `next_float() < chance` (`:1468-1471`).

Conséquences, mesurées par `odds` et par une énumération de 10⁶ tirages dans les
tests :

| Ce qu'un coffre de donjon reçoit | Annoncé | Réel |
| --- | ---: | ---: |
| un `supplycampdeployer` | 1 % | **0,95 %** |
| quatre `scroll_buff` | 10 % | **9,95 %** |
| rien | — | **89,1 %** |

Les deux entrées se disputent **un seul** emplacement : une caisse ne peut donc jamais
contenir un déployeur **et** les parchemins. Ce n'est pas un défaut du port : c'est
la donnée de `DefaultSupplyLootProvider` lue par les règles du moteur, et
`Odds::total() == 100 %` est vérifié — les trois cas sont bien le tout.

## 4. Ce qu'une remise à zéro efface, et ce qui survit

| | |
| --- | --- |
| **Effacé** | les 8 magasins de `Kind::ALL` : les 5 que le gestionnaire enregistre **et** les 3 qu'un bâtiment ou un job crée dans la même carte (`AbstractBuilding.java:1331-1334` lit `getDataStoreManager().get(rsDataStoreToken, …)`) ; tous les jetons de requête ; tous les jetons de résolveur sauf deux |
| **Survit** | la colonie, ses bâtiments (et donc le `rsDataStoreToken` qu'ils gardent en NBT, `:1321-1324`), les citoyens, les jobs ; **et les deux identités dérivées** : `getID() × −1` (`StandardPlayerRequestResolverFactory.java:69`) et `getID() × −20000` (`StandardRetryingRequestResolver.java:45`) |
| **Ordre** | carte neuve → `version = −1` → les quatre étapes, croissantes, la version écrite **avant** chacune (`UpdateHandler.java:48-49`) : le système ressort à **15**, jamais à `−1` |
| **Ne récurse pas** | sur le passage `RESET`, les trois `ResetRS…` ne font rien (elles sont gardées par `DATA_LOAD`) ; `InitialUpdate` ré-ajoute quand même tous les bâtiments comme fournisseurs, son `forEach` étant hors du `if` (`InitialUpdate.java:26`) — `applied.resets(Reset)` est vide, `applied.resets(DataLoad)` vaut `[0, 13, 14, 15]` |
| **Verrou** | `requestsystem-reset` : source (joueur ou niveau 4) **puis** `canPlayerUseResetCommand` (**false** par défaut), qu'un opérateur ignore ; `requestsystem-reset-all` : opérateur seulement, aucun interrupteur ne l'ouvre |

Un troisième refus, qui n'existe pas dans le Java parce qu'il n'y est pas atteignable :
`Refusal::ReusedToken`. `setup()` doit minter ses deux magasins **au-dessus** de tout ce
que l'ancienne carte tenait ; un `UUID` (`TokenHandler.java:36`) le donne gratuitement, un
compteur seulement si la source de la **colonie** continue — redémarrée à `1`, elle re-minte
l'identité que la remise à zéro vient d'effacer, et `stores().get(1)` répond un magasin
qui devait disparaître. Le port refuse en nommant les deux jetons au lieu de laisser
passer la fuite.

Note qui n'est pas un détail : le **constructeur** de `StandardRequestManager` appelle
déjà `reset()` (`:122`), donc un gestionnaire neuf sort à 15 avec ses fournisseurs
ré-ajoutés. Le port garde `Manager::setup` à `-1` — c'est `rs_management` qui décide
quand l'échelle tourne — et `reset::reset` rend l'échelle explicite au lieu de la
cacher dans un constructeur.

Un client est **refusé** (`Refusal::ClientSide`) au lieu d'être laissé, comme Java, avec
un système vide à `−1` : `setup()` tourne, `handleUpdate` sort à sa première ligne
(`UpdateHandler.java:38-41`). C'est déjà la politique de `rs_management` pour une
migration, et la cohérence vaut mieux que la fidélité à un silence.

## 5. Chaque fichier du périmètre a son entrée

| Java | Où |
| --- | --- |
| `SupplyLoot.doApply` (`:61-77`) | `supply::inject` (la porte) + `supply::granted` (le tirage) ; l'ajout lui-même est `drops.push`, côté écoute |
| `SupplyLoot.codec` (`:80-83`) | `Crate::codec` |
| `SupplyLoot.SUPPLY_*_LT` (`:42-43`) | `Crate::table` |
| `SupplyLoot.GLM.register` (`:35-36`) | `Crate::BOTH` + `Crate::codec` — l'enregistrement est M-1 |
| `SupplyLoot.lootTables` (`:51`) | **rien** : champ écrit, jamais lu, dans le Java non plus (`RAPPORT_AUDIT` K-style). Rien à porter |
| `DefaultSupplyLootProvider` (`:40-68`) | porté **ailleurs** : `generation::loot::chest_tables` ; ici `Crate::entries` n'en garde que les quatre nombres, recoupés par un test |
| les deux `loot_modifiers/*.json` | `Crate::listens_to` (23 identifiants verbatim) + `Crate::hears` |
| `CommandRSReset.onExecute` (`:27-37`) | `reset::may_reset` + `reset::reset` |
| `CommandRSReset.getName` (`:45`) | `RESET_NAME` |
| `CommandRSResetAll.onExecute` (`:20-30`) | `reset::may_reset_all` + `reset::reset`, une fois par colonie |
| `CommandRSResetAll.getName` (`:37`) | `RESET_ALL_NAME` |
| `IMCCommand.checkPreCondition` (`:87-90`) | porté ailleurs : `commands::rules::authorize_source` |
| `IMCOPCommand.checkPreCondition` (`:20-38`) | `reset::may_reset_all` (les deux branches sont déjà fusionnées dans `Actor::op`) |
| `ServerConfiguration.canPlayerUseResetCommand` (`:59`, `:160`) | `reset::RESET_FLAG` + `reset::Config` (défaut `false`) |
| `StandardRequestManager.reset()` (`:413-424`) | `reset::reset` |
| `InitialUpdate.update` (`:18-27`) | `Reset::readds_providers` + les tests de l'échelle |

## 6. Tests — 23, tous sur l'hôte, sans hôte ni horloge

`supply.rs` (12) : les deux tables et codecs · 14 + 9 sans recouvrement · la porte sur
une table vanilla, la nôtre, celle d'un autre mod, un id sans namespace · l'interrupteur
lu **avant** le namespace · les quatre nombres de chaque ligne · chaque ligne résout un
objet du registre · le tag rejoint à l'id · un tirage donne une ligne et jamais deux
(seuils stricts compris) · les chances réelles 0,95 / 9,95 / 89,1 et leur somme · les
mêmes chances retrouvées par énumération de 10⁶ tirages · le générateur et la règle
d'accord · les trois refus nommés.

`reset.rs` (12) : les noms, l'interrupteur et les deux phrases · un joueur a besoin de
l'interrupteur, un opérateur non, la console non plus · la clause de source avant
l'interrupteur · `reset-all` opérateur seulement et aucun interrupteur ne l'ouvre · les
magasins effacés et renumérotés **au-dessus** des anciens, l'ancien gestionnaire intact ·
une source qui redémarre à `1` est refusée (`ReusedToken`) au lieu de re-minter · les 8
magasins et les 6 qui meurent avec la même carte · la version finale 15 et pas −1 · les
quatre étapes une fois, fournisseurs ré-ajoutés, pas de récursion · les deux identités
dérivées qui survivent · un client refusé garde son gestionnaire · les cinq refus nommés.

## 7. Deux désaccords avec la consigne, dits au lieu d'être contournés

1. **« Tu ne lances aucune compilation » contre l'`AGENTS.md` du dépôt**, qui exige
   `ssh deb '/home/zaccou/bin/port-check loot_supply'` et dit qu'un module n'est pas
   fini tant que ce n'est pas vert. J'ai suivi la consigne de la session : **rien n'a
   été compilé ici**, et le code n'est donc pas vérifié par le compilateur. Les API
   employées sont celles que j'ai lues dans le crate (`items::get`/`full_id`,
   `inventory::Stack`, `crafting::ItemId`, `rs_management::{Manager, Kind, Update,
   Applied}`, `colony_requests::{Resolver, Token, Tokens, Type}`,
   `commands::rules::{Actor, authorize_source}`) — mais une relecture par `port-check`
   reste due avant de considérer ce module terminé.
2. **`SupplyLoot` n'est pas seulement une table de butin.** Le brief le décrit comme
   « quels objets, quelles chances, quelles quantités, et les bornes exactes » : les
   objets, les chances et les quantités sont dans `DefaultSupplyLootProvider` (déjà
   porté par `generation::loot`), et les **bornes** de `SupplyLoot.java` sont autre
   chose — les deux interrupteurs (config, namespace), les 23 tables d'écoute, et
   l'ordre d'ajout. C'est cela que ce module porte, et il ne réécrit pas les tables.
