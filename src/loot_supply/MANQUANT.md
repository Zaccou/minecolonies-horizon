# Ce qui manque pour finir le butin de ravitaillement et les deux remises à zéro

Chaque entrée : ce que je voulais faire, ce qui n'existe pas, et le repli tenu dans le
code. Rien de fictif n'a été écrit à la place.

## M-1 — Personne ne déclare l'écoute de `container_loot_filled`

`SupplyLoot` est un modificateur de butin global : c'est le fichier
`data/minecolonies/loot_modifiers/supplycamp_loot.json` qui porte la liste `any_of`
des tables vanilla (14 + 9, reprises dans `supply::Crate::listens_to`), et c'est le
jeu qui l'installe. En 26.3 la porte équivalente est le hook
`Hooks::container_loot_filled` (`crates/horizon-mod-vocab/src/hooks/container_loot_filled.rs`),
qui reçoit la liste roulée et l'id de la table
(`horizon-mod-vocab/src/world/snapshots.rs:105-107`).

Repli : `supply::inject` et `supply::granted` sont la règle complète, mais **aucune
ligne de ce module ne dit au chargeur d'écouter**. Cette déclaration vit dans
`src/lib.rs::register`, hors de mon dossier : c'est le même point que
`hook_placed/MANQUANT.md` §2 signale pour `OnBlockPlacedByEvent`.

Ce qu'il faudrait : une déclaration d'écoute de `container_loot_filled` pour le mod,
puis, par caisse, `let verdict = supply::inject(crate_, ctx.table, config); if
verdict.appends() { … drops.push(stack) }`. L'ordre de l'ajout est celui de Java — à
la fin, `generatedLoot::add` (`SupplyLoot.java:68`, `:73`) — et le hook le permet
explicitement.

## M-2 — Un coffre double peut recevoir deux caisses là où Java en donne une

Le hook dit « fired once per container fill, **each half of a double chest
separately** ». Java, lui, ajoute à la liste roulée d'**une** table : la moitié gauche
et la moitié droite d'un coffre double java sont une seule liste, donc une seule
caisse. Si chaque moitié déclenche un remplissage distinct dans cet engine, le même
coffre peut en recevoir deux.

Repli : rien n'est corrigé ici, parce que la granularité du hook n'est pas la mienne —
et une garde « une caisse par bloc, par tick » demanderait un état que ce module
n'a pas (ni le host, qui ne donne que `block: Option<[i32; 3]>` pour la position).

Ce qu'il faudrait : soit la confirmation que chaque moitié roule la même table une
seule fois dans ce moteur, soit une mémoire par position de bloc côté couche
d'écoute. À mesurer avant d'écrire la garde.

## M-3 — `rules::gate` n'a pas de variante `Reset`

`CommandRSReset` lit `canPlayerUseResetCommand` (`ServerConfiguration.java:160`,
`false` par défaut) après avoir testé `hasPermission(4)`, exactement comme les cinq
sous-commandes de `/colony` lisent leurs cinq commutateurs. `commands::rules::gate`
est cette fonction-là — mais son `Gate` est une énumération fermée
(`Open`, `ShowInfo`, `HomeTp`, `ColonyTp`, `AddOfficer`, `DeleteColony`), sans
`Reset`.

Repli : `reset::may_reset` réutilise la **clause de source** (`authorize_source`) et
le **refus** (`commands::Refusal::DisabledInConfig`) de la couche commandes, et
n'écrit que les trois lignes de la clause opérateur. Aucune règle n'est dupliquée,
mais la porte elle-même est à deux endroits.

Ce qu'il faudrait : `Gate::Reset` dans `commands/rules.rs` (avec
`flag() = Some("canplayeruseresetcommand")` et un défaut `false` dans `Config`) ;
`may_reset` devient alors `authorize_source(actor)?; gate(actor, Gate::Reset, config)`.
C'est un fichier qui n'est pas le mien.

## M-4 — Une remise à zéro ne sait pas effacer `requests::Queue` ni `Chain`

Java jette la **carte** des magasins (`setup()` assigne un
`IDataStoreManager` neuf, `StandardRequestManager.java:126`) et tout ce qu'elle
contenait devient inatteignable : les cinq que le gestionnaire enregistre et les
trois qu'un bâtiment ou un job a créés dans la même carte. Le port, lui, détient deux
magasins dans `rs_management::Manager` et les six autres chez leurs propriétaires
(`requests::Queue`, `colony_requests::Chain`, `colony_requests::Assignment`,
`colony_requests::assignment::Book`).

Repli : `reset::reset` rend ce que **le gestionnaire** tenait (`Reset::wiped`) et un
gestionnaire neuf ; il ne peut pas vider ce qu'il ne possède pas, et aucun de ces
quatre types n'a de `clear()`.

Ce qu'il faudrait : la couche qui détient la colonie construit le gestionnaire neuf,
**puis** remplace sa file, sa chaîne et son livre par des vides — c'est l'ordre de
Java (la carte est jetée avant que la première étape ne ré-ajoute les bâtiments comme
fournisseurs, `InitialUpdate.java:26`). Écrire un `Vec::clear` ici, dans quatre types
d'un autre module, aurait été une quatrième façon de dire « repartir de zéro ».

## M-5 — `commands::Subcommand` ne connaît pas les deux commandes

Elles ne sont pas des sous-commandes de `/colony` : `EntryPoint.java:63-64` les ajoute
à la racine du dispatcher, à côté de `colony`. Le port n'a donc nulle part où les
enregistrer (`commands::SPECS` est la table de l'arbre `/colony`), et
`wire_commands::access` ne les voit pas.

Repli : `reset::RESET_NAME` et `reset::RESET_ALL_NAME` sont les deux littéraux, et
`reset::may_reset` / `may_reset_all` les deux portes ; aucune ligne n'enregistre quoi
que ce soit.

Ce qu'il faudrait : la racine des commandes du mod (`EntryPoint`) — donc `lib.rs`.
