# Commandes générales — rapport de portage

`src/commands_general/`. Source Java : `core/commands/generalcommands/` — 9 fichiers, 1 050 lignes
(`wc -l` vérifié). **Le Java est la seule source de vérité** : chaque règle ci-dessous porte son
`fichier.java:ligne`, et le code aussi.

Fichiers écrits, tous dans ce dossier :

| Fichier | Lignes | Tests | Ce qu'il porte |
| --- | --- | --- | --- |
| `mod.rs` | 2 272 | 39 | la table des 9 commandes, le parseur, la pipeline `run`, les 18 refus, les 5 effets |
| `reply.rs` | 704 | 10 | les clés de Java et de Structurize, leur anglais, le rendu des lignes |
| `prune.rs` | 406 | 10 | les noms `r.X.Z.mca`, la protection par les bâtiments, le plan de suppression |
| `scan.rs` | 216 | 6 | la boîte, le volume, le nom de fichier, le style |
| **total** | **3 598** | **65** | |
| `MANQUANT.md` | — | — | les 9 manques, chacun avec sa sortie |

Le budget demandé était de 700 à 1 000 lignes pour 35 tests. **Le compte réel est 3 486 lignes, dont
environ 1 300 de tests** : le dépassement vient de la densité de citations exigée par la consigne et
du nombre de refus à décrire, pas de code mort. À titre de comparaison, `commands/citizen_admin/`
fait 3 900 lignes pour 15 commandes.

---

## 0. Deux prémisses à corriger avant le reste

**a) Je n'ai pas compilé.** La consigne de cette mission l'interdit explicitement (« Tu ne lances
AUCUNE compilation […] un build lancé par toi met la machine en famine E/S »), alors que l'`AGENTS.md`
du dépôt propose `port-check`. J'ai suivi la consigne de mission : **ce dossier n'a pas vu `rustc`.**
Tout y est écrit contre l'API telle que les modules voisins l'utilisent (`src/commands/reply.rs`,
`src/commands/citizen_admin/*`, `src/wiring.rs`, `src/manager/index.rs`), mais une erreur de type reste
possible et c'est le premier endroit où regarder.

**b) `.horizon/sdk/api/crates/` n'existe pas dans ce clone.** Le dossier `.horizon/` est vide — il est
dans `.gitignore` et le SDK est récupéré à la première commande `cargo horizon-mod`. Les types
disponibles ont donc été lus **ailleurs** : dans le code du dépôt qui compile déjà contre le SDK
épinglé (`4dc6455d…`), et pour les parties que personne n'utilisait encore
(`Text`, `TextContent`, `TextStyle`, `TextClick`, la syntaxe des usages) dans
`/workspace/horizon-f/crates/horizon-mod-vocab` — la révision la plus proche disponible (15/11/2026).
**Rien n'a été inventé** : chaque type utilisé ici est déjà utilisé par un module du dépôt, sauf
`TextContent` dans du code non-`#[cfg(test)]`, qui est la copie exacte du `plain` de
`citizen_admin/reply.rs`.

**c) `raid` n'est pas dans ces 9 fichiers.** La consigne cite « backup, raid, who, colony, citizens »
comme exemples du domaine ; `CommandRaid` est dans `colonycommands/`, pas dans `generalcommands/`.
Les 9 fichiers source sont bien ceux listés par `EntryPoint.java:91-99`.

---

## 1. Ce qui est porté

Les neuf sont enregistrées **à plat sous `/minecolonies`** par `EntryPoint.java:91-99`, et huit le
sont aussi sous l'alias `mc` — `ScanCommand` est la seule des neuf que l'arbre alias ne porte pas
(`:110-118`).

| Commande | Autorité (ligne Java) | Arguments | Rend | Effet |
| --- | --- | --- | --- | --- |
| `whereami` | joueur **ou** niveau 4 (`IMCCommand.java:87-90`) puis joueur obligatoire (`:27`) | aucun | 1 ligne, `0` dans tous les cas | aucun |
| `whoami` | idem (`:32`) | aucun | 1 ligne | aucun |
| `forceunloadchunks` | **joueur créatif** (`:44-48`) | aucun | 1 ligne littérale | `UnloadForcedChunks` |
| `resetsupplies` | opérateur (`IMCOPCommand.java:20-38`) | `<playername>` (`:54`) | 1 ou 2 lignes | `ResetSupplies` |
| `prune-world-now` | opérateur (`:27`) | `[stage] [radius]` (`:171-173`) | avertissement × 3, puis rien | `PruneWorld` |
| `scan` | **aucune** (Structurize `AbstractCommand`, `:61`) | `pos1 pos2` + 5 branches (`:353-364`) | 1 à 3 lignes | `Scan` |
| `ranks` | opérateur (`CommandGetRanks.java:27`) | `<playername> [page]` | — | **délégué** |
| `backup` | opérateur (`CommandBackup.java:12`) | aucun | — | **délégué** |
| `help` | joueur (`CommandHelp.java:15`) | aucun | — | **délégué** |

---

## 2. Ce qui n'est **pas** re-porté, et pourquoi

`ranks`, `backup` et `help` sont déjà dans `src/commands/citizen_admin/` (les trois commandes
générales d'une session d'admin de citoyens). Les réécrire ici aurait fait deux implémentations de la
même commande, avec deux paginations et deux ensembles de clics.

- `Subcommand::delegated()` nomme la ligne du module voisin ;
- `route(word)` rend `Route::CitizenAdmin(…)` pour les trois ;
- `run()` **refuse** ces trois mots avec `Refusal::Delegated` au lieu de les traiter, pour qu'un
  câblage ne puisse pas les perdre en silence ;
- `tail()` **lit** la table du voisin (`citizen_admin::Subcommand::tail`), donc les usages ne peuvent
  pas diverger ;
- un test (`the_three_delegated_words_route_to_the_sibling_and_agree_with_its_table`) compare mot,
  arguments et autorité des deux tables.

---

## 3. Les refus — la partie qui compte

Chaque refus a un nom stable (`general.command.*`) qu'un journal peut citer, et **la ligne que Java
affiche** quand Java en affiche une.

| Situation | Java | Ligne Java | Port |
| --- | --- | --- | --- |
| `/minecolonies` seul | dispatcher : « incomplete command » | `CommandTree.java:27`, `:60-67` | `MissingSubcommand` → ligne d'usage |
| mot inconnu | « Unknown or incomplete command » | Brigadier | `UnknownSubcommand` |
| `resetsupplies` sans nom, deux noms | erreur Brigadier | `:52-55` | `MissingArgument`, `UnexpectedArgument` |
| `prune` stage 0, radius 99 ou 5001 | erreur Brigadier (`integer(1)`, `integer(100,5000)`) | `:171-173` | `BadArgument` |
| `prune-world-now 3` **sans radius** | `IllegalArgumentException` avalée, **0 sans message** | `:75` + `IMCCommand.java:73-78` | `RadiusRequired` (nommé) |
| nom de fichier `r.zero.0.mca` | `NumberFormatException` **au milieu de la boucle**, fichiers déjà supprimés et pas de total | `:108-109` + `:73-78` | `BadRegionName`, **rien n'est supprimé** |
| pas de dossier `region/` | `NullPointerException` avalée | `:97` | `NoRegionFolder` |
| joueur non-op sur `resetsupplies`/`prune` | « Must be OP to use this command. » | `IMCOPCommand.java:28-37` | `NotOperator`, **même phrase** |
| **console** non-op | silence total (0) | `IMCOPCommand.java:28-31` | `NotAPlayer` (nommé) |
| `whoami`/`whereami` depuis la console | `NullPointerException` avalée, 0 sans message | `:32` / `:27` | `NotAPlayer` (nommé) |
| `ondeami` sans position | impossible | — | `NoPosition` (trou de l'appelant, nommé) |
| `resetsupplies` nom inconnu **ou** joueur hors ligne | « Player %s could not be found. » | `:30-43` | `UnknownPlayer`, même phrase, **une seule ligne** |
| `scan` avec un nom que personne ne connaît | Brigadier refuse avant la commande | `:328` | `ProfileUnknown` → « That player does not exist » |
| `scan` avec un joueur connu mais hors ligne | « Couldn't find player to save the scan! » | `:289` | `NoScanPlayer`, même phrase |
| `scan` sans joueur ni source joueur | idem | `:297-300` | `NoScanPlayer` |
| `forceunloadchunks` sans créatif | **silence** | `:44-48` | `NotCreative` (nommé) |

**Ce qui n'est pas un refus.** Trois cas de `/scan` sont des **lignes**, pas des refus, parce que
Java ne s'arrête pas : en dehors d'ici, le port aurait tort de répondre « non ».

| Cas | Ce que Java fait | Ligne |
| --- | --- | --- |
| ancre hors de la boîte | affiche le message **et** « Scan successfully saved », `return 1` | `:122-129` puis `:305` |
| volume > `schematicBlockLimit` | idem | `:131-136` puis `:305` |
| joueur non créatif | affiche le message **et continue le scan** | `:278-281` |

Un test tient chacun des trois (`a_scan_whose_anchor_is_outside…`, `a_scan_over_the_block_limit…`,
`a_non_creative_player_is_warned_and_the_scan_runs_anyway`).

---

## 4. Les divergences, dites et justifiées

**D1 — `whoami` sans colonie : Java passe zéro argument à un modèle qui en a un.**
`CommandWhoAmI.java:36` envoie `COMMAND_WHO_AM_I_NO_COLONY` **sans argument**, alors que
`manual_en_us.json:406` est `"You are %s. You do not have a colony."`. `Component.translatable`
appelle `String.format` : le joueur lit donc soit le modèle brut, soit `Format error: <clé>` selon la
version, jamais une phrase. Le port **remplit le nom** : c'est la seule lecture du modèle, et le nom
est disponible. Si l'orchestrateur préfère la fidélité stricte, c'est un argument à retirer dans
`reply::whoami_no_colony`.

**D2 — `prune-world-now` répond `true` là où Java répond `0`.**
`CommandPruneWorld.java:128` fait `return 0` **après** avoir supprimé des fichiers. Dans ce port,
`Answer::success` est ce qui déclenche l'effet (`wiring.rs:103` : `if answer.success { world.apply(…) }`),
donc répondre `false` **jetterait la suppression** que le joueur vient de lire. Le port répond `true`
quand un plan existe, et le document de `Answer` le dit. C'est la seule divergence de valeur de
retour qui protège un effet.

**D3 — `/scan` non créatif : le joueur lit la clé, pas la phrase.**
`ScanCommand.java:280` passe la **clé** à `Component.literal` au lieu de `Component.translatable` :
`/minecolonies scan` depuis un joueur en survie affiche littéralement
`com.structurize.command.scan.no.perm`. Le port reproduit ce texte (un test le tient, avec la clé
citée) et `reply` documente la ligne Java à corriger. Remplacer `literal` par `translatable` là-bas
suffit à ce que le port puisse rendre la phrase.

**D4 — `/scan` sans nom de fichier s'appelle toujours `SCAN_.blueprint`, et Java n'y arrive même pas.**
`ScanCommand.java:143` appelle `translatable("item.sceptersteel.scanformat", "", currentMillisString)`
sur un modèle qui n'a **qu'un** `%s` (`structurize/lang/en_us.json:106`, `"SCAN_%s"`) : la chaîne
vide remplit le seul emplacement et l'horodatage est ignoré par `String.format`. **Deux scans nommés
par défaut s'écraseraient donc l'un l'autre**, et `ItemScanTool` fait pourtant le bon appel
(`ItemScanTool.java:164`, un seul argument).

**Mais le défaut est en amont** : `execute` reçoit `name = null` des quatre branches qui ne prennent
pas de nom de fichier (`:313`, `:321`, `:329`), `ScanToolData.Slot` le stocke tel quel
(`strukturize/util/ScanToolData.java:126`, malgré son `@NotNull`), et `slot.getName().isEmpty()`
(`:141`) lève un `NullPointerException`. Comme `ScanCommand` étend Structurize `AbstractCommand` et
n'est **pas** enveloppée par `IMCCommand.checkPreConditionAndExecute`, rien ne l'attrape : en Java,
aujourd'hui, `/minecolonies scan <pos1> <pos2>` répond « An unexpected error occurred trying to
execute that command ». Seule la branche `scan pos1 pos2 <joueur> <fichier>` fonctionne.

Le port construit donc le nom que le code voulait visiblement construire (`reply::default_scan_name`,
testé), et l'horloge reste dans `Session::with_now`. Correction côté Java : une ligne, `String
fileName = slot.getName() == null || slot.getName().isEmpty() ? … : slot.getName();` — le
`SCAN_%s` à deux arguments restant à corriger juste après.

**D5 — `whereami` répond `0` sur tous ses chemins.**
`CommandWhereAmI.java:33`, `:41`, `:49` : les trois `return 0`, y compris celui qui vient d'afficher
« You're inside colony X with ID Y… ». Le port garde le `0` (aucun effet n'est perdu, les lignes sont
affichées quoi qu'il arrive) et le document de `Answer` prévient qu'ici `success == false` ne veut pas
dire « rien ne s'est passé ».

**D6 — la distance de `whereami` est de Manhattan, pas euclidienne.**
`BlockPosUtil.getDistance2D` (`api/util/BlockPosUtil.java:423-429`) fait `|dx| + |dz|`, et
`CommandWhereAmI.java:36` réécrit même la coordonnée y pour celle de la colonie (ce qui ne change
rien). Un joueur à 3 blocs à l'est et 4 au nord lit « approx 7.00 », pas 5. Le port nomme ce calcul
(`distance_2d`, doc et test dédié) au lieu de le « corriger » en silence : le joueur verrait un
nombre différent de celui de Java.

**D7 — une exception de Java devient un refus nommé, et rien n'est à moitié fait.**
Pour `prune`, Java lève au milieu de la boucle de suppression (`:75`, `:97`, `:108`), `IMCCommand`
avale, et le joueur reçoit `0` sans un mot après une suppression partielle. Le port refuse **avant**
la première suppression. Ce n'est pas la même chose, c'est mieux, et c'est dit.

---

## 5. Ce que le module ne fait pas (détail : `MANQUANT.md`)

1. **Aucun hook de fichiers** : la liste de `region/` et la suppression sont de l'appelant (§1).
2. **Aucune statistique de joueur** : `resetsupplies` est un ordre signé, pas une écriture (§2).
3. **Aucun `setChunkForced`** : `forceunloadchunks` nomme la dimension (§3).
4. **La seconde moitié de `/scan`** — renommage des jigsaw et export `.nbt` — n'est pas commandable :
   `Effect::Scan` porte `style` pour le dire, pas pour le faire (§4).
5. **Un nom de fichier avec espace** n'est pas exprimable en `word` (§5).
6. **Rien n'est enregistré** : `usages()`, `route()` et `Command::op` attendent `wiring.rs` (§6).
7. Le drapeau créatif, l'horloge et le roster viennent de l'appelant (§7-9).

---

## 6. Raccordements — rien n'est réimplémenté

| Ce que la commande demande | Java | Ce que le port appelle |
| --- | --- | --- |
| la colonie qu'un joueur possède | `getIColonyByOwner` (`ColonyManager.java:548-560`) | `Manager::owned_by` |
| la colonie la plus proche | `getClosestColony` (`:481-507`) | `Manager::closest` |
| « suis-je dans une colonie » | `isCoordinateInAnyColony` (`:837-841`) | `Manager::is_in_any_colony` |
| les bâtiments protégés du prune | `getServerBuildingManager().getBuildings()` | `Colony::buildings` (filtré sur le niveau, `:86`) |
| la clause « joueur ou niveau 4 » | `IMCCommand.java:87-90` | `commands::rules::authorize_source` |
| les six messages de MineColonies | `CommandTranslationConstants.java` | `reply::key::*` (clés et anglais verbatim) |

`Manager::closest` porte même la règle subtile de Java qu'un chunk réclamé dont la colonie a été
supprimée n'a **pas** de « colonie la plus proche » (`:484-488`) : `whereami` en hérite sans une ligne
de plus, et un test du module voisin la tient déjà.

---

## 7. Pour vérifier

```sh
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 commands_general'
```

Attendu : 65 tests. Les trois points où je regarderais en premier si ça ne compile pas —
`reply::resolve` (le seul `match` sur `TextContent` hors `#[cfg(test)]`), `Subcommand::tail` qui lit la
fonction `tail` du module voisin, et `Session::regions()` (`Option<Vec<String>>` → `Option<&[String]>`).

**Correction du 23/11/2026 (erreur E0004 de la compilation de l'arbre).** `Subcommand::tail()` ne
couvrait pas `ForceUnloadChunks` : la variante **est** légitime et c'est la branche qui manquait —
`CommandUnloadForcedChunks.getName()` rend `"forceunloadchunks"` (`:56-59`) et son `build()` est le
littéral nu, sans argument (`:61-65`). Ajout de `Self::ForceUnloadChunks => ""` et d'un test dédié
(`forceunloadchunks_takes_no_argument`, qui tient l'usage, l'autorité et le refus d'un second mot).
64 tests avant, **65 après**.

**Correction du 23/11/2026 (2e), cinq tests rouges au premier `cargo test --lib`.** Quatre venaient
d'une **mauvaise attente de test**, pas du code, et le cinquième d'un message trop vague :

- le calcul de `prune::keeps` est déjà celui de Java, au caractère près
  (`(x ± radius) >> 9`, comparaison inclusive, `:147-155`) : **ce n'était pas une division** mais un
  décalage, donc aucune région négative ne tombait dans la région 0. L'erreur était dans mes attentes :
  la boîte protégée est `x ± radius`, et le town hall du fixture est à **x = z = 0**, c'est-à-dire
  *exactement sur une ligne de région*. Avec le radius minimum de 100, `-100 >> 9` vaut `-1` et
  `100 >> 9` vaut `0` : la région `-1` **est** protégée, la `1` ne l'est pas. Les quatre attentes
  disaient l'inverse (« la région d'à côté est libre ») en oubliant que le rembourrage traverse la
  ligne de 512. Tests réécrits contre le Java, et la règle est maintenant écrite dans le document de
  `prune::keeps` pour qu'elle ne se reperde pas ;
- `BadArgument.expected` pour un mot qui n'est pas un nombre : Brigadier a **trois** messages et non
  un — `Expected integer` (aucun chiffre), `Invalid integer '1.5'` (numérique mais pas un `int`),
  `Integer must not be less than 1` / `must not be more than 5000` (bornes). Le test attendait le
  message de bornes pour `x` ; le code avait raison de distinguer, mais le message de bornes du radius
  était vague (« between the two bounds the usage declares ») et devient
  `an integer between 100 and 5000`. `integer()` prend désormais la phrase en paramètre.

65 tests avant, **65 après** (un test renommé et réécrit, quatre attentes corrigées, aucun ajout).

**Ce qui a été vérifié sans compiler** : les quatre fichiers passent `rustfmt --emit stdout`
(toolchain stable de la Debian, `--edition 2024`), c'est-à-dire qu'ils **parsèrent** — `mod.rs` compris,
qui entraîne ses trois sous-modules. Ce contrôle a trouvé une vraie faute (`let box = …` dans
`scan.rs` : `box` est un mot réservé) et elle est corrigée. Ce n'est **pas** une vérification de
types : `rustc` n'a jamais vu ce dossier.
