# Audit de fidélité — `src/commands/` (l'arbre `/colony`)

18/11/2026. Relecture contre le Java, **sans rien réécrire** : chaque règle du module a été
re-dérivée de `core/commands/`, puis le Rust comparé ligne à ligne. Sources ouvertes :
`CommandTree.java`, `EntryPoint.java`, `CommandArgumentNames.java`, `commandTypes/{IMCCommand,
IMCColonyOfficerCommand,IMCOPCommand}.java`, `arguments/{ColonyIdArgument,MultipleOptionsArgument}.java`,
`colonycommands/{CommandColonyInfo,CommandListColonies,CommandHomeTeleport,CommandTeleport,
CommandAddOfficer,CommandDeleteColony,CommandSetRank}.java`, `core/util/TeleportHelper.java`,
`core/colony/permissions/Permissions.java`, `core/network/messages/{PermissionsMessage,
AbstractColonyServerMessage}.java`, `core/network/messages/server/colony/TownHallRenameMessage.java`,
`api/configuration/ServerConfiguration.java`, et les phrases de
`src/main/resources/assets/minecolonies/lang/manual_en_us.json`.

**Résultat : 11 écarts corrigés, 5 gardés et déclarés, 4 prémisses fausses, 16 tests ajoutés.**
Les tests passent de 32 à 47, et une attente fausse contre le Java est réécrite (D2).

⚠️ **Un test hors de mon dossier va échouer** : `src/wiring.rs:708` (voir §4.1). Je n'ai pas le
droit d'y écrire ; le patch exact est donné.

---

## 0. D'où vient la liste de travail

`src/commands/` n'avait **ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** (le seul `RAPPORT_AUDIT.md` du
secteur est `src/commands/citizen_admin/RAPPORT_AUDIT.md`, écrit le 17/11 pour le sous-arbre
`citizens`, et je ne l'ai pas rouvert pour le modifier). La liste de travail vient donc de :

1. `src/commands/MANQUANT.md` — il n'existait pas non plus ; il a été créé par cet audit (§ « ce qui
   manque »), donc il ne pouvait pas fournir la liste ;
2. les en-têtes `//!` et les doc-comments des quatre fichiers (`mod.rs`, `syntax.rs`, `rules.rs`,
   `reply.rs`) — **toute affirmation y citant un fichier Java et une ligne est une ligne du
   tableau** ;
3. `RAPPORT_PORT_COMMANDS.md` (racine de `workspace/`), l'ancien rapport de ce module, pris comme
   **affirmation à vérifier** et non comme preuve ;
4. les renvois croisés du sous-arbre voisin : `citizen_admin/reply.rs:176-196` désigne explicitement
   **mes** clés comme des paraphrases à corriger, et `CITIZEN_COMMANDS.md:176-179` dément mon
   affirmation sur `TextStyle`.

Le module fait 2 634 lignes de code au moment du brief (652 + 706 + 749 + 527), 3 512 après cet
audit : les 878 lignes ajoutées sont des commentaires de source, des tests, et les correctifs —
aucune sous-commande nouvelle, aucun fichier hors de `src/commands/`.

Les vingt-quatre sous-commandes Java ne sont pas toutes portées : `Subcommand::ALL` en porte huit, et
`MANQUANT.md` §9 dit pourquoi les seize autres sont des modules absents, pas des oublis.

---

## 1. Les quatre prémisses fausses

### P1 — « les clés `com.minecolonies.command.*` n'existent pas dans ce paquet »

C'était l'affirmation de `RAPPORT_PORT_COMMANDS.md` §9.1, et elle a produit **douze** paraphrases
anglaises dans `reply.rs`. Elle est fausse : les clés sont dans le clone, à
`src/main/resources/assets/minecolonies/lang/manual_en_us.json`, lignes **393 à 471** — dont les
treize que ce module utilise. Le rapport visait `assets/minecolonies/lang/{en_us,fr_fr}.json`, un
chemin qui n'existe pas dans cet arbre : il n'y a **qu'un** fichier de langue, `manual_en_us.json`.

Conséquence : un joueur lisait « There is no colony @here » là où Java écrit « There is no colony
here », et « Teleported to X » là où Java écrit « Teleporting you to colony X. ». Corrigé, D1.

### P2 — « `TextStyle` est `#[non_exhaustive]` et sans setter : un mod ne peut ni colorer ni cliquer »

Faux, et le sous-arbre voisin l'avait déjà écrit (`citizen_admin/CITIZEN_COMMANDS.md:176-179`).
`TextStyle` implémente `Default` (`horizon-mod-vocab/src/text/mod.rs:295-312`) et **tous ses champs
sont publics**, `click: Option<TextClick>` inclus (`:106-134`) ; `TextClick::RunCommand` existe
(`:143-163`), et `Text.style` est public (`:9-18`). Le module s'en sert maintenant pour les quatre
lignes que Java stylise (D11). La même fausse prémisse dort encore dans `src/widgets/MANQUANT.md:91`
— hors de mon dossier, signalée ici.

### P3 — « l'ordre est celui de Java : la colonie, puis la porte de config et le rang »

C'était le doc-comment de `run` (`mod.rs:405-408`), et c'est **l'inverse** : dans
`IMCColonyOfficerCommand.checkPreCondition`, le rang est lu (`:47`) **avant** que `onExecute` ne lise
la config (`CommandColonyInfo.java:41`). Java n'a pas un ordre, il en a deux : `delete` et `home`
lisent leur interrupteur **en tête de précondition** (`CommandDeleteColony.java:150-156`,
`CommandHomeTeleport.java:27-31`), donc avant la colonie ; les trois autres le lisent après.
Corrigé, D8.

### P4 — « les huit sous-commandes, dans l'ordre où l'arbre les liste »

Faux : `EntryPoint.java:42-66` enregistre **vingt-quatre** nœuds, et `info` y est le quinzième.
L'ordre du port est celui du port, et il ne porte aucune règle (Brigadier apparie des littéraux, pas
des positions). Doc corrigé, D10.

---

## 2. Les onze écarts corrigés

### D1 — douze phrases qui n'étaient pas celles de Java, et une treizième qui manquait

**Java.** Les clés (`CommandTranslationConstants.java:15-101`) et leur anglais
(`manual_en_us.json`) :

| Ligne | Clé | Phrase de Java | Ce que le port disait |
| --- | --- | --- | --- |
| `:419` | `teleport.success` | « Teleporting you to colony %s. » | « Teleported to %s » |
| `:413` | `addofficer.success` | « Added %s as officer to colony %s » | « %s is now an officer of %s » |
| `:420` | `delete.success` | « Created backup and deleted colony %s. » | « %s was deleted » |
| `:423` | `delete.confirm.building` | « Do you want to %1$s / %2$s all placed buildings in the world? » | « Delete the buildings too? %s keep them (false), %s delete them (true) » |
| `:424` | `…building.keep` | « Keep » | « keep » |
| `:425` | `…building.delete` | « Delete » | « delete » |
| `:426` | `delete.confirm.final` | « Are you sure you want to delete the colony? %sThis action is irreversible! Click %s to confirm! » | « Confirm the deletion: %s %s (add true to run it) » |
| `:427` | `…final.building` | « Buildings will be deleted. » | « and every building » |
| `:428` | `…final.here` | « Here » | « confirm » |
| `:471` | `notenabledinconfig` | « This command is disabled in the config. » (**sans argument**) | « That command is disabled in the server's config (%s) » |
| `:468` | `colonyidnotfound` | « Colony with ID %s could not be found in this dimension! » | « There is no colony %s » |
| `:470` | `playernotfound` | « Player %s could not be found. » | « There is no player named %s » |
| `:393` | `argument.colony.unknown` | « There is no colony here » | **absente** : le port envoyait la phrase de l'id |

**Correction.** Les douze replis sont remplacés par le texte de Java, et la treizième clé est
ajoutée (`key::NO_COLONY_HERE`). Un test les compare un par un à leur ligne
(`every_java_key_carries_javas_own_english`).

Trois conséquences non cosmétiques :

1. **`delete.success` dit « Created backup and deleted colony ». Java sauvegarde avant de supprimer
   (`CommandDeleteColony.java:172`).** La phrase n'est vraie que si l'hôte sauvegarde : c'est
   maintenant **écrit sur `Effect::Delete`** (le contrat du variant, dans `rules.rs`), et
   `MANQUANT.md` §4 dit que le module ne peut pas le faire lui-même.
2. **`notenabledinconfig` ne prend aucun argument.** Java ne dit pas **quelle** ligne de config
   changer ; le port gardait le nom du drapeau dans la phrase, ce qui la rendait fausse. Le drapeau
   survit sur une **seconde** ligne (`colony.command.disabled.flag`), dans la convention K2 du
   sous-arbre voisin.
3. **`%1$s`/`%2$s`** de Java deviennent `%s`/`%s` : le composant traduisible de l'API ne substitue
   que `%s` en ordre (`reply.rs::plain`), et l'ordre des deux boutons est celui de Java (`:112`).

**Test** : `every_java_key_carries_javas_own_english` (nouveau), et les tests de rendu qui
affirmaient les anciennes phrases sont réécrits **contre le Java**, pas contre l'attente.

### D2 — `add` refusait un officier que Java autorise

**Java.** `CommandAddOfficer` est un `IMCColonyOfficerCommand` : la précondition est
`isPlayerOped || rank.isColonyManager()` (`IMCColonyOfficerCommand.java:47`) — owner **ou**
officier. Puis `:54` écrit directement :

```java
colony.getPermissions().addPlayer(profile, colony.getPermissions().getRank(OFFICER_RANK_ID));
```

Aucun contrôle de `EDIT_PERMISSIONS` sur ce chemin. Le bit appartient au **message de GUI**
`PermissionsMessage.ChangePlayerRank` (`:485-488`), qui n'est pas une commande.

**Ce que faisait le port.** `authority: Requirement::Invite`, c'est-à-dire `may_invite` = le bit
`EDIT_PERMISSIONS`, que seul `Owner` porte dans la table des rangs. **Un officier était donc refusé
là où Java le laisse passer**, et le rapport précédent justifiait ce refus par une règle de GUI
(`RAPPORT_PORT_COMMANDS.md` §9.2) — une justification qui cite une ligne que la commande n'exécute
jamais.

**Correction.** `Requirement::Manager`. `Requirement::Invite` reste défini et testé, avec un
doc-comment qui dit qu'aucune sous-commande ne l'utilise et pourquoi (`rules.rs`).

**Test** : `an_officer_hands_out_the_officer_rank_and_a_friend_may_not` remplace
`an_officer_may_not_hand_out_a_rank_because_the_bit_is_the_owners`, dont l'attente était fausse
contre `IMCColonyOfficerCommand.java:47` + `CommandAddOfficer.java:54`.

### D3 — `rename` demandait le mauvais droit

**Java.** Il n'y a pas de commande de renommage, mais il y a un chemin serveur :
`TownHallRenameMessage` (`core/network/messages/server/colony/TownHallRenameMessage.java:54-59`)
écrit `colony.setName(name)`. Son garde est **hérité** :
`AbstractColonyServerMessage.permissionNeeded()` → `Action.MANAGE_HUTS` (`:60-64`), `ownerOnly()` →
`false` (`:66-69`). Owner **et** officier passent, un Friend non.

**Ce que faisait le port.** `Action::EditPermissions`, justifié par « renommer est le même droit
qu'une autre édition de permissions » — une phrase qui ne citait aucun site Java, et qui refusait un
officier.

**Correction.** `Action::ManageHuts`, avec les deux lignes ci-dessus en source.

**Test** : `an_officer_may_rename_his_colony_and_a_friend_may_not`.

### D4 — `rename` stockait un nom que le joueur n'avait pas tapé

**Java.** `TownHallRenameMessage.MAX_NAME_LENGTH = 25`, et au-delà le nom est **coupé à 24
caractères**, deux fois (`:17-18` à la construction, `:38` ; `:56` à l'exécution).

**Correction.** Le port **refuse** un nom de plus de 25 caractères
(`BadArgument { expected: "a colony name of at most 25 characters" }`) au lieu de stocker autre
chose. Un refus est préférable à une ligne de succès qui nomme un nom que le record ne porte pas :
le nom est le seul argument dont la valeur revient au joueur.

**Test** : `a_name_java_would_truncate_is_refused_instead_of_stored_short` (25 passe, 26 refuse).

### D5 — `here` n'est pas `home`, et le module le laissait croire *(gardé, déclaré)*

Trois aspects du même mot, à ne pas confondre :

| | Java | Le port |
| --- | --- | --- |
| mot | `home` (`CommandHomeTeleport.java:43`) | `here` |
| destination | la colonie que le joueur **possède** (`TeleportHelper.java:70-80`) | l'option `@here` : la colonie où il se tient (`ColonyIdArgument.java:136-145`) |
| interrupteur | `canPlayerUseHomeTPCommand` (`:27`, défaut `false`, `ServerConfiguration.java:154`) | le même |
| rang | **aucun** (`IMCCommand`, `:15`, `:23-34`) | `Action::TeleportToColony` |

**Ce que j'ai corrigé** : rien sur la règle, et c'est un choix argumenté. Java n'a **pas** de
`colony here` ; sa commande `home` est sûre avec zéro rang parce qu'elle ne mène qu'à sa **propre**
colonie. Donner `Everyone` à `here` — qui mène à la colonie d'un autre — ouvrirait l'hôtel de ville
de n'importe qui : ce serait fidèle au texte de `home` et infidèle à son effet. Le bit
`TeleportToColony` (Friend l'a, un inconnu ne l'a pas) est donc la règle du port pour une commande
du port.

**Ce que j'ai écrit** : le doc de `tail()` (`mod.rs`) et le doc de la spec disent les trois lignes
ci-dessus, et que l'équivalent Java le plus proche de `home` est `tp @mine` — même destination (le
propriétaire est forcément manager), même défaut `false`. Ce n'est pas une équivalence de mot : un
joueur qui tape `/minecolonies colony home` en Java et `colony tp @mine` ici obtient la même chose.

**Ce que je n'ai pas fait** : renommer `here` en `home` ou changer sa destination. Les deux changent
`usages()`, cassent la fixture `wiring.rs:680` (qui appelle `here` sans argument) et laisseraient
`BadPosition` et son test sans rien à analyser. À trancher par le propriétaire du câblage.

### D6 — la console pouvait « se téléporter »

**Java.** `CommandTeleport.onExecute:43` et `CommandHomeTeleport.onExecute:33` passent par
`(ServerPlayer) sender` (et `:29` fait de même pour `(Player) sender` dans la branche « config
coupée »). Depuis la console, `getEntity()` est `null` : soit le cast tombe sur un
`ClassCastException`, soit — pour `homeTeleport(null)` —
`TeleportHelper.java:72` déréférence et lève une `NullPointerException`. Les deux sont rattrapées
par `IMCCommand.checkPreConditionAndExecute` (`:73-77`), journalisées, et la commande **rend 0
sans rien faire**.

**Ce que faisait le port.** `Actor::console()` a `op: true`, donc il passait toutes les clauses, et
`run` rendait `success = true` avec un `Effect::Teleport` que personne ne pouvait honorer : une
réussite qui ne déplace rien.

**Correction.** Garde explicite dans `run`, après le rang et la config (l'ordre de Java), avec
`Refusal::NotAPlayer`.

**Test** : `the_console_cannot_teleport_because_there_is_nobody_to_move` (`tp 7` et `here`).

### D7 — `list` ne demandait jamais la clause de source

**Java.** `CommandListColonies.build()` (`:141-142`) attache `checkPreConditionAndExecute`, dont la
précondition est `entity instanceof Player || hasPermission(4)` (`IMCCommand.java:87-90`).

**Ce que faisait le port.** `list` est la **seule** commande sans colonie : `id` vaut `None`, et
`run` n'appelait `authorize` que dans le bloc `if let Some(id)`. Une source permission 1 (bloc de
commande non opérateur) obtenait donc **un succès** sur `list`, alors que Java la refuse.

**Correction.** `rules::authorize_source`, appelé pour toutes les sous-commandes (et délégué depuis
`authorize`, pour ne pas dédoubler la règle).

**Test** : `a_source_that_is_neither_a_player_nor_an_operator_may_not_even_list` (refus et console
qui passe).

### D8 — l'interrupteur de config n'est pas lu au même endroit selon la commande

Voir P3. **Correction.** `Spec.config_first` (booléen, `true` seulement pour `delete` et `here`) et
un `run` réordonné : `delete`/`here` lisent la config **avant** de résoudre la colonie, les autres
après le rang. C'est mesuré : `CommandDeleteColony.checkPreCondition` (`:148-157`) et
`CommandHomeTeleport.onExecute` (`:27-31`) d'un côté ; `CommandColonyInfo.onExecute` (`:41`),
`CommandTeleport.onExecute` (`:35`) et `CommandAddOfficer.onExecute` (`:30`) de l'autre, tous
précédés par `IMCColonyOfficerCommand.checkPreCondition` (`:22-48`).

Le tableau de `run` (doc) donne les deux séquences. Différence observable : un joueur avec
`canPlayerUseDeleteColonyCommand = false` qui tape `delete 999 true true` lit désormais « This
command is disabled in the config. » et non « colonie 999 introuvable » — comme Java.

**Test** : `delete_and_here_read_the_config_before_they_look_the_colony_up` (les deux formes).

### D9 — `add` pouvait promouvoir un joueur déconnecté

**Java.** `CommandAddOfficer.java:48` :

```java
if (context.getSource().getServer().getPlayerList().getPlayer(profile.getId()) == null)
{
    context.getSource().sendSuccess(() -> Component.translatable(COMMAND_PLAYER_NOT_FOUND, …), true);
    return 0;
}
```

Un nom que le cache connaît ne suffit pas : le joueur doit être **connecté**. Et un nom que
**personne** ne connaît ne produit même pas ce message — `GameProfileArgument` rend une liste vide,
`profile` est `null`, `:48` lève une NPE, `IMCCommand.java:73-77` l'avale et rend 0 **en silence**.

**Ce que faisait le port.** `Fleet::player` répondait sur l'annuaire de noms, et `apply` écrivait le
rang : le port **promouvait un joueur absent**, ce que Java refuse, et écrivait donc là où Java
n'écrit rien.

**Correction.** `Fleet::with_online` / `Fleet::is_online` (un `Option<BTreeSet<u128>>` : `None` =
« l'appelant ne l'a pas dit », ce qui n'est pas « personne »), et la règle dans `run` avant
`apply`. `Some(false)` refuse, `None` laisse passer : une flotte qui ne déclare pas son effectif ne
peut pas appliquer la règle, et le module le dit au lieu de refuser tout le monde ou d'inventer un
effectif vide.

**Tests** : `a_known_but_disconnected_player_is_not_granted_a_rank`,
`the_online_roster_is_unknown_until_the_caller_declares_it`.

**Reste ouvert** : le câblage (`wiring.rs:99`) ne remplit pas l'effectif, donc la règle est inerte en
jeu tant qu'il ne le fait pas. C'est `MANQUANT.md` §3.

### D10 — vingt et une citations fausses, et deux phrases qui l'étaient aussi

Une règle sans sa bonne ligne n'est pas sourcée. Corrigées :

| Où | Avant | Après | Ce que la ligne citée dit vraiment |
| --- | --- | --- | --- |
| `mod.rs` (en-tête) | `EntryPoint.java:42-68` | `:42-66` | le sous-arbre `colony` s'arrête à `:66` ; `:67-68` sont le blanc et le commentaire du sous-arbre suivant |
| `mod.rs` (`Subcommand`) | « in the order the tree lists them » | ordre du port, dit comme tel | l'arbre a 24 nœuds, `info` est le 15ᵉ (`:42-66`) |
| `mod.rs` (`MissingSubcommand`) | `CommandTree.java:60-68` | `:27` + `:60-67` + `IMCCommand.java:23-26` | `:60-67` est `build()` ; le littéral sans exécuteur est créé `:27` |
| `mod.rs` (`UnknownColony`) | une seule phrase | les **deux** de Java | `:110-113` pour un numéro, `:32-33`/`:123`/`:142` pour les quatre autres |
| `mod.rs` (`UnknownPlayer`) | `CommandAddOfficer.java:47-52` | `:48-53` | le test est `:48`, le message `:51`, le `return 0` `:52` |
| `mod.rs` (`tail`, `rename`) | `CommandSetRank.java:101` | `:95` | `:101` est un `builder.suggest` ; le `greedyString()` est `:95` |
| `mod.rs` (`tail`, `list`) | `CommandListColonies.java:139-143` | `:142` | `:139-143` est `build()`, `integer(1)` est `:142` |
| `mod.rs` (`tail`, `here`) | `ColonyIdArgument.java:140-150` | `:136-145` | `resolveValue` de `HereOption` |
| `mod.rs` (en-tête) | « ce crate n'enregistre pas encore `/colony` » | `crate::wiring`, `lib.rs:315-327` | le câblage existe |
| `rules.rs` (`Config`) | `ServerConfiguration.java:158` pour delete | `:159` | `:158` est `addOfficer`, `:159` est `deleteColony` |
| `rules.rs` (`Effect::Teleport`) | `TeleportHelper.java:140-195` | `:140-178` | le fichier fait 179 lignes |
| `rules.rs` (`Effect::Teleport`) | « `colony.getDimension()` (`Colony.java:917`) » | la forme **sauvegardée** `:917`, le getter `:1022` | `:917` est le `putString(TAG_DIMENSION, …toString())` |
| `rules.rs` (`Actor::console`) | `horizon-mod-vocab/…/command/mod.rs:40-44` | `:18-22` | `:40-44` est la source `Function` ; `Console` est `:18-22` |
| `rules.rs` (`authorize`, Expel) | `permissions.rs:311-315` | `:322-327` | `:309-315` est `may_invite` ; `NotAMember` est `:323-325` |
| `rules.rs` (`town_hall`) | « `NbtTagConstants.java:140` stores the building's type path » | `AbstractBuilding.java:379` + `ModBuildings.java:37` | `:140` est la **clé** `type`, pas la valeur : la valeur est `getBuildingType().getRegistryName().toString()`, donc `minecolonies:townhall` |
| `rules.rs` (`teleport_target`) | `TeleportHelper.java:140-160` | `:142-153` | le choix mairie/centre |
| `syntax.rs` (`ColonyRef::Id`) | « `getColonyByWorld(id, level)` (`:175-202`) » | la valeur `:191-195`, la recherche `:107` | `ColonyIdOption` ne fait que parser |
| `syntax.rs` (`boolean`) | « both … `:200-204` » | buildings `:199-203` (et `:206-217` pour les suggestions), confirm `:59` | les deux ne passent pas par le même argument |
| `syntax.rs` (`position`) | `command/mod.rs:88-92` | `:92-100` | `:88-92` sont `Players`/`Item` ; `~`/`^` sont documentés `:92-100` |
| `reply.rs` (doc de `info`) | « The four lines of `info` » | les cinq de Java, deux manquantes | `CommandColonyInfo.java:48-61` imprime 5 lignes + une conditionnelle |
| `reply.rs` (`list`) | `:63-91` | `:63-82` | l'arithmétique s'arrête à `:82` ; `:86-93` est la tranche |

### D11 — les lignes que Java stylise et que le port laissait plates (voir P2)

**Java.** `CommandColonyInfo.java:53-55` : coordonnées en vert. `CommandListColonies.java:101-120` :
la ligne d'une colonie lance `/minecolonies colony info <id>` (`:37`), la partie « Coordinates » est
**or et gras** et lance `/minecolonies colony teleport <id>` (`:29`), le pied a deux boutons or/gras
qui lancent `/minecolonies colony list <page>` (`:28`), avec `max(1, page-1)` et
`min(page+1, count/9 + half)` (`:81-82`). `CommandDeleteColony.java:99-113`, `:130-143` : les
réponses sont des boutons **gras**, `DARK_GREEN` pour garder / `DARK_RED` pour détruire, `DARK_RED`
pour confirmer, et la phrase des deux invites est `GRAY` ; le clic ajoute le booléen à la ligne tapée
(`createClickEvent`, `:70-73`).

**Correction.** Tout cela est reproduit avec `TextStyle` (`styled`, `button` dans `reply.rs`), y
compris les numéros de page du pied, que le module calculait déjà et jetait.

**Tests** : `the_coordinates_of_info_are_green_and_nothing_else_is`,
`the_list_lines_click_and_the_footer_carries_the_pages_java_computes`,
`the_delete_answers_are_coloured_buttons_that_type_their_own_answer`.

---

## 3. Les cinq divergences gardées, et pourquoi

### K1 — le port parle là où Java se tait

Un nom inconnu de `addOfficer` fait lever une NPE à Java (`CommandAddOfficer.java:48`), avalée par
`IMCCommand.java:73-77` : le joueur ne lit rien. Le port nomme la règle (`UnknownPlayer`). C'est une
décision du port entier, portée par `reply.rs` : un correctif local rendrait l'arbre `citizens`
muet et celui-ci bavard pour la même règle.

### K2 — une seconde ligne après la phrase de Java

`Refusal::DisabledInConfig` rend d'abord **la** phrase de Java (`:471`, sans argument) puis une
ligne du port qui nomme l'interrupteur. Le refus nommé porte l'information sans déformer la phrase.
Même convention que `citizen_admin` (son K2).

### K3 — pas de diffusion

Java envoie `sendSuccess(…, true)` partout dans ce sous-arbre ; le vocabulaire de réponse n'a que le
demandeur (`CommandResult.feedback`, `command/mod.rs:199-208`). `MANQUANT.md` §6.

### K4 — un nom de joueur inconnu, deux phrases selon l'endroit

`UnknownPlayer` sert deux sites Java : `CommandAddOfficer.java:51` (« Player %s could not be
found. ») et `ColonyIdArgument.PlayerNameOption` (`:248`, phrase **vanille**
`argument.player.unknown`). Le variant est le même ; le texte rendu est celui de la commande, et
`@here`/uuid/nom passent par `UnknownColony` — donc par `NO_COLONY_HERE` (`:393`). Un joueur qui
tape `colony info Zoe` lit donc « There is no colony here » là où Java lit « Unknown player ». Non
corrigé : il faudrait distinguer les deux sites dans le type (`RAPPORT_AUDIT.md` de
`citizen_admin`, K4, soulève le même point).

### K5 — `add` peut rétrograder le propriétaire

`Permissions.addPlayer(GameProfile, Rank)` retire l'entrée et la remplace **sans garde sur
l'ownership** (`Permissions.java:854-868`) : `addOfficer <owner>` rétrograde le propriétaire, qui
n'est alors plus trouvable (`getOwner()` / `owner()`). Comportement de Java, reproduit tel quel et
désormais commenté sur `apply`.

---

## 3 bis. Comment chaque constante est sourcée

Le port ne porte pas de champ `source` sur ses constantes (aucun module du crate n'a cette
convention) : la ligne Java est le **doc-comment immédiatement au-dessus**, et chaque constante
nouvelle ou revue ici en a un :

| Constante | Où | Source citée |
| --- | --- | --- |
| `MAX_NAME_LENGTH = 25` | `syntax.rs` | `TownHallRenameMessage.java:17-18`, `:38`, `:56` |
| `PER_PAGE = 9` | `reply.rs`, `list()` | `COLONIES_ON_PAGE`, `CommandListColonies.java:38` |
| les 13 `key::…` | `reply.rs` | `CommandTranslationConstants.java:<ligne>` + `manual_en_us.json:<ligne>` |
| `SPECS[8]` | `mod.rs` | trois à cinq lignes Java par entrée (autorité, porte, ordre) |

Les quinze `port_key::…` n'ont **pas** de source Java et ne prétendent pas en avoir : leur
doc-comment dit pourquoi la ligne est du port (commande inventée, refus nommé, ou détail ajouté
après la phrase de Java).

---

## 4. Ce que je n'ai pas pu vérifier

1. **Aucune compilation, aucun test lancé.** La mission l'interdit (deux compilations simultanées
   ont gelé l'hôte le 13/11). La seule chose que j'ai exécutée est
   `rustfmt --check --edition 2021 <fichier>` sur les quatre fichiers : c'est un **parse**, pas un
   build (aucun `target/`, le verrou de compilation n'est pas pris, rien n'est écrit) — il garantit
   que les fichiers sont du Rust syntaxiquement valide, et que mes ajouts ne dégradent pas le
   formatage existant (mêmes écarts qu'avant : 7, 9, 3 et 2, identiques à `git show HEAD:`).
   La commande que j'aurais lancée, elle :

   ```sh
   ssh deb '/home/zaccou/bin/port-check commands'
   ```

   ce qui est exactement `cd ~/opencode-server/workspace/port-minecolonies && cargo test` sous le
   verrou global. **Tout ce rapport est donc à rejouer par la compilation** : une erreur de type
   est possible, notamment sur `Text`/`TextStyle` dans les nouveaux tests de style.
   Le premier passage a rendu exactement une erreur, cinq fois (`E0618`, deux aides de test
   homonymes d'un local) — corrigé, voir §6.
2. **La formulation exacte de Brigadier** (argument manquant, en trop, mauvais type) : Java les
   laisse au dispatcher, et je n'ai pas lancé de serveur.
3. **La casse des noms de joueurs.** `Fleet::player` compare sans tenir compte de la casse, en
   s'appuyant sur le fait que le cache de profils de vanilla est indexé en minuscules. Je n'ai pas
   la source de vanilla dans cet arbre : c'est une connaissance, pas une mesure. Si c'est faux,
   `addOfficer Bo` et `addOfficer bo` cesseraient d'être le même joueur.
4. **`ArgumentType`/`GameProfileArgument` pour un nom ambigu.** Java rend une liste et prend le
   premier (`CommandAddOfficer.java:41`), le port n'a qu'un nom → un uuid. Non modélisé.
5. **`findAround`** (`TeleportHelper.java:157-161`) : la règle « un espace de deux blocs d'air dans
   un rayon de 5 » n'est pas simulable ici ; `Effect::Teleport` en fait une obligation de l'hôte,
   pas une règle du module.
6. **`is_town_hall` sur de vraies sauvegardes.** Je n'ai comparé que les deux écritures contre la
   source Java (`AbstractBuilding.java:379`, `ModBuildings.java:37`) : la fixture du port écrit
   `minecolonies:blockhuttownhall`, qui est le **bloc**, et aucun fichier de sauvegarde réel n'a été
   lu pour dire laquelle des deux un serveur écrit.
7. **Le rendu visuel** des styles (couleurs `dark_green`/`gray`, clics) : vérifié par assertion sur
   les champs de `TextStyle`, pas à l'écran.

### 4.1 — Ce que la compilation va casser, hors de mon dossier

`src/wiring.rs:708` affirme `assert_eq!(told, ["Teleported to Bridgewater"]);`. Deux de mes
corrections l'atteignent :

- **D1** : la phrase de Java est « Teleporting you to colony Bridgewater. » (`manual_en_us.json:419`) ;
- **D6** : la fixture envoie `here` depuis `CommandSource::Console` (`wiring.rs:689-691`), et Java
  refuse une téléportation sans joueur (`CommandHomeTeleport.java:33` → NPE dans
  `TeleportHelper.java:72`, avalée `IMCCommand.java:73-77`). La réponse devient
  « Only a player can run this command ».

Patch minimal attendu de son propriétaire (je n'ai pas le droit d'écrire dans `wiring.rs`) — la
seconde forme est la bonne, parce que la commande n'a de sens que pour un joueur, et parce qu'elle
exerce aussi la phrase de D1 :

```rust
// a) garder la source console et lire le refus (le test perd son sujet :
//    il ne prouve plus qu'une commande de colonie répond depuis le record) :
assert_eq!(told, ["Only a player can run this command"]);
// b) donner un joueur à la source, qui est ce que la commande attend :
let source = CommandSource::Player {
    player: mod_api::__private::game::player_ref(
        mod_api::EntityRef::new(mod_api::WorldEpoch::new(1), 100),
        OWNER,
    ),
    // `Owners` et non `All` : `Config::default()` laisse
    // `canPlayerUseHomeTPCommand` à `false` (`ServerConfiguration.java:154`),
    // donc un joueur non-opérateur lirait « This command is disabled in the
    // config. » avant d'atteindre le record.
    permission: PermissionLevel::Owners,
};
assert_eq!(told, ["Teleporting you to colony Bridgewater."]);
```

Le commentaire de `wiring.rs:676-678` (« The console runs at level 4, which is what a stock server
gives `here` ») va avec : un console ne peut pas être la source d'une téléportation.

Le reste de `wiring.rs` est intact : `usages()` (10), `Effect::Delete { buildings }` (D-renommage
non fait, §5), `Fleet::new`/`with_name`, `reply::render`, `actor`, `words` ne changent pas de
signature.

### 4.1 bis — `src/wire_commands/mod.rs:180` : une phrase que Java n'écrit pas

Le test `a_command_where_no_colony_stands_is_refused_and_the_access_names_why` attend
`["There is no colony @here"]`. **Java n'écrit jamais cela** : `ColonyIdArgument.java:32-33`
construit `ERROR_UNKNOWN_COLONY` avec un `Component.translatable` **sans argument**, et
`manual_en_us.json:393` dit `"There is no colony here"` — pas de `%s`. Le mot `@here` n'entre dans
aucune ligne de Java : l'option qui a échoué est portée par le refus typé, pas par la phrase.

Correction (une ligne, dans son dossier) :

```rust
assert_eq!(text(&answer.lines), ["There is no colony here"]);
```

La même phrase est citée par le doc d'en-tête du module (`wire_commands/mod.rs:6-7` : « the command
then says "there is no colony @here" ») : les deux endroits vont ensemble.

Le test garde tout son sens : sa seconde assertion dit déjà où l'information vit — « the access says
the rule; `commands` says the sentence » — et `AccessRefusal::NoColonyHere { at }` porte la position
tandis que `Refusal::UnknownColony { reference: "@here" }` porte l'accès pour un journal. Le
sous-arbre voisin, lui, affirme déjà cette phrase pour la même clé (`citizen_admin/reply.rs:1058`) :
sans ce correctif, les deux arbres impriment deux textes différents pour
`com.minecolonies.command.argument.colony.unknown`.

**Si le contrat du câblage exige que l'accès soit nommé dans le texte**, la seule forme fidèle est
une **seconde** ligne (la phrase de Java n'a pas de place pour lui), comme pour
`Refusal::DisabledInConfig` : je peux l'ajouter dans `reply.rs` — mais il faudra alors que les deux
tests attendent deux lignes, et le sous-arbre `citizens` resterait à une ligne pour la même clé.

### 4.2 — Ce qui a changé ailleurs pendant l'audit, et qui rend deux phrases périmées

Pendant que ce dossier était relu, `src/manager/` est apparu (claims + index) : il porte exactement
ce que `MANQUANT.md` §5 décrivait comme absent (`Manager::owner_at`, `colonies()`, `record(id)`,
`record_in(dim, id)`, `ClaimBook`). J'ai donc réécrit cette entrée et le doc de `Fleet` pour dire
l'état vrai : **le gestionnaire existe, c'est la flotte qui n'est pas encore remplie depuis lui.**

Deux phrases restent périmées, dans des fichiers que je n'ai pas le droit de corriger :

- `wiring.rs:36-40` : « **No index.** Nothing enumerates the colonies of a world » — `src/manager/`
  en fournit un ;
- `wiring.rs:99` : `Config::default()` en dur, donc les cinq interrupteurs de `server.toml` ne sont
  jamais lus — un serveur qui active `canPlayerUseDeleteColonyCommand` en jeu ne verra pas la
  commande s'ouvrir.

---

## 5. Les deux renommages que je n'ai pas faits, et pourquoi

### 5.1 `Effect::Delete { buildings }` — le champ qui ne dit pas ce que `true` fait

**Le défaut.** L'argument de Java s'appelle littéralement `keep / delete buildings`
(`CommandDeleteColony.java:44`) et sa variable locale `deleteBuildings` (`:164`) : `true` **détruit**
les bâtiments. Le port l'appelle `buildings` — un champ qui se lit comme « il y a des bâtiments »,
et dont `true` veut dire « supprime-les ». C'est le défaut « argument renommé qui masque la
sémantique réelle ».

**Pourquoi je ne l'ai pas renommé.** `src/wiring.rs:419` déstructure `Effect::Delete { buildings, .. }`
et `wiring.rs:526` nomme l'argument `"buildings"`. Renommer demande donc **deux** fichiers, et
`wiring.rs` n'est pas dans ma zone d'écriture. Ce que j'ai fait à la place : la sémantique est
écrite sur le champ (`rules.rs`, `Effect::Delete`), sur `ColonyCommand::Delete`, et sur la ligne
d'usage (`mod.rs`, `tail()`), avec les trois lignes Java.

### 5.2 `here [pos:block_pos]` — l'argument que Java appelle `location`

`CommandArgumentNames.java:15` : `POS_ARG = "location"`. Le port écrit `pos`, dans la ligne d'usage
**et** dans `wiring.rs:192`. Même raison, même conclusion : deux fichiers, donc rapporté. Le nom
complet serait de toute façon celui d'une extension du port (D5).

---

## 6. Les tests touchés

Avant : **32** (8 + 7 + 8 + 9). Après : **47** (14 + 12 + 11 + 10). Aucun test supprimé ; une
attente fausse contre le Java a été remplacée par son nom et son attente justes, en citant la ligne
qui la tranche.

**Deux aides de test renommées après un retour de compilation.** La première compilation a rendu
`E0618: expected function, found commands::rules::Fleet`, cinq fois : cinq tests écrivaient
`let mut fleet = fleet();` puis rappelaient `fleet()` plus loin dans le **même** corps, où la liaison
locale masque la fonction. Le correctif ne répare pas les cinq cas mais la classe : les deux aides
s'appellent désormais `bridgewater()` (`mod.rs`, la colonie du même nom) et `rules_fleet()`
(`rules.rs`), donc plus aucun local ne peut masquer un appel. Cinq sites touchés :
`an_officer_hands_out…`, `an_officer_may_rename…`, `a_known_but_disconnected…`,
`delete_and_here_read_the_config…`, `info_reads_the_rank…` (le second appel y est
`let mut closed/everyone/again = bridgewater()`).

| Fichier | Test | Ce qui change |
| --- | --- | --- |
| `mod.rs` | **`an_officer_hands_out_the_officer_rank_and_a_friend_may_not`** | **nouveau** (remplace un test dont l'attente était fausse, D2) |
| `mod.rs` | **`an_officer_may_rename_his_colony_and_a_friend_may_not`** | **nouveau** (D3) |
| `mod.rs` | **`a_known_but_disconnected_player_is_not_granted_a_rank`** | **nouveau** (D9) |
| `mod.rs` | **`a_source_that_is_neither_a_player_nor_an_operator_may_not_even_list`** | **nouveau** (D7) |
| `mod.rs` | **`the_console_cannot_teleport_because_there_is_nobody_to_move`** | **nouveau** (D6) |
| `mod.rs` | **`delete_and_here_read_the_config_before_they_look_the_colony_up`** | **nouveau** (D8) |
| `mod.rs` | **`info_reads_the_rank_before_the_config_and_the_colony_before_both`** | **nouveau** (D8, l'autre forme) |
| `mod.rs` | `an_owner_walks_the_guided_delete_and_only_the_last_true_deletes` | `[keep]`→`[Keep]`, et la phrase de `:420` au lieu de « Bridgewater was deleted » (D1) |
| `mod.rs` | `a_friend_may_list_the_colonies_and_teleport_home` | inchangé dans son attente, mais vérifié contre D5 : le Friend porte bien `TeleportToColony` |
| `reply.rs` | **`the_delete_answers_are_coloured_buttons_that_type_their_own_answer`** | **nouveau** (D11) |
| `reply.rs` | **`the_coordinates_of_info_are_green_and_nothing_else_is`** | **nouveau** (D11) |
| `reply.rs` | **`the_list_lines_click_and_the_footer_carries_the_pages_java_computes`** | **nouveau** (D11) |
| `reply.rs` | **`every_java_key_carries_javas_own_english`** | **nouveau** (D1) |
| `reply.rs` | **`a_config_refusal_says_javas_sentence_then_names_the_switch`** | **nouveau** (D1/K2) |
| `reply.rs` | `the_delete_prompt_names_both_answers_and_the_confirmation` | quatre attentes réécrites sur `manual_en_us.json:423-428` |
| `reply.rs` | `each_refusal_says_the_rule_that_fired` | deux phrases de colonie (numéro vs `@here`), `playernotfound`, et le cas config sorti dans son propre test |
| `reply.rs` | `a_teleport_add_and_rename_answer_with_the_values_they_used` | deux phrases de Java (D1) |
| `rules.rs` | **`a_source_is_a_player_or_level_four_and_nothing_else`** | **nouveau** (D7) |
| `rules.rs` | **`the_online_roster_is_unknown_until_the_caller_declares_it`** | **nouveau** (D9) |
| `rules.rs` | **`add_demotes_the_owner_because_java_has_no_guard_there`** | **nouveau** (K5, la règle de `Permissions.java:854-868`) |
| `rules.rs` | `javas_defaults_leave_colony_teleport_and_delete_to_operators` | renommé (l'`home` aussi est `false`) et les cinq lignes citées une par une |
| `syntax.rs` | **`a_name_java_would_truncate_is_refused_instead_of_stored_short`** | **nouveau** (D4) |

---

## 7. Si une seule chose devait être relue

**`src/wiring.rs:708`** (§4.1) : c'est le seul endroit où ma correction casse du code qui n'est pas
dans mon dossier, et c'est aussi la preuve que Java refuse une téléportation sans joueur.

Ensuite, dans l'ordre : D2 (`add`), D3 (`rename`) et D9 (l'effectif en ligne) — les trois touchent
**qui peut faire quoi**, et deux des trois refusaient ou accordaient quelque chose que Java fait
l'inverse.
