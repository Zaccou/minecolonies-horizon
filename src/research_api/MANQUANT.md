# Ce qui manque à cette API, et ce que chaque manque coûte

Dix-neuf entrées, chacune avec la mesure qui la justifie. Une entrée **n'est pas** une note d'intention :
c'est une chose que le port ne peut pas exprimer, ou qu'il exprime autrement, avec l'endroit exact où la
différence se paie.

---

## 1. La table est compilée : `Tree::parse` exige `&'static str`

`research::tree::Tree::parse(table: &'static str)` (`src/research/tree.rs:290`), parce que `TABLE` est une
constante `&'static str` et que `Research` stocke ses champs en `&'static str` (`tree.rs:124-136`).

**Conséquence.** `research_api::build::Provider::table()` rend une `String` qui **ne peut pas** être lue par
`Tree::parse`. Le test de non-régression du fournisseur compare donc son rendu à `TABLE` ligne à ligne
(`build.rs`, `every_shipped_row_round_trips`), et non en rechargeant ce qu'il produit.

**Coût.** Un appelant qui génère une recherche à l'exécution (data pack) ne peut pas la charger : il faut
soit `Box::leak`, soit une variante `parse_owned(&str)` de la table. La deuxième est le vrai correctif et
demande de passer les champs de `&'static str` à `String` (ou `Cow<'static, str>`) — 217 lignes de
données, 8 champs.

## 2. L'enregistrement ne rend pas sa branche ni sa profondeur

`Progress` stocke `Local { branch, depth, state, progress }` avec `struct Local` **privé**
(`src/research/progress.rs:112-124`), et n'expose que `state`, `is_finished`, `progress_of`,
`branch_ceiling`.

**Conséquence.** `ILocalResearch.getBranch()` (`api/research/ILocalResearch.java:37`) et `getDepth()`
(`:44`) ne peuvent pas être rendus depuis l'enregistrement ; `local::Running::target()` rend la lecture de
la **ligne** de la table. `LocalResearch.research` compare à `getBranchData(this.branch).getBaseTime(this.depth)`
(`core/research/LocalResearch.java:61`), c'est-à-dire aux valeurs **de l'enregistrement**.

**Coût.** Une sauvegarde dont la ligne a bougé de branche ou de profondeur entre deux versions affichera
une cible fausse dans la barre de progression (elle finira quand même au bon moment : `Progress::advance`
utilise `branch::ticks_of(&local.branch, local.depth)`, `progress.rs:378`). Le correctif est un accesseur
`Progress::record_of(id) -> Option<(branch, depth, state, progress)>`.

## 3. Pas de registre d'items : un coût de réinitialisation non vérifiable

`getResearchResetCosts` lit `ForgeRegistries.ITEMS.getValue(...)` et **saute** une entrée dont l'item est
inconnu (`core/research/GlobalResearchTree.java:317-323`). Le port n'a pas de registre d'items — `ItemName`
sait valider un identifiant (`src/inventory/stack.rs:39-49`) mais pas dire si `minecolonies:ancienttome`
existe.

**Conséquence.** `global::parse_reset_cost` garde l'identifiant sans le valider, et ne saute rien.

**Coût.** Une faute de frappe dans `researchresetcost` devient un prix d'annulation qui ne se paie jamais
(le joueur n'a pas l'item, donc l'annulation est refusée plus loin par `Cost`), au lieu d'être ignorée
comme en Java. Le correctif est un registre d'items côté hôte (`Host`), qui n'est pas dans l'API du SDK.

## 4. Pas de parseur NBT textuel : le tag du prix d'annulation reste du texte

Java fait `new ItemStorage(stack, false, false)` avec `stack.setTag(TagParser.parseTag(tag))`
(`GlobalResearchTree.java:328`). Le port garde `{…}` brut dans `global::ResetCost::tag`.

**Conséquence.** `ResetCost::ignores_nbt()` dit si le tag compte, mais comparer deux stacks **avec** NBT
n'est pas possible ici.

**Coût.** Aucun pour les 217 recherches livrées (aucune n'a de prix d'annulation avec NBT : la config
livrée est `minecolonies:ancienttome:1`, sans accolade). Le jour où un serveur configure
`minecraft:diamond_sword{Enchantments:[…]}`, le port sait lire le prix mais pas le prélever.

## 5. Pas de configuration serveur

Trois valeurs de `ServerConfiguration.java` sont des entrées, pas des constantes :

| valeur | où | ce qu'elle décide |
| --- | --- | --- |
| `researchresetcost` | `:147` | le prix d'une annulation (`global::reset_costs`) |
| `researchCreativeCompletion` | `core/research/LocalResearchTree.java:154` | un joueur créatif termine aussitôt |
| `researchDebugLog` | `ResearchListener.java:249` | bavardage du chargement |

**Conséquence.** `global::reset_costs(config)` prend la liste en argument ; le port ne lit aucun fichier.

**Coût.** Un serveur qui change le prix doit le passer à l'appel. Le reste est déjà dans
`manager_06::autostart` (créatif) et ne concerne pas cette API.

## 6. Pas de NBT sur un stack : les deux règles d'appariement demandent un avis

`isPlayerResearchMatch` lit `stack.isEmpty()`, `stack.getItem()`, `stack.isEnchanted()` et
`stack.hasCustomHoverName()` (`IGlobalResearch.java:205-220`). Le port n'a pas de composants
d'item — `crate::inventory::Stack` est « un item et un compte positif, et rien d'autre »
(`src/inventory/stack.rs:62-64`).

**Conséquence.** `accepts::Stack` porte les quatre faits, et **l'appelant répond** des deux derniers.

**Coût.** Une erreur de l'appelant (dire « non enchanté » à tort) fait payer au joueur un objet qu'il
voulait garder. Le correctif est un accès aux composants d'un stack dans l'API du SDK.

## 7. Pas de `ResourceLocation` : quatre branches, pas de branche de data pack

`IGlobalResearchTree.getBranchData(id)` **construit** une branche par défaut pour un id inconnu
(`GlobalResearchTree.java:156-166`, `GlobalResearchBranch(id)` → `base-time` 1.0, `sortOrder` 1000). Le
port a un `enum Branch` à quatre variantes (`src/research/branch.rs:38-43`) et `global::branches()` rend
les quatre.

**Conséquence.** Une branche ajoutée par un data pack n'est pas représentable, et `Tree::parse` la refuse
(`LoadError::UnknownBranch`).

**Coût.** Un data pack qui ajoute une branche ne peut pas être porté. Ce n'est pas une régression : le
port assume 217 recherches figées, et le dit.

## 8. Pas de réseau : `GlobalResearchTreeMessage` n'a pas de port

`sendGlobalResearchTreePackets` / `handleGlobalResearchTreeMessage` (`IGlobalResearchTree.java:158-166`,
`core/research/GlobalResearchTreeMessage.java`, 72 lignes) expédient 327 lignes de JSON au client à la
connexion. Le port n'a pas de client séparé : la table est la même des deux côtés.

**Conséquence.** Ces deux méthodes ne sont pas portées, et `mod.rs` le dit.

**Coût.** Nul ici ; total le jour où le port aura un écran (il lui faudra la même table, pas un message).

## 9. Pas de GUI : les libellés rendent des identifiants

`IResearchCost.getTranslatedName` joint `Item::getDescription` (`IResearchCost.java:33-40`) et
`TagItemCost` rend une clé de traduction (`:84-87`). Le port joint des **identifiants**
(`registry::cost_label`) ou rend la **clé** (`registry::tag_label`).

**Coût.** Rien côté décision ; le module d'écran devra traduire.

## 10. Le fournisseur écrit du texte, pas des fichiers

`AbstractResearchProvider` est un `DataProvider` : il écrit les 327 fichiers JSON à `runData`
(`:75-136`). Le port rend une ligne de `TABLE`.

**Coût.** Aucun pour la décision ; il n'y a pas de datagen dans un mod Horizon, et `Provider::table()`
suffit à un outil externe.

## 11. Une instance d'effet ne se sauvegarde pas

`IResearchEffect.writeToNBT` écrit `id`, `desc`, `subtitle`, `effect` et `display`
(`GlobalResearchEffect.java:136-145`). Le port stocke `(effect, level)` et recalcule la force par
`EffectCategory::strength` (`src/research/effect.rs:90-102`).

**Coût.** Un enregistrement d'effet tel que le réseau de Java le transporte n'existe pas ici. Il n'en a
pas besoin : `Progress::to_compound` écrit l'état des recherches, et les effets se reconstruisent
(`progress.rs:420-424`).

## 12. Le `remove` de data pack n'a pas d'équivalent

`setRemove` (trois formes, `AbstractResearchProvider.java:656-689`) et `parseRemoveResearches`
(`ResearchListener.java:482-530`) existent parce qu'un fichier JSON peut en remplacer un autre. Une table
compilée n'a pas d'empilement.

**Conséquence.** `Provider::remove` refuse avec un nom (`minecolonies:research-api/remove-unsupported`) et
la raison.

## 13. Les icônes ne sont pas dans l'encodage

`setIcon` a quatre surcharges et douze des 217 icônes livrées portent un compte
(`minecraft:feather:3`, `minecolonies:blockhutcitizen:100`). `Row::render` n'écrit pas d'icône : elle ne
change aucune décision.

**Conséquence.** `build::Icon` / `parse_icon` existent pour un appelant qui dessine, et le round-trip ne
les couvre pas.

## 14. `getResearchResetCosts` rend des `ItemStorage`, pas des `ItemStack`

Java valide : item inconnu → sauté ; tag illisible → entrée jetée (`:331-335`). Le port rend
`Result<Vec<ResetCost>, ApiError>` : **la première ligne illisible arrête tout**.

**Justification.** Un prix d'annulation silencieusement à zéro est une annulation gratuite ; une erreur
nommée au chargement est préférable. C'est une divergence assumée, pas un oubli.

## 15. `IGlobalResearch.canResearch`/`hasEnoughResources` restent des booléens ailleurs

Ces deux méthodes (`IGlobalResearch.java:27`, `:43`) sont portées **sous forme de refus nommés** dans
`src/research/gate.rs` (`may_begin`, `may_start`). L'API ne les redéclare pas : deux réponses à une
question, c'est une de trop.

**Conséquence.** Un appelant qui veut la réponse booléenne fait `gate::may_start(...).is_ok()`.

## 16. Le tri des effets et l'ordre des recherches en cours ne sont pas ceux de Java

`getResearchInProgress` copie les valeurs d'une `HashMap` (`LocalResearchTree.java:124-128`) et
`getResearchForEffect` rend un `HashSet` (`GlobalResearchTree.java:138-142`) : deux ordres non définis.
Le port rend l'ordre stable de son `BTreeMap` / de sa table.

**Coût.** Aucun : un ordre stable est un sur-ensemble utilisable de ce que Java garantit (rien).

## 17. `hasCompletedResearch` et `isComplete` font deux choses, et une seule est un ensembliste

`hasCompletedResearch(id)` rend **vrai** pour un id que l'arbre ne tient pas (`LocalResearchTree.java:74-85`),
`isComplete(id)` rend **faux** (`:107-111`). Les deux sont portés (`local::has_completed`,
`local::is_complete`) parce que les deux sont appelés et que la différence est une politique de data pack,
pas un bug. Rien ne manque ; l'entrée est ici pour que personne ne « corrige » l'un en l'autre.

## 18. Aucun accès à `IGlobalResearch.getName()`/`getSubtitle()`

Les noms sont des `TranslatableContents` (`IGlobalResearch.java:60-73`) — du texte de `lang` que le port ne
possède pas (`assets/` n'est pas dans ce dossier). La table garde le flag `hidden` et rien du nom : la
seule entrée stable est l'id.

## 19. Pas de `getResearch(id)` « premier trouvé » à reproduire

`getResearch(id)` parcourt les branches d'une `HashMap` (`GlobalResearchTree.java:65-76`) et rend la
première qui tient l'id. Le port refuse deux lignes pour un id (`LoadError::DuplicateId`) : `lookup_any`
est donc `Tree::get`, et une ligne par id rend les deux lectures identiques. Rien ne manque tant que la
duplication reste refusée ; le jour où elle serait admise, `lookup_any` devrait rendre une liste.
