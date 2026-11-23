# Audit de fidélité de `src/persistence` contre le Java de MineColonies

Date : 23/11/2026. Périmètre : `src/persistence/` (5 fichiers Rust, 3 170 lignes avant cet audit,
3 744 après). Java de référence :
`/workspace/minecolonies-src/src/main/java/com/minecolonies/` —
`core/colony/Colony.java`, `core/colony/permissions/Permissions.java`,
`core/colony/managers/{CitizenManager,RegisteredStructureManager,WorkManager,VisitorManager,EventManager,StatisticsManager,EventStructureManager}.java`,
`core/colony/events/raid/RaidManager.java`, `core/colony/CitizenData.java`,
`core/research/{LocalResearchTree,LocalResearchFactory}.java`,
`api/colony/requestsystem/StandardFactoryController.java`,
`api/util/constant/{NbtTagConstants,ColonyConstants,SerializationIdentifierConstants}.java`
et `api/research/util/ResearchConstants.java`.

**Ce que cet audit devait rendre.** Un état des lieux mécanique, pas un avis :
chaque clef écrite doit être relue, chaque clef relue doit être écrite, et une clef inconnue doit
être refusée par son nom. Les règles sont maintenant des tests
(`format::every_row_names_a_key_the_matcher_recognises`,
`mod::every_documented_row_is_a_path_a_save_contains`,
`mod::every_path_a_save_contains_is_a_documented_row`, trois tests de refus par nom, deux de
comptage et trois de relecture de rang), et non des phrases.

**État de vérification.** Compilé et testé : `cargo test --lib persistence` rend **78 tests verts,
0 rouge** (module seul ; 122 avec `wire_persistence`, qui consomme ce format). La mesure a été
faite dans un arbre **isolé** — `git archive HEAD` + ce dossier, sous le verrou partagé
`/tmp/horizon-build.lock` — parce que l'arbre de travail était cassé par des modules en cours
d'écriture chez d'autres agents (`src/rs_management`). Les deux rouges de la première passe sont
traités au §7, avec la ligne Java qui les tranche.

---

## 0. La correction `research` de l'audit précédent est juste — vérifiée ligne par ligne

L'audit précédent avait réécrit le format de `research` (`src/research/RAPPORT_AUDIT.md` §1.1) :
une **enveloppe par enregistrement** (`NType` + `Data`), et des `id`/`branch` **namespacés**.
Vérification contre le Java, en trois lectures :

| Affirmation du port | Java ouvert | Verdict |
| --- | --- | --- |
| `research` est un compound à la racine, produit par le manager | `Colony.java:960-962` : `researchManager.writeToNBT(researchManagerCompound); compound.put(TAG_RESEARCH, …)` | conforme |
| dedans, une liste sous `researchTree` | `LocalResearchTree.java:344-356` : `compound.put(TAG_RESEARCH_TREE, researchList)` ; `ResearchConstants.java:20` : `TAG_RESEARCH_TREE = "researchTree"` | conforme |
| chaque élément est `{NType: short, Data: compound}` | `StandardFactoryController.java:262-270` : `putShort(NEW_NBT_TYPE, factory.getSerializationId())` puis `put(NBT_DATA, factory.serialize(…))` ; clés `:30-31` | conforme |
| `NType` vaut 29 pour une recherche locale | `SerializationIdentifierConstants.java:37` : `LOCAL_RESEARCH_ID = 29` ; `progress.rs:148` : `TYPE_LOCAL_RESEARCH: i16 = 29` | conforme |
| `Data` porte `state, id, branch, progress, depth` | `LocalResearchFactory.java:46-56` : `TAG_STATE` (ordinal), `TAG_ID`, `TAG_BRANCH` (deux `ResourceLocation.toString()`), `TAG_PROGRESS`, `TAG_RESEARCH_LVL` ; `ResearchConstants.java:31-33`, `:48` (`TAG_RESEARCH_LVL = "depth"`) | conforme, noms et **ordre** des cinq champs |
| lecture : cinq champs dans `Data`, `state` ordinal qui jette s'il est inconnu | `LocalResearchFactory.java:60-72`, `ResearchState.values()[state]` à `:69` | conforme |

**Ce qui manquait encore, et que cet audit ferme.** `progress.rs::from_compound` lisait `Data` mais
**jamais `NType`** : un élément écrit par une autre fabrique (28 = `GLOBAL_RESEARCH_ID`,
`SerializationIdentifierConstants.java:36`) était lu comme une recherche locale, alors que Java
résout d'abord la fabrique (`StandardFactoryController.java:274-301`) et lèverait une
`ClassCastException` en recevant un `GlobalResearch` là où le flux attend un `ILocalResearch`.
Correction côté persistance (`mod.rs::read_research`, voir §2.5) : l'enveloppe est lue avant le
record.

---

## 1. Méthode

1. Relever dans les doc-comments et `MANQUANT.md` chaque affirmation « ce fichier écrit/relit
   telle clef », avec sa ligne Java, puis **ouvrir la ligne**.
2. Écrire le graphe des clefs d'un compound de colonie à partir du **code d'écriture** Java
   (`Colony.write`, `Permissions.savePermissions`, `RegisteredStructureManager.write`, et les
   managers qui écrivent dans la racine), et pas de la prose.
3. Confronter ce graphe à `format::KEYS` **dans les deux sens** (les deux tests existaient déjà et
   n'ont jamais été contournés) puis à ce que `read` **consomme réellement** — c'est le
   troisième sens, celui qui n'était pas testé, et c'est là que se trouvaient les écarts.
4. Une clef inconnue : décider, pour chaque compound, si le port en est le seul écrivain (refus
   possible par nom) ou si Java y écrit davantage (comptage, cf. §3).

---

## 2. Écarts corrigés

### 2.1 `ranks[].name` : écrit, jamais relu

`Permissions.savePermissions` écrit le nom du rang (`Permissions.java:568`) et `loadPermissions` le
relit pour **construire** le rang (`:344` : `final String name = rankCompound.getString(TAG_NAME)`),
puis `new Rank(id, 0L, name, isInitial, isColonyManager, isHostile)` (`:354`). Un serveur peut donc
renommer sa table de rangs, et Java le suit.

Le port écrivait `ranks[].name` (`access.rs:103`) et ne le lisait nulle part : `loadRanks` côté port
n'était qu'un `filter_map(Rank::from_id)` sur l'`id`.

**Correction** (`access.rs:180-191`) : le nom est lu, comparé au nom compilé (`Rank::name`,
`src/colony/permissions.rs:57-65`), et un écart produit `Repair::RankRecordDiffers { rank }`. Le port
ne peut pas *appliquer* un nom (son échelle est un `enum`), mais il ne peut plus le perdre en
silence.

**Test qui tombe sans elle** : `access::a_rank_record_that_renames_a_rank_is_reported` (renomme
`Officer` en `Chef`, attend la réparation).

### 2.2 `ranks[].is_initial`, `is_colony_manager`, `is_hostile` : écrits, jamais relus

Même cause, même fonction : `:348-350` lisent les trois drapeaux. `is_initial` est la
**suppressibilité** du rang (`:168` construit les cinq stock avec `true`).

**Correction** : les trois sont lus (`access.rs:181-183`) et comparés
(`is_initial` toujours vrai pour les cinq, `Rank::is_manager`, `Rank::is_hostile`).

**Tests** : `access::a_rank_record_that_clears_a_flag_is_reported` (`is_hostile` remis à faux sur
`Hostile`) ; le même `if` couvre `is_colony_manager`, et
`access::the_five_ranks_and_their_members_round_trip` prouve qu'un fichier écrit par le port ne
déclenche rien (les quatre valeurs écrites sont celles de l'échelle compilée).

### 2.3 Un `ranks[].id` hors des cinq disparaissait sans un mot

`Permissions.java:1053-1080` permet à une colonie d'ajouter ses propres rangs. Le port les jetait
dans un `filter_map` — un fichier qui en contient un se lisait donc comme s'il n'y en avait jamais
eu.

**Correction** : `Repair::RankDropped { id }` (`access.rs:175-179`). Le choix de **refuser** un
membre qui *tient* ce rang ne change pas (`Refusal::UnknownRank`, `MANQUANT.md` §4) : c'est la
déclaration du rang qui est maintenant visible.

**Test** : `access::a_rank_id_outside_the_five_is_dropped_and_named` (rang 9 « Builder » ajouté à la
table, attend `RankDropped { id: 9 }`).

### 2.4 La table du format cachait sept clefs de recherche derrière un `*`

`format::KEYS` avait une seule ligne, `research.researchTree[].*`, citant
`LocalResearchFactory.java:45-56`. La ligne est exacte mais elle cache l'**enveloppe** : `NType` et
`Data` sont deux clefs écrites, et une ligne `*` ne dit pas laquelle est relue. C'est exactement le
trou par lequel 2.5 est passé.

**Correction** : sept lignes explicites (`format.rs:527-563`) —
`research.researchTree[].NType`, `.Data`, `.Data.state`, `.Data.id`, `.Data.branch`,
`.Data.progress`, `.Data.depth` — chacune avec sa ligne Java d'écriture **et** de lecture, et une
colonne `port` qui dit ce que le port fait de la valeur. `TagKind::Short` est ajouté pour `NType`
(c'était le seul type NBT du format sans variante).

Deux autres clefs n'étaient couvertes que par le `*` des bâtiments et sont maintenant des lignes :
`buildingManager.buildings[].customName` (`NbtTagConstants.java:76`, écrit
`AbstractBuilding.java:382`, lu `:340-343`) et `.prestige` (`:105`, écrit `:383`, lu `:344-347`).

### 2.5 `research.researchTree[].NType` : écrit, jamais relu — et c'est un bug de lecture

Voir §0. **Correction** (`mod.rs::read_research`) : la liste est filtrée sur l'enveloppe avant
d'être passée à `Progress::from_compound`. Un `NType` connu et différent de 29 est **compté et
écarté** (même compteur que les records que l'arbre refuse, `Repair::ResearchDropped { count }`) ;
un élément **sans** `NType` est gardé (format pré-1.0, `StandardFactoryController.java:289-301`). Le
record écarté ne peut plus devenir une fausse recherche locale.

**Tests** : `mod::a_research_record_of_another_factory_is_dropped_and_counted` (`NType = 28`,
attendu `ResearchDropped { count: 1 }` et deux recherches qui survivent) ; et pour le format sans
enveloppe (que le port garde exprès), `mod::a_research_record_without_an_envelope_is_read_as_its_own_data`.

### 2.6 Une clef inconnue n'était pas seulement ignorée : elle était invisible

Avant cet audit, `read` lisait les clefs qu'il connaissait et **ignorait tout le reste**, sans
trace. Un fichier tronqué, un fichier d'un autre mod, un fichier d'une version future : même
résultat, une colonie qui a l'air d'une colonie.

**Correction** (`mod.rs::check_keys` + `scan`) : deux tables et un refus, appliqués **juste après**
le contrôle de `data_version` et avant tout le reste — après, parce qu'un format plus récent ne doit
pas être jugé avec la table de clefs de celui-ci (`Refusal::UnknownVersion` est plus juste que
« clef inconnue » pour un fichier de la version 2) ; avant, parce que la question porte sur le
fichier et non sur la colonie :

- `format::KEYS` → le port lit la clef ;
- `format::JAVA_UNREAD` → Java l'écrit, le port ne la transporte pas → `Repair::UnmodelledKeys { count }` ;
- ni l'une ni l'autre → `Refusal::UnknownKey { path }`, **avec le chemin complet**
  (`citizenManager.bonus` et non `bonus`).

Le balayage descend dans les compounds que le port lit en entier (`citizenManager`,
`buildingManager`, `work`, `research`, les trois listes de permissions) et s'arrête aux
enregistrements d'un autre module — citoyen, bâtiment, ordre de travail, **et recherche**. Ce
dernier arrêt a coûté un test rouge, et il est juste : `LocalResearchFactory.deserialize` nomme les
cinq tags qu'il veut et ignore tout le reste (`:62-66`), donc refuser une clef là serait plus strict
que Java sur un fichier que Java lit ; et surtout `Progress::from_compound` lit **exprès** un
enregistrement sans enveloppe comme son propre `Data` (`src/research/progress.rs:471-480`, le format
du port avant l'audit précédent et ce qu'un `/data merge` écrit). Un refus par nom de clef aurait
rendu cette tolérance inatteignable depuis `persistence::read` et refusé les sauvegardes que le port
lui-même produisait avant cet audit. L'enveloppe qui compte — l'identifiant de fabrique — est lue
par `read_research`, là où Java la lit (`StandardFactoryController.java:274-305`).

**Tests** : `mod::a_key_no_version_of_java_writes_is_refused_by_its_name`,
`mod::a_key_inside_the_citizen_manager_is_refused_by_its_path`,
`mod::a_key_inside_work_is_refused_by_its_path`,
`mod::a_key_java_writes_and_this_module_does_not_read_is_counted`, et pour la frontière dans
l'autre sens `mod::a_key_inside_a_research_record_is_ignored_as_java_ignores_it` +
`mod::a_research_record_without_an_envelope_is_read_as_its_own_data`.

### 2.7 `Presence::Unread` est supprimé

La variante existait pour déclarer « écrit pour un lecteur Java, relu par personne ». Après 2.1 et
2.5, plus aucune ligne ne l'utilise : la garder aurait laissé la porte ouverte au prochain écart.
Elle est retirée (`format.rs:143-152`), et
`format::every_row_names_a_key_the_matcher_recognises` vérifie dans l'autre sens que `modelled` —
la fonction que `check_keys` interroge à l'exécution — reconnaît chaque ligne de la table.

### 2.8 Citations corrigées

- `mod.rs` : `Colony.write` est `:911-1009` (et non `:911-1005`), `Colony.read` `:760-894`
  (et non `:760-795`) — vérifié aux deux bornes.
- `written_research` : `LocalResearchTree.writeToNBT` `:344-356` (et non `:344-357`).
- La ligne `work.workOrders[].*` citait `AbstractWorkOrder.java:709-730` comme si le port écrivait
  ce format : il écrit le sien (`src/colony/ordre.rs:213-251`). La ligne le dit maintenant, et
  renvoie à `MANQUANT.md` §6 pour la raison pour laquelle un fichier du port ne doit jamais être
  donné à Java.

---

## 3. Une prémisse à corriger : « une clé inconnue doit être refusée par son nom »

Prise littéralement à la racine, cette règle **rendrait le port incapable de lire une seule colonie
Java**. Le compound de colonie que Java écrit porte **quarante-sept clefs** à sa racine
(`Colony.write` `:911-1009` : trente et une poses directes, plus `visitManager`, `event_manager`,
`eventstructure_manager`, les cinq de `RaidManager.write`, `stat_manager`, et les sept de
`Permissions.savePermissions`), et ce port en lit quatorze. Refuser les trente-trois autres
refuserait chaque fichier que MineColonies produit.

La règle a donc été tenue là où elle a un sens, et **remplacée** là où elle n'en a pas :

| Endroit | Java écrit | Décision |
| --- | --- | --- |
| racine de la colonie | 47 clefs, le port en lit 14 | clef de Java non lue → comptée ; clef de personne → refusée |
| `buildingManager` | 3 clefs (`buildings`, `building_extensions`, `leisureSites`, `RegisteredStructureManager.java:249-273`) | idem : 2 comptées, le reste refusé |
| `citizenManager` | **1** (`CitizenManager.java:200-205`) | tout le reste refusé par chemin |
| `work` | **2** (`WorkManager.java:226-238`) | tout le reste refusé |
| `research` | **1** (`LocalResearchTree.java:344-356`) | tout le reste refusé |
| `ranks[]`, `owners[]`, `permissionMap[]` | 5, 3, 2 (`Permissions.java:565-602`) | tout le reste refusé (`owners[].name` compté) |
| enregistrement de recherche | 2 ou 3 (`NType`, `Data`, plus l'ancien `Type`) | **pas balayé** : `crate::research` le lit, et son lecteur ignore les tags inconnus comme Java (`LocalResearchFactory.java:62-66`) ; l'enveloppe est lue par `read_research` |

Le refus par nom reste donc un refus par nom, mais il ne s'applique pas à un compound où Java a des
droits d'écriture que le port n'a pas modélisés. C'est la seule lecture qui satisfasse les deux
exigences en même temps : *aucune clef silencieuse* et *un fichier Java se lit*.

**Divergence assumée.** Java ignore une clef inconnue ; le port refuse. Sur un serveur qui ajoute un
mod compagnon écrivant dans le compound de colonie, Java charge et le port refuse — c'est voulu, et
c'est consigné dans `MANQUANT.md` §11 : mieux vaut un refus nommé qu'une colonie amputée sans trace.

---

## 4. Sens inverse : ce que le port relit et n'écrit jamais

Rien. Vérifié clef par clef sur les six lectures du module :

| Lecture | Clef | Écrite par `write` ? |
| --- | --- | --- |
| `mod::read` | `data_version`, `id`, `name`, `dimension`, `center`, `level` | oui, toutes (`write`) |
| `roster::read` | `citizenManager.citizens[].{id, name, saturation, asleep, justAte}` | oui, les cinq (`roster::record`) |
| `workshop::read` | `type, location, level, isBuilt, deconstructed, parent, worker, building_modules.*.level, customName, prestige` | oui — `parent` et `worker` seulement quand ils existent, ce qui est la convention « absent = défaut » du format |
| `access::read` | `permissionVersion`, `ranks[], owners[]`, `permissionMap[]`, `ownerid` | oui ; `ownerid` seulement s'il y a un propriétaire (sinon `Repair::NoOwner` est la bonne réponse) |
| `mod::read_orders` | `work.workOrders`, `newsystem` | oui, les deux |
| `mod::read_research` | `research.researchTree[].NType/Data` | oui, les deux |

Un cas limite à ne pas confondre avec une asymétrie : `work.newsystem` est lu **par sa présence**
seulement (`contains_key`), pas par sa valeur — c'est exactement ce que fait `WorkManager.java:250`
(« `if (!compound.contains(TAG_NEW_SYSTEM)) return;` »).

---

## 5. Ce que cet audit ne couvre pas

1. **Les enregistrements des autres modules** : `CitizenData` (une trentaine de clefs,
   `MANQUANT.md` §1), le record de bâtiment (`src/building/instance.rs:350-421`, `MANQUANT.md` §7
   pour `worker`), les ordres (`MANQUANT.md` §6). Le port en lit une partie et les réécrit ; ce qui
   n'est pas modélisé est perdu à la réécriture d'un fichier Java, ce que `MANQUANT.md` dit déjà.
   Le balayage de §2.6 ne descend pas dedans, et c'est délibéré.
2. **Les managers du §8 de `MANQUANT.md`** (visiteurs, animaux, tombes, statistiques, raids,
   waypoints, requêtes, style) : leurs clefs sont nommées dans `format::JAVA_UNREAD`, pas lues.
3. **`owner` (le nom) et `fully_abandoned`** : sans table de noms de joueurs et sans état
   « abandonnée », le port ne peut pas les écrire. Déjà consigné côté `src/colony/MANQUANT.md` §2,
   repris dans `JAVA_UNREAD` et `MANQUANT.md` §11.
4. **Le branchement du module** : `wire_persistence` appelle maintenant `persistence::write`/`read`
   (`MANQUANT.md` §10, corrigé le 23/11/2026 — il annonçait encore « rien ne l'appelle »). Ses
   fixtures passent toutes par `persistence::write`, donc `check_keys` n'y ajoute aucune réparation ;
   c'est vérifié à la lecture, pas par un build.
5. **La colonne `tag` de `format::KEYS`** (`TagKind`) est de la documentation, pas une contrainte :
   aucun lecteur ne compare le type NBT trouvé au type déclaré, et un `id` sauvé en `Short` comme en
   `Int` est accepté (c'est voulu — `nbt::number` lit les trois largeurs, et un `bytePool`
   `/data merge` de joueur change la largeur). La colonne dit ce que Java écrit, pas ce que le port
   exige.

---

## 6. État final du module

| Fichier | Lignes | `#[test]` |
| --- | --- | --- |
| `mod.rs` | 1 506 | 32 |
| `format.rs` | 793 | 5 |
| `access.rs` | 670 | 19 |
| `roster.rs` | 359 | 11 |
| `workshop.rs` | 416 | 11 |
| **total** | **3 744** | **78** |

Douze tests ajoutés, aucun test retiré ni affaibli ; deux compteurs mis à jour
(`every_refusal_has_its_own_name` 17 → 18, `every_repair_has_its_own_name` 18 → 21) parce que les
variantes existent vraiment.

**Ce qui reste à faire, et par qui.** Rien pour ce module : il est vert dans l'arbre isolé. Si un
test retombe, la règle du dépôt s'applique — on le tranche contre la ligne Java citée dans la ligne
de table correspondante, jamais en réécrivant l'attente.

---

## 7. Les deux rouges de la première passe, et ce que le Java a tranché

### 7.1 `every_row_carries_a_java_sentence` — mon texte, pas l'attente

La ligne `buildingManager.buildings[].*` citait `AbstractBuilding.serializeNBT` (`:376-394`) et
`AbstractSchematicProvider.serializeNBT` (`:171-192`) **sans le nom de fichier**. Le test exige
`fichier.java:ligne` pour chaque ligne de la table, et il a raison : une ligne de renvoi sans nom de
fichier n'est pas vérifiable. Correction du texte, pas du test ; les lignes visées sont les bonnes
(`AbstractBuilding.java:376-394` est `serializeNBT`, `AbstractSchematicProvider.java:171-192` écrit
le record de base).

### 7.2 `research_records_that_do_not_read_are_counted_not_fatal` — mon scan, pas l'attente

Le test pousse un enregistrement de recherche **sans enveloppe** (`{state: 9, id, branch}`) et
attend qu'il soit écarté et compté, pas que la lecture échoue. Mon `scan` descendait dans
`research.researchTree[]` et refusait `branch` (documenté seulement comme `…Data.branch`). Trois
lignes Java tranchent, et elles disent toutes que ce refus est faux :

1. `LocalResearchFactory.deserialize` (`:60-72`) lit **cinq tags nommés** et ignore tout le reste —
   comme Java ignore une clef inconnue. Refuser une clef là est plus strict que Java sur un fichier
   que Java lit.
2. `StandardFactoryController.deserialize` (`:274-301`) traite l'absence de `NType` par l'ancien
   `Type` (nom de classe), donc un enregistrement sans enveloppe **n'est pas** un cas que Java
   rejette par sa forme : sa tolérance est ailleurs.
3. `Progress::from_compound` lit **exprès** un enregistrement sans enveloppe comme son propre `Data`
   (`src/research/progress.rs:471-480`) : c'est le format que ce port écrivait avant l'audit
   précédent, et ce qu'un `/data merge` écrit. Refuser `branch` aurait rendu cette tolérance
   inatteignable depuis `persistence::read` — donc refusé des sauvegardes que ce port a lui-même
   produites.

Le scan ne descend donc plus dans l'enregistrement de recherche : il appartient à `crate::research`,
exactement comme l'ordre de travail appartient à `crate::colony::ordre` et le record de bâtiment à
`crate::building`. L'enveloppe qui compte — l'identifiant de fabrique — reste lue, par
`read_research`, là où Java la lit. Deux tests le verrouillent dans les deux sens :
`a_key_inside_a_research_record_is_ignored_as_java_ignores_it` et
`a_research_record_without_an_envelope_is_read_as_its_own_data`.

**Ce que ça coûte, dit franchement.** Une clef inconnue à l'intérieur d'un enregistrement de
recherche n'est pas nommée par ce module : elle est ignorée, comme Java l'ignore, et le record reste
lu. C'est le seul endroit de la table où « refusée par son nom » s'arrête, et la raison est que le
lecteur de cet enregistrement n'est pas ce module.
