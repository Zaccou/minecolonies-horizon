# MANQUANT — ce que les commandes générales réclament et que le port n'a pas

Écrit pour ce dossier, comme `src/commands/citizen_admin/MANQUANT.md`. Chaque entrée dit **ce qui
manque, ce que le module fait à la place, ce que ça coûte**, et la sortie quand il y en a une.

Les neuf commandes de `core/commands/generalcommands/` sont portées ici ou, pour `ranks`, `backup` et
`help`, dans `commands::citizen_admin` (voir `RAPPORT_COMMANDES_GENERALES.md` §2). Aucune des neuf ne
réclame une **nouvelle** API : les six portées ici lisent la colonie par `manager::index::Manager`,
qui répond déjà `getIColonyByOwner`, `getClosestColony` et `isCoordinateInAnyColony`.

---

## 1. Il n'y a pas de hook de fichiers — la liste de `region/` et la suppression sont de l'appelant

**Ce qui manque.** `CommandPruneWorld` lit le disque deux fois : `saveDir.listFiles()`
(`CommandPruneWorld.java:97`) et `currentRegion.delete()` (`:113`). Le SDK n'expose ni `fs` ni
`File`, et un mod wasm n'en aura jamais — son bac à sable n'a pas de système de fichiers.

**Ce que fait le module.** `Session::with_regions(Vec<String>)` prend les **noms** de la liste, et
`prune::plan` décide lesquels partent ; la suppression est `Effect::PruneWorld { dimension, regions }`.
L'appelant est donc aussi responsable des trois lignes de Java, que `reply` fournit :
`prune_deleted(path)`, `prune_failed(path)`, `prune_total(count)` (`:115`, `:120`, `:127`).

**La sortie.** Une capacité « liste un dossier » côté hôte (`host.fs().list("region")`), qui rendrait
`with_regions` inutile et permettrait à l'effet d'être « supprime ces fichiers » plutôt que « les voici ».

---

## 2. Il n'y a pas de statistique de joueur — `resetsupplies` est un ordre, pas une écriture

**Ce qui manque.** `player.awardStat(Stats.ITEM_USED.get(ModItems.supplyChest), -1)`
(`CommandResetPlayerSupplies.java:45`). Le port n'a aucun accès aux `stats` d'un joueur.

**Ce que fait le module.** `Effect::ResetSupplies { player }`, et le signe est dit : c'est un **award
de −1**, pas une remise à zéro. Un hôte qui écrirait `0` « à la place » ne ferait pas la même chose —
la valeur que MineColonies relit n'est pas la même — et il doit le dire plutôt que de substituer.

**La sortie.** Un `host.players().award_stat(player, stat, amount)` ou, plus étroit,
`reset_supply_placement(player)`.

---

## 3. Il n'y a pas de `setChunkForced` — `forceunloadchunks` nomme la dimension et rien de plus

**Ce qui manque.** `((ServerLevel) world).setChunkForced(x, z, false)` pour **chaque** clé de
`chunkMap.visibleChunkMap` (`CommandUnloadForcedChunks.java:33-36`). Le port n'a ni `ServerLevel`
ni carte de chunks.

**Ce que fait le module.** `Effect::UnloadForcedChunks { dimension }`. La règle qui compte est dans
le document de la variante : Java balaie les chunks **visibles pour la source**, pas la liste des
chunks forcés, et les deux opérations ne sont pas les mêmes — un chunk forcé hors de la vue du
joueur n'est pas touché par cette commande.

**La sortie.** `host.level(dimension).clear_forced_chunks_in_view(source)`.

---

## 4. La seconde moitié de `/scan` n'est pas commandable — jigsaw et export `.nbt`

**Ce qui manque.** Quand le nom porte un style (`a/b.blueprint`), `ScanCommand` fait deux choses de
plus, et pas une :

- il **renomme les blocs jigsaw** de la zone (`:212-250`) : lit `JigsawBlockEntity.getName()`,
  compare à `empty`, remplace le pool par `minecolonies:<style>/roads` ou `/buildings`, écrit
  `setFinalState("minecraft:structure_void")` quand l'état final est de l'air (`:224-227`), et
  `setChanged()` + `sendBlockUpdated` à chaque bloc ;
- il **exporte un `.nbt`** par `StructureTemplateManager` (`:252-266`), en recopiant le monde dans
  un `StructureTemplate` avec `STRUCTURE_VOID` comme bloc vide.

Le port n'a aucun accès en écriture aux block entities d'un autre namespace (un jigsaw est un bloc
vanilla), ni de `StructureTemplateManager`.

**Ce que fait le module.** L'effet porte `style: Option<String>` pour que l'hôte sache que cette
moitié est demandée, et `RAPPORT_COMMANDES_GENERALES.md` §4 dit que l'effet ne la fait pas. Le style
est lu exactement comme Java (`scan::style`, y compris le piège du `/` final).

**Ce que ça coûte.** Un scan avec style produit le `.blueprint` mais pas le `.nbt`, et les jigsaw
restent nommés « empty » : le morceau est inutilisable en génération tant que ce n'est pas fait.

**La sortie.** `host.blocks().set_block_entity_nbt(at, compound)` et une écriture de fichier
`datapack/structure/<name>.nbt`.

---

## 5. Un argument `word` ne porte pas d'espace — un nom de fichier quoté n'est pas exprimable

**Ce qui manque.** `ScanCommand` déclare son `filename` en `StringArgumentType.string()`
(`:361`), qui accepte `"mon fichier"` entre guillemets. Les types d'argument du SDK sont `word`
(un jeton) et `text` (la fin de la ligne, **dernier** argument seulement) ; ici le `filename` n'est
pas le dernier (l'ancre peut le suivre), donc `word` est le seul choix.

**Ce que fait le module.** `usages()` déclare `<filename:word>`, et `parse` lit un mot.
Un nom avec espace tapé entre guillemets arrive donc en deux mots et se termine en
`UnexpectedArgument`.

**La sortie.** Un type d'argument « chaîne quotée » côté SDK, ou l'acceptation de `text` en position
non finale.

---

## 6. Rien n'est enregistré — `route()` et `usages()` attendent le câblage

**Ce qui manque.** Ce dossier n'écrit pas `wiring.rs` (interdit par la consigne de campagne), donc :

- `usages()` n'est appelé par personne : les neuf usages ne sont pas dans le dispatcher ;
- `route(word)` n'est lu par personne : `/minecolonies ranks` n'est pas encore remis à
  `commands::citizen_admin` ;
- `Command::op(usage, 4)` n'est appliqué à aucune des quatre commandes opérateur.

**Ce que fait le module.** Il expose les trois, plus `SPECS` (la table qui porte l'autorité de chaque
commande) et `Session`/`Source` (ce que l'appelant doit remplir).

**La sortie.** Trois appels dans `wiring.rs::register_commands` et un dans `wiring::run` :
`usages()` → `Command::new`/`Command::op`, `route()` → `commands_general::run` ou
`citizen_admin::run`, et le remplissage de `Session` depuis `Manager`, `host.players()` et le
dossier `region/`.

---

## 7. Le drapeau créatif n'est pas dans `Actor` — d'où `Source`

**Ce qui manque.** `Actor` (`commands::rules`) porte deux faits : le joueur et le niveau 4. Deux
commandes en lisent un troisième, `Player.isCreative()` (`CommandUnloadForcedChunks.java:47`,
`ScanCommand.java:278`), qui **n'est pas un niveau de permission** : un opérateur en survie échoue
`forceunloadchunks` (un test le tient).

**Ce que fait le module.** `Source { actor, creative, at, name, dimension }`, qui est la vue du
`CommandSourceStack` de Java et pas une seconde vue de `Actor`. `Actor` reste utilisé tel quel pour
les trois clauses qu'il porte.

**La sortie.** Aucune : c'est un choix. Si `Actor` gagne un jour un champ `creative`, `Source` peut
le reprendre et perdre le sien.

---

## 8. `sendSuccess` et `sendFailure` ne sont pas deux canaux dans `Answer`

**Ce qui manque.** `Answer` porte `success` et des lignes, pas le canal. Or `ScanCommand` envoie son
message de succès par `sendFailure` (`:305`) — donc **en rouge** — et son refus de permission par
`sendFailure` aussi (`:280`).

**Ce que fait le module.** Les deux lignes concernées portent `color = red` dans leur style
(`reply::scan_no_permission`, `reply::scan_success`), ce qui est ce que le joueur voit. Les autres
lignes restent non colorées, comme dans les modules voisins, parce que `MessageUtils` les envoie en
gris et que le port n'a jamais reproduit ce gris.

**La sortie.** Un `Answer::feedback` par ligne plutôt qu'une liste de `Text`, si le canal devient
une information que l'orchestrateur veut garder.

---

## 9. L'horloge et le roster viennent de l'appelant

**Ce qui manque.** `System.currentTimeMillis()` (`ScanCommand.java:138`) et les deux listes de
joueurs (`PlayerList`, `GameProfileCache`).

**Ce que fait le module.** `Session::with_now(millis)` et `Players` (uuid → nom, plus l'ensemble des
connectés). `Players` ne duplique pas `commands::Fleet` par goût : `Fleet` porte aussi un second
magasin de colonies, et ce sous-arbre lit les colonies et les claims à un seul endroit,
`manager::index::Manager`. Si les deux sont réunis un jour, `Players` est le seul endroit à changer.

**La sortie.** Aucune : c'est de la donnée d'entrée, comme le `Fleet` du module voisin.
