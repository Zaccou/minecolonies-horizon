# MANQUANT — ce que l'accès réel de `/colony` réclame et que le port n'a pas

Écrit à la main pour ce dossier, comme `src/manager/MANQUANT.md`. Chaque entrée dit **ce qui
manque, d'où ça vient, ce que ça coûte**, et la sortie quand elle existe.

---

## 1. `wiring` n'expose pas la lecture du record — six lignes recopiées

**Ce qui manque.** `wiring::record_in` (`src/wiring.rs:240-246`), `anchor_at` (`:272-279`),
`colony_at` (`:255-265`), `level_of` (`:283-295`), `block_of` (`:299-305`) et `player_of`
(`:434-439`) sont **privés**. L'accès réel a besoin du premier (lire `colonyRecord` et refuser un
`id` de `0`) et du quatrième/deuxième pour la couture.

**Ce que fait ce module.** Il recopie `record_in` (`access.rs`, `record_in`) et réutilise tout le
reste du public : `wiring::colony_of` pour suivre le lien d'une hutte, `wiring::KEY_RECORD` pour la
clé, `wiring::write_colony` pour l'écriture. Il ne recopie **pas** `level_of` / `block_of` /
`player_of` : `read` prend `(level, at, player)` en paramètres, c'est-à-dire exactement ce que
`wiring` sait déjà résoudre et que ce module n'a pas à redeviner.

**La sortie.** Rendre `record_in` `pub(crate)` (une ligne), ou — mieux — faire que
`wiring::World::read` appelle `wire_commands::read` et disparaisse : c'est le branchement que
l'orchestrateur pose, et il supprime la copie dans le même commit.

---

## 2. Il n'y a pas d'index de colonies — un seul record est atteignable

**Ce qui manque.** `getIColony(level, pos)` et `getColonyByWorld(id, level)` cherchent dans l'index
du monde (`ColonyManager`). Le port lit un record dans un **compound de block entity** : il sait
répondre pour la position où se tient la source, pas pour une autre.

**Ce que ça coûte.** `Access::colony(id)` répond `LookupRefusal::UnknownColony` pour tout id qui
n'est pas celui du record lu ; `list` montre une ligne ; `/colony info 42` est refusé tant que 42
n'est pas la colonie sous la source. Ce n'est pas une invention : c'est la limite déjà écrite dans
`src/wiring.rs:36-40` et `src/manager/MANQUANT.md` §1.

**La sortie.** La carte de claims : une capacité de données par chunk (écriture + lecture NBT) ou
une primitive « données d'un chunk », qui remplit un `Manager` complet. `Access` n'aura qu'à changer
`read` : `here`, `mine`, `colony` et `facts` interrogent déjà le `Manager`.

---

## 3. Rien n'écrit la recherche à côté du record — un `Progress` vide ne veut pas dire « rien »

**Ce qui manque.** La recherche est lue là où Java la met : sous `research`, dans le compound de la
colonie (`Colony.java:960-962`, `NbtTagConstants.java:536` = `persistence::format::KEY_RESEARCH`).
Mais le seul écrivain, aujourd'hui, est `persistence::write` (`src/persistence/mod.rs:277`), et
`wiring::write_colony` n'écrit **que** `colonyRecord` (`src/wiring.rs:143-157`). Aucun chemin du
crate ne produit la clé `research`.

**Ce que ça coûte.** `Holder::research` est vide pour toute colonie écrite par `wiring` : les
chiffres sont bons (niveau, citoyens, bâtiments) et la recherche affiche « rien en cours », ce qui
est un **mensonge de lecture** — c'est « pas écrit », pas « rien fait ». Le module le dit dans son
doc plutôt que de le masquer.

**La sortie.** Que `wiring::write_colony` écrive aussi la recherche (un deuxième compound à côté de
`colonyRecord`, produit par `Progress::to_compound`) — ou que `wiring` appelle `persistence::write`,
ce qui demande de tenir un `Progress` à côté du `Colony` dans `wiring::World`. Les deux touchent
`wiring`, que cet agent ne possède pas.

---

## 4. `Progress` ne rend pas branche/profondeur d'un record — il faut l'arbre

**Ce qui manque.** `LocalResearch` porte `branch` et `depth` dans sa sauvegarde
(`LocalResearchFactory.java:49-53`), et `Progress::from_compound` les lit — mais **ne les expose
pas** : `running()` rend des ids, `progress_of(id)` un compteur. Il n'y a pas d'accesseur
`branch_of(id)` / `depth_of(id)`.

**Ce que fait le module.** Il passe par l'arbre : `tree.get(id)` rend la ligne `Research` et donc
`branch`, `depth` et `ticks()`. C'est exact pour tout id que l'arbre connaît, et c'est **la seule
source** possible pour le total de toute façon.

**Ce que ça coûte.** Un record sauvé dont la recherche a été retirée du datapack garde son
`progress` mais perd sa branche — `Known::None` au lieu des valeurs que Java garde et signale
(`LocalResearchTree.java:359-410`). Fidèle au port, juste incomplet.

**La sortie.** Un `Progress::branch_of(&self, id) -> Option<&str>` et `depth_of`, deux accesseurs
sur les données déjà stockées.

---

## 5. Le maximum de citoyens n'existe pas ici

**Ce qui manque.** `/colony info` en Java imprime `Citizens: current/max`
(`CommandColonyInfo.java:47`), et `max` vaut `min(logements, recherche, config)`
(`CitizenManager.java:503-506`). Le port n'a pas de config serveur et l'effet de recherche n'est pas
branché à `Facts`.

**Ce que ça coûte.** `Facts::citizens` est le **compte seul**, comme `commands::reply::info` le fait
déjà (`src/commands/reply.rs:212-222`). Aucun dénominateur inventé.

**La sortie.** `CitizenManager.getMaxCitizens` porté, avec la config (`ServerConfiguration`) et
`Effects::strength("citizencapacity")`.

---

## 6. Java n'affiche ni niveau, ni bâtiments, ni recherche dans `/colony info`

**Pas un manque du SDK : une prémisse de la mission à corriger.** `CommandColonyInfo.java:45-53`
imprime l'id, le nom, le maire, `citizens/max`, les coordonnées, les heures depuis le dernier
contact et l'état « raid possible ». **Ni le niveau, ni le nombre de bâtiments, ni la recherche.**

**Ce que fait le module.** Il lit ces trois chiffres quand même — ils existent dans le record
(`Colony::level`, `citizens`, `buildings`) et à côté (`research`) — et les rend dans `Facts`, sans
texte. Les afficher est une décision de `commands::reply` (hors de ce dossier) ou du GUI de l'hôtel
de ville, pas de la commande Java.

---

## 7. Pas de nom de joueur, pas d'écriture, pas de permission réécrite

Trois choses **volontairement absentes**, pour ne pas doubler ce qui existe :

- `Fleet::with_name` : `wiring::World::read` résout déjà le nom d'un `add`/`remove` par
  `host.players().player_by_name` (`src/wiring.rs:366-374`) ; ce module ne le refait pas.
- l'écriture : `wiring::write_colony` est le seul écrivain, et `Holder` est exactement ce qu'il
  prend (`level` + `at`).
- la permission : `Access::require` appelle `commands::rules::authorize` avec la clause de
  `commands::SPECS` ; aucune règle de rang n'est réécrite ici.
