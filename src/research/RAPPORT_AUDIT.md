# Audit de fidélité de `src/research/` contre le Java de MineColonies

Date : 18/11/2026. Périmètre : `src/research/` (8 fichiers, 4 595 lignes avant audit).
Java de référence : `core/colony/managers/ResearchManager.java`,
`core/research/`, `api/research/`, `core/datalistener/ResearchListener.java`,
`core/client/gui/WindowResearchTree.java`,
`core/network/messages/server/colony/building/university/TryResearchMessage.java`.

---

## 0. Point de départ

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/research/`. La liste de
travail vient donc, comme la méthode le prévoit, de `MANQUANT.md` (9 sections) et des
doc-comments de chaque fichier : les affirmations citant un fichier Java et une ligne ont
été relevées puis vérifiées une par une dans
`/workspace/minecolonies-src/src/main/java/com/minecolonies/`.

Deux vérifications mécaniques ont été faites **contre la donnée**, pas contre la prose :

| Objet | Attendu par le port | Mesuré | Verdict |
| --- | --- | --- | --- |
| fichiers `researches/` | 327 | 327 (4 branches + 106 `effects/` + 76 + 69 + 68 + 4) | conforme |
| lignes de `tree::TABLE` | 217 | 217, et **0 écart** sur `id`, `parent`, `branch`, `depth`, `flags`, `sort`, `costs`, `effects`, `requirements` | conforme |
| catégories `effect::EFFECTS` | 106 | 106, **0 écart** sur les 106 échelles `levels` | conforme |
| entrées de coût | 247 (240 simple + 7 tag + 0 liste) | 247 (240/7/0) | conforme |
| exigences | 186 (159 `building` + 23 `single` + 4 `alternate` + 0 `research`) | 186 (159/23/4/0) | conforme |
| drapeaux | 4 hidden, 4 autostart, 4 instant, 3 no-reset, 5 exclusive, 54 `sortOrder` | identique | conforme |
| racines | 19 (6/5/7/1 par branche) | identique | conforme |
| sous-titres | 115, aucun `name` | 115 / 0 | conforme |

La table de données est donc **exacte**. Les écarts trouvés sont ailleurs : dans le format
de sauvegarde, dans deux règles, et dans les citations.

---

## 1. Écarts de code corrigés

### 1.1 Le format de sauvegarde était celui du port, pas celui de Java — toute la progression était perdue

`progress.rs` écrivait `{researchTree: [{state, id, branch, progress, depth}, …]}` et lisait
la même chose. Java écrit autre chose, à deux niveaux :

- **une enveloppe par enregistrement** : `StandardFactoryController.serialize` écrit un
  **short** d'identifiant de fabrique sous `NType` et l'enregistrement sous `Data`
  (`api/colony/requestsystem/StandardFactoryController.java:262-271`, clés `:30-31`,
  `LOCAL_RESEARCH_ID = 29` dans
  `api/util/constant/SerializationIdentifierConstants.java:37`) ;
- **des identifiants namespacés** : `id` et `branch` sont des `ResourceLocation.toString()`,
  donc `minecolonies:civilian/keen` et `minecolonies:civilian`
  (`LocalResearchFactory.java:50-51`).

Conséquence mesurée : `nbt::compounds` lisait bien une liste, mais `nbt::text(record, "id")`
répondait `None` sur un vrai enregistrement Java (l'`id` est sous `Data`), donc **chaque
enregistrement était compté dans `dropped` et jeté** : une colonie relue repartait avec zéro
recherche, sans erreur visible. Et même déballé, l'`id` namespacé ne correspondait à aucune
clé de `Tree`, donc `advance`, `undo` et `rebuild` répondaient `UnknownResearch` sur des
recherches pourtant finies.

Correction (`progress.rs`) :

- `to_compound` écrit l'enveloppe (`NType: Short(29)`, `Data: Compound`) et les identifiants
  préfixés par `MOD_ID` ;
- `from_compound` déballe `Data` quand il est là (et accepte l'ancien enregistrement plat :
  lecture tolérante, écriture stricte, la politique que `nbt.rs` annonce) ;
- `normalise` reproduit l'aide de compatibilité de `readFromNBT`
  (`LocalResearchTree.java:371-378`) : une branche dont le namespace contient `minecraft`
  — y compris une branche **sans** `:`, que `ResourceLocation` lit comme `minecraft:` —
  re-clé l'enregistrement sur le même chemin ; tout autre namespace est conservé tel quel et
  reste visible via `unknown()` au lieu de disparaître en silence.

Tests : `the_report_writes_the_envelope_java_wraps_a_record_in` (réécrit depuis
`the_report_writes_the_five_keys_a_record_needs`, dont l'attente encodait le mauvais format),
`a_java_save_reads_its_envelope_and_its_namespaces`,
`a_minecraft_namespaced_record_is_remapped_to_the_mod_namespace`,
`a_foreign_namespace_is_kept_and_named`.

### 1.2 La durée d'une recherche en cours était recalculée depuis la table, pas lue sur l'enregistrement

`Progress::advance` comparait `progress` à `research.ticks()`, c'est-à-dire **le depth
courant de la table**. Java compare à
`getBranchData(this.branch).getBaseTime(this.depth)` — les deux champs **stockés** de
l'enregistrement (`LocalResearch.java:19`, `:34`, `:58-62`). Un pack de données qui déplace
une recherche de palier raccourcissait donc une recherche déjà commencée.

Correction : `branch::ticks_of(path, depth)` (nouveau) lit la branche **de l'enregistrement**,
avec `base-time: 1.0` pour une branche inconnue — c'est la réponse de
`GlobalResearchTree.getBranchData` pour un id qu'il ne détient pas
(`:156-166`, `GlobalResearchBranch.java:119`) — et `Branch::ticks` y délègue via
`study_actions`, sans dupliquer la formule `(int)(BASE_RESEARCH_TIME * baseTime * 2^(d-1))`
(`GlobalResearchBranch.java:83-86`).

Tests : `a_running_research_owes_the_time_of_the_depth_it_started_with` (un enregistrement
de palier 2 ne se termine pas à 72 actions, la valeur de la table),
`the_time_of_a_record_comes_from_its_own_depth_and_branch` (branche inconnue, branche
`unlockable` à 0, branche de temps à 1.0).

### 1.3 Une exigence nommant une recherche disparue était refusée

`hasCompletedResearch` répond **vrai** pour une recherche que l'arbre ne détient pas — le
commentaire de Java est explicite : « if a research requirement doesn't exist, we'll act as
though it was completed » (`LocalResearchTree.java:76-84`). Le port répondait `false`, ce
qui mure définitivement tout ce qui est en aval d'une recherche retirée par un pack.

Correction : `gate::requirements_met` prend l'arbre et construit la fermeture
`|id| tree.get(id).is_none() || progress.is_finished(id)` ; `Progress::begin` passe l'arbre.
`visible` documente la même lecture pour son appelant.

Test : `a_requirement_on_a_research_the_tree_lost_counts_as_met` (les deux faces : inconnue
→ remplie, connue et non finie → refus nommé). Aucune des 186 exigences livrées ne déclare
`minecolonies:research`, donc c'est une règle latente — c'est justement pourquoi elle avait
échappé.

### 1.4 Le refus `BranchCeiling` disait « finished », la règle dit « recorded »

`LocalResearchTree.addResearch` remplit `maxLevelResearchCompleted` **au moment où
l'enregistrement est ajouté**, quel que soit son état (`:112-115`) ; c'est repris au retrait
(`:307-310`). Le doc de la variante le dit correctement, mais son message affichait
« already has a **finished** depth-6 research » : une recherche de palier 6 **en cours**
ferme déjà la branche, et le message envoyait l'utilisateur chercher une recherche finie qui
n'existe pas.

Correction : « already has a depth-6 research recorded ».
Test : `the_branch_ceiling_says_recorded_not_finished`.

---

### 1.5 L'appelant hors module : `manager_06::autostart`

Le changement de signature de `gate::requirements_met` (arbre en premier argument, §1.3)
cassait un appelant hors de `src/research` :

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> src/manager_06/autostart.rs:341:27
```

`Check::check` recevait déjà le `Tree` (`autostart.rs:290`) et s'en servait pour résoudre
`tree.get(id)` (`:304`) : il manquait de le descendre d'un cran. Correction, sur ordre de
l'orchestrateur et hors de mon dossier :

- `decide_one` prend `tree: &Tree` en premier argument, avec le pourquoi dans son doc
  (`LocalResearchTree.java:76-84`) ;
- `Check::check` le passe (`:308`) ;
- les **12** appels de test passent `&tree()`, le helper du module.

Aucun `Tree` vide n'a été inventé : il y en avait un, déjà dans la signature de l'appelant.

---

## 2. Citations fausses corrigées

Aucune ne change le comportement ; toutes violent la règle 3 (« chaque règle porte sa
source ») et trois d'entre elles pointaient sur du code **sans rapport**.

| Fichier | Citait | La ligne citée dit vraiment | Corrigé en |
| --- | --- | --- | --- |
| `gate.rs:9` | `WindowResearchTree.java:440-460` = « ce que la fenêtre demande avant de dessiner un bouton » | `drawResearchItem`, qui ne teste aucune règle. `canResearch` n'est appelé **nulle part** dans la fenêtre : le seul appelant est `TryResearchMessage.java:91`, puis `attemptBeginResearch:94` | `TryResearchMessage.java:91-94` |
| `gate.rs` (nouveau) | — | La fenêtre a sa **propre** règle, plus permissive (`getResearchButtonState:376-400`) : elle exempte les branches `UNLOCKABLES` et laisse passer un palier au-delà du niveau **max** tant que `hasMax` est faux (`:397-400`) | section ajoutée : le port garde la règle **serveur** et dit pourquoi |
| `tree.rs:17` (tableau) | « pas de `branch` → ligne ignorée » `:245-252` | `:245-252` = le bloc « removed by data pack ». Le contrôle est à `:256-263` | `:256-263` |
| `tree.rs:17` | « effet au-dessus du palier supprimé » `:437-443` | `:437-443` = « la valeur de l'effet n'est pas un nombre » (format déprécié). Le contrôle est à `:461-465` | `:461-465` |
| `tree.rs:18` | « deux fichiers pour un id » `GlobalResearchTree.java:139-142` | `:139-142` = `getResearchForEffect`. Le contrôle et le `put` sont à `:109-114` | `GlobalResearchTree.java:109-114` |
| `tree.rs:29` | « Java indexe par le champ `branch` (`:245`) » | `:245` est une accolade vide | `:256` puis `:114-115` |
| `tree.rs` (2 sites) | `sortOrder` par défaut `ResearchListener.java:283` | `:283` = lecture d'`autostart` ; le défaut 1000 est à `:279` | `:279` |
| `tree.rs` | `LoadError::UnknownEffect` → `:428-436` | `:428-436` = le chemin déprécié (`key` = id d'effet). Le warning « non-existent research effect » est à `:455-459` | `:455-459` |
| `tree.rs` | `LoadError::EffectLevelAboveMax` → `:437-443` | idem ci-dessus | `:461-465` |
| `tree.rs` | `ZeroCost` → `SimpleItemCost.java:63` | `:63` = fin du constructeur ; le `Math.max` est à `:61`. **Les deux autres lecteurs manquaient** : `TagItemCost.java:62`, `ListItemCost.java:71` | les trois |
| `tree.rs` | `Flags::IMMUTABLE` → `:136`, `:303` | `:303` = `return researchMap;` ; la lecture de `no-reset` est à `:284` | `:136`, `:284` |
| `effect.rs` (3 sites) | `ResearchListener.java:437-443` | idem ci-dessus | `:461-465` |
| `effect.rs` | « zéro préfixé (`:55-63`) » | `:50-51` (`levelsAbsolute.add(0d); levelsRelative.add(0d);`) ; `:55` ferme le constructeur | `:50-51` |
| `effect.rs` | « relatif = `levels[L-1] - levels[L-2]` (`:65-84`) » | Le calcul est dans le constructeur à `:52-55` ; `:65-68` et `:76-79` ne font que **lire** les deux échelles | les deux |
| `cost.rs` | `Math.max(quantity, 1)` → `SimpleItemCost.java:63`, `:84`, `ListItemCost.java:74` | `:63` constructeur, `:84` `writeToNBT`. Les trois vrais sites sont `:61`, `TagItemCost.java:62`, `ListItemCost.java:71` — **le lecteur `TagItemCost` manquait** | les trois |
| `cost.rs` (2 sites) | `ModResearchCosts.java:17-19`, `ModResearchRequirements.java:17-20` | Les identifiants sont à `:15-17` et `:15-18` | corrigé |
| `cost.rs` | `alternate-building` → `BuildingAlternatesResearchRequirement.java:150-160` | `:150-160` = `writeToNBT`. `isFulfilled` est à `:143-154` | `:143-154` |
| `cost.rs`, `MANQUANT.md` | `ICommonRegisteredStructureManager.java:207-231` | La méthode va jusqu'à `:232` (`return false;`) | `:207-232` |
| `cost.rs`, `MANQUANT.md` | « la colonie garde ses bâtiments dans une **table indexée par position** (`src/colony/colonie.rs:216-219`) » | C'est un `Vec<Building>`, et `building_at` est à `:283-285` (recherche linéaire). `:216-219` = `may_invite`/`may_expel` | « un `Vec` », `:283-285` |
| `gate.rs` | `AlreadyStarted` → `LocalResearchTree.java:200-205` | `:200-205` = la branche créatif. Le message « alreadystarted » est à `:217` | `:202-219` |
| `gate.rs` | `UnknownResearch` → `GlobalResearchTree.java:126-135` | `:126-135` = `getResearchForEffect`. Les deux sites du déréférencement nul sont `GlobalResearchTree.java:61` et `LocalResearchTree.java:240` | les deux |
| `gate.rs` | `SiblingChosen` → `GlobalResearch.java:325-341` | `:325-341` = `addChild`. `hasResearchedChild` est à `:313-325` | `:313-325` |
| `gate.rs` | `CostMissing` → `GlobalResearch.java:183-230`, « costnotavailable » | `:183-218` rend un booléen ; le message est dans `LocalResearchTree.java:167-171` | les deux |
| `gate.rs` | `RequirementUnmet` → `:174-186` | Le bloc est `:173-184`, message `:179` | `:173-184` |
| `gate.rs` | `TagUnknown` → `TagItemCost.java:58-61` | `:58-61` est la signature ; la résolution est `:59-62`, la lecture `:72-75` | les deux |
| `gate.rs` | `ItemUnparsable` → « le registre rend `null` et la recherche ne coûte rien (`SimpleItemCost.java:56-59`) » | `:56-59` est un commentaire de doc. La résolution est `:60`, et **rien** dans ce fichier ne rend la recherche gratuite : `getItems()` est `List.of(item)` (`:73`), qui lève sur `null` | `:60`, et la prémisse fausse est dite |
| `gate.rs` | `Immutable`/`AutoStarts` → `:228-234` / `:230-234` | Le test est à `:231`, les deux `return` à `:233` | `:229-234` / `:231-234` |
| `gate.rs` | `ChildInTheWay` → `WindowResearchTree.java:235-243` « haschilds » | La fenêtre ne dessine simplement pas le bouton (`:236-242`) ; le message « haschilds » est **serveur**, `LocalResearchTree.java:244` | les deux sites |
| `gate.rs` | `pay` → `LocalResearchTree.java:196-202` | `:196-202` = message + `startResearch`. La boucle de prélèvement est `:187-195` | `:187-195` |
| `gate.rs` | `reachable_depth` → « le nombre que le GUI imprime dans ses en-têtes (`WindowResearchTree.java:330-350`) » | Les en-têtes impriment `min(depth, buildingMaxLevel)` (`:344-346`) : la colonne 6 affiche « 5 » même à l'université maximale. `reachable_depth` est la **règle** (`canDisplay`), pas l'étiquette | doc corrigé, `:344-346` |
| `progress.rs:8` | « un enregistrement, c'est **quatre** nombres et deux noms » | Trois nombres (`state`, `progress`, `depth`) et deux chaînes (`id`, `branch`) — la phrase contredisait la liste qu'elle donnait, et le test d'à côté disait bien 5 | « trois nombres et deux noms » |
| `progress.rs` | « Java lève sur l'ordinal d'état (`LocalResearchFactory.java:66`) » | `:66` lit `progress` ; le `ResearchState.values()[state]` est à `:69` | `:69` |
| `progress.rs` | `removeAllEffects` → `:57-60` | `ResearchEffectManager.removeAllEffects` est à `:48-52` | `:48-52` |
| `progress.rs` | `getResearchInProgress` → `:121-126` | `:125-128` | `:125-128` |
| `progress.rs`, `gate.rs` | « la branche est libérée au reset (`:299-305`) » | `:299-305` = `removeResearch` moins le test de palier ; le retrait est `:307-310` | `:307-310` |
| `progress.rs`, `gate.rs` | remplissage de la place de palier 6 → `:113-116` | `:112-115` | `:112-115` |
| `branch.rs:16` | « la formule est **quadratique** par palier » | `2^(d-1)` est exponentielle : le palier 3 coûte 4× le palier 1, pas 9× | « double à chaque palier » |
| `branch.rs` | `GlobalResearchFactory.java:66-68` pour « Java écrit toujours `namespace:path` » | `:66-68` = ouverture de `serialize`. Les écritures sont `:72-73` (+ `LocalResearchFactory.java:50-51`) | corrigé |
| `branch.rs` | `BranchKind::Unlockables` : « saute le contrôle de niveau à l'autostart » | C'est vrai de `ResearchManager.java:155-173`, mais **aucune règle de ce module** n'appliquait cette phrase (le gate porté est `canResearch`, `:156-166`, qui n'exempte personne) | le doc dit maintenant où la règle vit réellement — `manager_06::autostart:356-369` — et que ce module ne l'applique pas |
| `branch.rs` | `BranchInfo::hidden` : « la branche n'est pas listée tant qu'une de ses recherches n'est pas visible » | Le seul consommateur Java est `UniversityModuleWindow.java:57` (la fenêtre de la hutte), pas l'arbre | cite `:57` et dit qu'aucune règle d'ici ne le lit |
| `mod.rs` | « les 4 unlockables n'ont que `hidden` et `autostart` » | Ils ont aussi `instant: true` et **aucun coût** — le test du module l'affirme déjà | liste corrigée |
| `mod.rs`, `gate.rs`, `MANQUANT.md` §5 | coût de reset → `GlobalResearchTree.java:302-344` | `getResearchResetCosts` est `:295-343` | `:295-343` |

---

## 3. Tests

**Ajoutés : 7. Réécrit : 1.** Chacun porte ses lignes Java dans son commentaire :

| Test | Fichier | Ce qu'il fixe |
| --- | --- | --- |
| `the_report_writes_the_envelope_java_wraps_a_record_in` | `progress.rs` | l'enveloppe `NType`/`Data` et les identifiants namespacés (réécrit : l'ancien test encodait 5 clés plates) |
| `a_java_save_reads_its_envelope_and_its_namespaces` | `progress.rs` | un enregistrement tel que Java l'écrit se relit, avec son effet |
| `a_minecraft_namespaced_record_is_remapped_to_the_mod_namespace` | `progress.rs` | l'aide de compatibilité `:371-378` |
| `a_foreign_namespace_is_kept_and_named` | `progress.rs` | l'autre moitié : on ne re-clé **pas** un namespace étranger |
| `a_running_research_owes_the_time_of_the_depth_it_started_with` | `progress.rs` | durée lue sur le palier stocké |
| `the_time_of_a_record_comes_from_its_own_depth_and_branch` | `branch.rs` | `ticks_of`, branche inconnue à `base-time` 1.0 |
| `a_requirement_on_a_research_the_tree_lost_counts_as_met` | `gate.rs` | `LocalResearchTree.java:76-84` |
| `the_branch_ceiling_says_recorded_not_finished` | `gate.rs` | le message ne dit plus l'inverse du champ |

(8 lignes pour 7 ajouts et 1 réécriture : la première remplace l'ancien test du même sujet.)
**Aucun test n'a été supprimé ni désactivé.** L'attente de
`the_report_writes_the_five_keys_a_record_needs` était fausse au regard de
`LocalResearchFactory.java:50-51` et `StandardFactoryController.java:262-271` : elle a été
corrigée **en citant ces lignes**, pas rafistolée pour passer.

---

## 4. Ce que je n'ai pas corrigé, et pourquoi

1. **`from_compound` : `depth` absent → 1, Java → 0.** `LocalResearchFactory.java:65` lit
   `getInt`, qui rend 0. Aucune décision ne diverge : un palier 0 et un palier 1 ne ferment
   ni l'un ni l'autre la place de palier 6 (`branch_ceiling` compare à `>= MAX_DEPTH`).
   Correction cosmétique, laissée pour ne pas élargir le diff.
2. **`Tree::load` refuse la ligne entière là où Java ne jette que l'effet**
   (`ResearchListener.java:461-465` : l'effet fautif est abandonné, la recherche reste).
   C'est plus strict, documenté comme tel dans `effect.rs`, et dans le bon sens : la table
   est compilée dans le mod, une ligne fausse y est un bug du port.
3. **La règle d'université de la fenêtre n'est pas reproduite.** Elle est plus permissive
   que celle du serveur (`:397-400`) ; garder les deux demanderait les deux côtés, qu'un mod
   wasm n'a pas. Le port garde la règle serveur, et `gate.rs` le dit maintenant.
4. **`is_showcase`, `reachable_depth`, `BranchInfo::hidden` ne sont lus par aucune règle.**
   Ce sont des accesseurs fidèles, pas du code faux ; les laisser morts est moins coûteux
   que les brancher sur une décision que cette tranche n'a pas.
5. **Le déclencheur de l'autostart n'existe pas encore.** Le **chemin**, lui, existe :
   `src/manager_06/autostart.rs` porte `checkAutoStartResearch` et
   `startCostlessResearch` en entier (étapes 1 à 6, `Outcome`, `Write`, l'exemption
   `UNLOCKABLES`, le créatif). Il a été écrit **en parallèle** de cet audit, et ma
   première version de ce rapport disait « le chemin manque » — c'était vrai de
   `src/research/` seul, faux du dépôt. Ce qui manque est l'appel : rien n'appelle
   `Check::check` depuis un tick ou un événement, là où Java le déclenche à quatre
   endroits (`Colony.java:791`, `AbstractBuilding.java:969`,
   `BuildingUniversity.java:176`, `IResearchManager.java:64`).

---

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé. Aucun `cargo`, aucun `port-check`.** La consigne de
   l'orchestrateur prime sur l'`AGENTS.md` du projet (« tu n'as pas fini tant que ce n'est
   pas vert ») : deux compilations simultanées ont déjà gelé l'hôte. J'ai vérifié ce que je
   pouvais sans compilateur : équilibre des accolades/parenthèses des 8 fichiers, existence
   et signature de chaque API utilisée dans `.horizon/sdk/api/crates/`, et un piège attrapé
   ainsi — `JavaString` n'a **que** `impl From<&str>`, donc `format!(…).into()` n'aurait pas
   compilé ; l'écriture utilise `format!(…).as_str().into()`.
2. **Les quatre tags `minecraft:` (`iron_ores`, `gold_ores`, `diamond_ores`, `planks`) ne
   sont pas vérifiables depuis ce dépôt** : `data/minecraft/tags/items/` n'y contient que
   `bookshelf_books.json`. Le seul tag que je peux confronter est
   `minecolonies:concrete`, et ses 16 membres correspondent exactement à
   `data/minecolonies/tags/items/concrete.json`. **Deux membres de `minecraft:planks` sont
   suspects** : `minecraft:pale_oak_planks` (vanilla 1.21.4+) et surtout
   `minecraft:poplar_planks`, qui n'est un item d'aucune version que je connaisse. Si l'un
   des deux est faux, l'effet est bénin (il compte 0 à la disponibilité et ne peut être
   prélevé) mais le refus `CostMissing` l'affiche. À reconfronter avec le jar du build visé.
3. **`researchDebugLog` et la config serveur** : lus depuis `MinecoloniesAPIProxy`, hors de
   ce dépôt ; je n'ai vérifié que les sites d'appel.
4. **Le comportement de `InventoryUtils.hasBuildingEnoughElseCount` et
   `reduceBuildingThenPlayerInventory`** (Forge/MineColonies) n'est pas dans les fichiers
   lus ; j'ai vérifié la boucle qui les appelle (`GlobalResearch.java:194-216`,
   `LocalResearchTree.java:187-195`) et supposé qu'ils comptent/prélèvent bien ce que leur
   nom dit. C'est la seule hypothèse non prouvée de cet audit.
5. **`hut` effects (« `blockhutlibrary` porte le niveau que la hutte peut atteindre »)** :
   c'est une lecture de la donnée (`levels: [5.0]`), pas une règle de ce module. Le
   consommateur est dans les bâtiments, que je n'ai pas audité.

---

## 6. Commande que j'aurais lancée

```sh
ssh deb '/home/zaccou/bin/port-check research'
```

et, pour la seule crate qui ne prend pas le verrou :

```sh
ssh deb 'cd /home/zaccou/opencode-server/workspace/port-minecolonies && \
  PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 research::'
```
