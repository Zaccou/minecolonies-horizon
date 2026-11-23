# `wire_commands` — l'accès réel de `/colony`

## Ce que la couche rend

Trois fichiers, aucune écriture hors du dossier, aucune compilation lancée.

| Fichier | Ce qu'il porte |
| --- | --- |
| `mod.rs` | le doc du domaine, les re-exports, 3 tests |
| `access.rs` | `read`, `Access`, `Holder`, `AccessRefusal` — la lecture réelle et les refus nommés |
| `facts.rs` | `Facts`, `Running`, `Known` — niveau, citoyens, bâtiments, recherche en cours |

`commands/`, `wiring.rs` et `lib.rs` ne sont **pas** touchés.

## Le branchement, en trois lignes

Dans `wiring::World::read`, remplacer le corps par l'appel à la couche — `level`, `at` et
`player` sont déjà calculés là-bas (`level_of`, `block_of`, `actor`) :

```rust
let mut access = crate::wire_commands::read(host, level, block_of(invocation.position), actor.player);
// puis, à la place de `world.fleet` : `access.fleet()`
// et, à la place de `world.anchor` : `access.here()` → (colony, holder) ; holder.at / holder.level
```

Rien d'autre ne change : `commands::run` prend toujours un `&mut Fleet`, et l'écriture reste
`wiring::write_colony(host, holder.level, holder.at, colony)`. Les noms de joueurs (`Fleet::with_name`
pour `add`/`remove`) restent dans `wiring`, qui les résout déjà par l'hôte.

Pour afficher les chiffres, `access.facts(&Tree::load()?)` rend un `Facts` ; le texte est à écrire
dans `commands::reply`, qui n'est pas dans ce dossier.

## Les refus, tous nommés

| Variante | Nom stable | D'où vient la règle |
| --- | --- | --- |
| `NoColonyHere { at }` | `wire_commands.refusal.no_colony_here` | `getIColony` → null, `ColonyIdArgument.java:139-142` |
| `StaleLink { id, at }` | `wire_commands.refusal.stale_link` | un lien de hutte vers un record qui ne le tient pas, `:142` |
| `NoColonyOwned { player }` | `wire_commands.refusal.no_colony_owned` | `resolveByOwner` → `ERROR_UNKNOWN_COLONY`, `:118-123` |
| `Lookup(..)` | celui du `Manager` (`manager.refusal.unknown_colony`, …) | `getColonyByWorld`, `:102-111` |
| `Denied(..)` | celui de `commands` (`colony.command.not_manager`, …) | `IMCColonyOfficerCommand.java:47`, `Permissions.java:639-650` |

Une règle, un nom : les deux variantes empruntées rendent **le nom de la règle qui a tranché**, pas
une deuxième orthographe.

## Prémisses vérifiées, dont deux corrigées

1. **`/colony info` en Java n'affiche ni niveau, ni bâtiments, ni recherche.**
   `CommandColonyInfo.java:45-53` imprime id, nom, maire, `citizens/max`, coordonnées, heures depuis
   le dernier contact et l'état « raid possible ». Ces trois chiffres existent (record + compound de
   la colonie) et `Facts` les lit — mais les afficher est une décision de `commands::reply` ou du GUI
   de l'hôtel de ville, pas de la commande Java. Ce n'est pas un contournement : c'est la mission qui
   demandait ces chiffres, et ils sont lus.
2. **Rien n'écrit la recherche à côté du record.** La clé est `research`
   (`NbtTagConstants.java:536`, `Colony.java:960-962`), lue par le port sous
   `persistence::format::KEY_RESEARCH` ; le seul écrivain est `persistence::write`, que
   `wiring::write_colony` n'appelle pas. Conséquence assumée et écrite dans le doc : un `Progress`
   vide veut dire « pas écrit », pas « rien recherché » (`MANQUANT.md` §3).
3. **Un seul record est atteignable.** Pas d'index de colonies : `Access::colony(id)` refuse tout id
   autre que celui de la source, et `list` montre une ligne. C'est la limite déjà connue
   (`src/wiring.rs:36-40`, `src/manager/MANQUANT.md` §1), pas une régression de cette couche.
4. **Le repli d'un bloc sous les pieds est une règle du port**, pas de Java : `ColonyIdArgument.java:139`
   prend `BlockPos.containing(source.getPosition())`, un seul bloc. Le port essaie `at` puis `at.y-1`
   (`src/wiring.rs:272-279`) ; la couche garde ce choix pour ne pas changer le comportement d'une
   commande existante, et le dit ici.

## Pas compilé, par consigne

La mission interdit de lancer une compilation (deux gels de l'hôte par famine E/S). Je n'ai donc
**pas** de sortie de compilateur à montrer. À lancer par l'orchestrateur :

```sh
ssh deb '/home/zaccou/bin/port-check wire_commands'
```

Points que je regarderais en premier si ça rougit :

- `crate::persistence::format::KEY_RESEARCH` : ce module n'était pas déclaré dans `lib.rs` il y a
  vingt minutes (`// pub mod persistence;`), il l'est maintenant. Si `persistence` est re-désactivé,
  recopier la constante `"research"` dans `access.rs` avec la citation `NbtTagConstants.java:536`.
- `AccessRefusal::name()` délègue à `LookupRefusal::name()` et `Refusal::name()` : les deux existent
  (`src/manager/index.rs:72`, `src/commands/mod.rs:88`).
- `Progress` ne dérive **pas** `PartialEq` : `Holder` et `Access` ne dérivent donc que
  `Clone, Debug` — c'est volontaire, pas un oubli de dérivée.
