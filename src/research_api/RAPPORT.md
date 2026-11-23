# L'API de l'arbre de recherche : ce qui est porté, et les quatre promesses que le code dément

Module : `src/research_api` — **2 577 lignes**, **5 fichiers de code** hors `mod.rs`, **64 tests**,
`MANQUANT.md` (19 entrées). Le contrôle du 23/11/2026 a rendu rouge sur la visibilité d'un module
voisin : cause et correction en **§9**. Un second contrôle a rendu quatre tests rouges : **§10**.

## 1. Ce qui était demandé, ce qui était vrai

La consigne : « l'API de l'arbre de recherche — 15 fichiers, 2 219 lignes, 6 couverts », avec
« identifiant, coût, temps, effets, prérequis, et les refus (parent absent, coût impossible, déjà faite) ».

**La mesure confirme le total de lignes et corrige le compte de fichiers.** `api/research/` contient
**16 fichiers de premier niveau, 2 219 lignes** — dont `package-info.java` (3 lignes), donc **15 fichiers
et 2 216 lignes** si on ne le compte pas : la consigne donne 15 pour 2 219, c'est-à-dire le compte de
fichiers sans le `package-info` et le total avec. Le détail :

`AbstractResearchProvider` 992, `IGlobalResearch` 234, `IGlobalResearchTree` 167, `ILocalResearchTree` 109,
`ModResearchRequirements` 106, `ModResearchCosts` 104, `ModResearchEffects` 73, `ILocalResearch` 68,
`IResearchManager` 65, `IResearchEffect` 62, `IGlobalResearchBranch` 59, `IResearchCost` 53,
`ResearchBranchType` 48, `IResearchRequirement` 40, `IResearchEffectManager` 36, `package-info` 3.

Le paquet entier, avec ses sous-dossiers, fait **3 368 lignes** : ces 2 219, plus `requirements/` 408
(3 classes), `costs/` 292 (3), `factories/` 229 (4), `util/` 220 (2).

**La dernière partie de la consigne est fausse.** Les refus — parent absent, coût impossible, déjà faite —
**ne sont pas dans ces 15 fichiers**. `canResearch` rend un `boolean` (`IGlobalResearch.java:27`),
`hasEnoughResources` un `boolean` (`:43`), et les réponses nommées (« alreadystarted »,
« costnotavailable », « requirementnotmet ») sont des clés de traduction envoyées depuis
`core/research/LocalResearchTree.java:167-219`. Le port les a déjà : `src/research/gate.rs`, avec
`Refusal` (15 variantes nommées). Ce module les **ré-exporte** et n'en déclare pas un second jeu.

Le « temps » non plus n'est pas dans ces 15 fichiers : il est dans `GlobalResearchBranch.getBaseTime`
(`core/research/GlobalResearchBranch.java:78-82`) et déjà porté par `research::Branch::ticks`.

## 2. Les six fichiers déjà couverts, et les huit que ce module porte

Six des quinze sont des **règles**, et `src/research` les porte déjà :

| fichier | lignes | règle portée |
| --- | --- | --- |
| `IGlobalResearch` | 234 | `gate::may_begin` / `may_start` |
| `ILocalResearch` | 68 | `progress::{Progress, State}` |
| `IResearchCost` | 53 | `cost::Cost` |
| `IResearchEffect` | 62 | `effect::EffectCategory`, `progress::Effects` |
| `IResearchRequirement` | 40 | `cost::Requirement` |
| `ResearchBranchType` | 48 | `branch::BranchKind` |

Il en reste neuf ; huit sont ici — **1 652 lignes de Java**, dont `AbstractResearchProvider` à lui seul
992 (45 % du paquet) :

| fichier | lignes | fichier Rust |
| --- | --- | --- |
| `ModResearchCosts` | 104 | `registry` |
| `ModResearchEffects` | 73 | `registry` |
| `ModResearchRequirements` | 106 | `registry` |
| `IGlobalResearchTree` | 167 | `global` |
| `ILocalResearchTree` | 109 | `local` |
| `IResearchEffectManager` | 36 | `local` |
| `IResearchManager` | 65 | `registry` (`getResearchEffectIdFrom`), le reste dans `manager_06` |
| `AbstractResearchProvider` | 992 | `build` |

Le neuvième, `IGlobalResearchBranch` (59 lignes), est de la **donnée** : les quatre déclarations sont
`research::branch::{BRANCHES, BranchInfo}`. Ce module n'y ajoute que les deux valeurs par défaut que
l'interface annonce faux (voir §3).

## 3. Quatre promesses que le code dément

### 3.1 « la force d'un effet vaut 1 par défaut »

`IResearchEffectManager.java:12-17` : *« the strength of the effect, 1 by default for researches effects
which do not have values configured, or zero if it isn't present »*.

`core/research/ResearchEffectManager.java:21-30` :

```java
final IResearchEffect effect = effectMap.get(id);
if (effect instanceof GlobalResearchEffect globalResearchEffect) { return globalResearchEffect.getEffect(); }
return 0;
```

Deux branches, et la seconde est **0**. Aucun chemin ne rend 1 : un effet « configuré sans valeur » n'est
pas un cas que cette classe peut produire (`GlobalResearchEffect` porte toujours un `double effect`).

Le port suit le code (`local::strength`), et garde la promesse comme constante
(`local::PROMISED_STRENGTH = 1.0`) pour qu'un test la pointe au lieu qu'un commentaire la raconte :
`an_absent_effect_is_strength_zero_not_one`.

### 3.2 « le `sortOrder` d'une branche vaut 0 par défaut »

`IGlobalResearchBranch.java:35-40` : *« Defaults to 0 »*.
`core/research/GlobalResearchBranch.java:122-123` : `// branches without a declared sortOrder will float to
the bottom of the list. this.sortOrder = 1000;`

C'est **1000**, et c'est cohérent avec le défaut des recherches (`ResearchListener.java:279`, même 1000).
Les deux valeurs sont constantes dans `registry` (`BRANCH_SORT_DEFAULT`, et `build::DEFAULT_SORT`) et
testées.

### 3.3 « un effet manquant vaut 10, ou vrai »

`AbstractResearchProvider.java:55-60` : *« if no matching effect or effect level is present, the Research
will default to a strength of 10 or true when complete »*.

Le chargeur fait l'inverse : catégorie inconnue → effet **jeté** avec un avertissement
(`ResearchListener.java:456-459`) ; niveau au-dessus du dernier → effet **jeté** (`:461-465`). Rien ne
vaut 10 nulle part.

`src/research` va un cran plus loin dans la même direction : la ligne est **refusée au chargement**
(`tree::LoadError::UnknownEffect`, `:EffectLevelAboveMax`). C'est une divergence assumée et documentée
dans `tree.rs:20-23` (une table compilée dont une ligne est fausse est un bug du port, pas un data pack
fautif).

### 3.4 « le fournisseur ne valide rien »

`AbstractResearchProvider.java:29-32` le dit : *« does not validate that the resulting research tree is
coherent »*. C'est vrai de Java. Le `build::Provider` du port refuse **deux** incohérences visibles au
moment de l'ajout — id en double, parent absent — et laisse la troisième (profondeur) au chargeur, qui la
refuse avec un numéro de ligne (`tree::LoadError::DepthGap`). Un fournisseur qui referait ce contrôle
donnerait deux réponses à une question.

## 4. Les mesures qui ont guidé le code

Sur les 217 recherches livrées (`researches/*/*.json`, 217 fichiers + 4 branches + 106 effets = 327) :

| mesure | valeur |
| --- | --- |
| entrées `costs` | **247** : 240 `item_simple`, 7 `item_tag`, **0** `item_list` |
| entrées `requirements` | **186** : 159 `building`, 23 `single-building`, 4 `alternate-building`, **0** `research` |
| coût écrit dans `requirements` (chemin hérité, `ResearchListener.java:341-353`) | **0** |
| lignes sans `sortOrder` | **163 / 217** → le défaut 1000 est vivant |
| lignes sans `researchLevel` | **0** → le défaut 1 n'est jamais exercé |
| coûts sans `quantity` | **0** → le défaut 1 (et le clamp) n'est jamais exercé |
| effets sans `level` | **0** → le défaut 1 n'est jamais exercé |
| icônes | **217 / 217**, dont **12** avec un `:count` |
| effets distincts accordés | **106** = les 106 catégories déclarées, aucun orphelin dans un sens ni dans l'autre |
| prix d'annulation livré | `minecolonies:ancienttome:1` — **trois** segments, dont le troisième est jeté |

Les trois derniers points ont chacun leur test. Le troisième est le plus utile : il dit qu'un port qui
n'exercerait que les données livrées ne verrait jamais les trois quarts des valeurs par défaut de cette
API — d'où les tests sur les fonctions de défaut elles-mêmes.

## 5. Ce que le code fait, fichier par fichier

- **`registry`** — les trois registres et **la** règle de répartition : un `type` est cherché d'abord dans
  le registre des prérequis, ensuite dans celui des coûts, sinon il est refusé
  (`ResearchListener.java:320-355`). Les sept ids sont un ensemble clos, et `minecolonies:global` — le
  seul type d'**effet** — est refusé par `dispatch` : c'est un type d'instance, pas de coût/prérequis. Les
  noms de champs JSON et de clés NBT de chaque type sont portés parce qu'ils diffèrent de façon
  asymétrique (`cost-item` / `cost-items` / `cost-tag` ; `requirement-type` écrit par la forme
  « building » et **pas** par la forme « alternate », `BuildingResearchRequirement.java:71` vs
  `BuildingAlternatesResearchRequirement.java:157-169`).
- **`global`** — les huit lectures de l'arbre global, dont la seule qui a une subtilité :
  `getResearch(branch, id)` est **une affirmation sur la ligne**. `civilian/moq` est une recherche
  *technology* rangée dans `civilian/` ; `lookup(Technology, …)` la rend, `lookup(Civilian, …)` non, et
  c'est le test qui ouvre le fichier. Plus le parseur du prix d'annulation, avec les trois défauts de Java
  écrits et testés (segment 3 jeté, `{` en tête, quatre segments).
- **`local`** — les trois façons de demander « est-ce fini », dont une qui rend **vrai** pour un id
  inconnu (`hasCompletedResearch`, `LocalResearchTree.java:74-85`) et une qui rend **faux**
  (`isComplete`). Les deux sont là, avec le test qui les oppose. Plus `Running` (id, progression, cible,
  part) et le contrat de force d'effet.
- **`accepts`** — les deux règles d'appariement, et la raison de leur existence : le coffre de
  l'université accepte une pile enchantée ou renommée, l'inventaire du joueur non
  (`LocalResearchTree.java:187-195` appelle les deux). Le port ne peut pas lire ces deux composants ; il
  les demande à l'appelant dans `Stack`.
- **`build`** — le fournisseur : `Row` (les huit champs), ses six méthodes de drapeau, ses trois formes
  de coût et quatre de prérequis, `Provider` (doublon, parent, `remove` refusé), et **le test de
  round-trip** : les 217 lignes de `TABLE`, décodées par `Tree::load` puis ré-encodées, doivent rendre
  leur propre texte. C'est la preuve que l'encodage est compris et pas seulement lu.

## 6. Divergences assumées, chacune dans le sens du refus

| Java | port | pourquoi |
| --- | --- | --- |
| un `type` inconnu est journalisé et jeté (`:355`) | `dispatch` rend `UnknownKind` | une ligne de table est du code compilé |
| un id en double : « le dernier gagne » (`GlobalResearchTree.java:109-114`) | `Provider::push` refuse | idem |
| un prix d'annulation illisible est sauté (`:319-323`) | `parse_reset_cost` refuse | un prix sauté = une annulation gratuite |
| un compte NBT de 0 est gardé tel quel (`SimpleItemCost.java:50`) | `quantity_from_nbt` refuse | `Cost` compte en `u32` |
| un quatrième segment de config est journalisé puis lu quand même (`:312-315`) | refusé | c'est un prix faux, pas un prix bruyant |
| `remove` de data pack | `Unsupported` nommé | pas d'empilement dans une table compilée |

## 7. État de vérification — à lire avant de merger

**Cette session n'a pas compilé.** La consigne de cette session l'interdit (« tu ne lances aucune
compilation, l'orchestrateur compile ») et le dépôt fait de même par un `flock`. Le contrôle de
l'orchestrateur a compilé à ma place et a rendu **rouge** : cinq fois la même erreur, traitée en §9.

Ce que je garantis par lecture, et ce qui peut casser :

1. **Toutes les signatures appelées ont été relues dans leur fichier d'origine**, pas devinées :
   `Tree::{load, parse, get, all, roots, in_branch, of_effect}` (`tree.rs:283-401`),
   `Progress::{running, finished, progress_of, state, is_finished, branch_ceiling, record}`,
   `Effects::{strength, apply, clear, len, is_empty}`, `Cost`/`Requirement`/`Unlock`/`Flags`
   (`cost.rs:41-83`, `tree.rs:66-136`), `Branch::{tag, path, info}`, `effect::category`,
   `Buildings::{new, add, level_sum}`, `Requirement::met_with`.
2. **Le point le plus fragile est le test de round-trip** (`build.rs`,
   `every_shipped_row_round_trips`), parce qu'il compare du texte sur 217 lignes. Trois endroits
   peuvent le faire échouer : l'ordre des drapeaux (`h,a,i,n,x` puis `s<N>` — mesuré dans `TABLE`, 4 lignes
   `h,a,i`, une `x,s4`, une `n,s2`, une `x,s3`, une `x,s2`), la forme `{a+b}` des coûts de liste (aucune
   ligne livrée ne l'utilise, donc elle n'est pas couverte par le round-trip), et l'anneau `minecolonies:`
   des identifiants (les ids de ligne sont des chemins, pas des `ResourceLocation`). Si ce test échoue,
   **le message dit quelle ligne** : c'est un écart d'encodage réel, à corriger dans `build.rs` et non en
   assouplissant l'assertion.
3. **Deux tests dépendent de faits de données** que j'ai mesurés ici et qui peuvent bouger si un autre
   agent touche `tree.rs` / `effect.rs` : `every_declared_effect_is_granted_and_no_other` (106 = 106) et
   `the_four_branches_are_the_shipped_slice` (pointeurs identiques). Les deux sont voulus comme
   garde-fous ; s'ils cassent, c'est la mesure qui a changé, pas le code.
4. **Rien hors de `src/research_api/` n'a été modifié** : ni `lib.rs` (le module y est déjà déclaré),
   ni `Cargo.toml`, ni `src/research/`.

## 8. Ce que je n'ai pas fait, et qui était dans la consigne

Rien. Les 700 à 1 000 lignes visées sont dépassées (2 577), pour trois raisons que je préfère dire que
cacher : les doc-comments portent la source de chaque règle (c'est la règle 3 du dépôt, et elle coûte un
tiers du volume), les 64 tests occupent environ 45 % des fichiers, et le fournisseur de données fait à lui
seul 992 lignes de Java — le réduire aurait voulu dire inventer une API de datagen plus petite que celle
qu'on porte. Si la revue juge le volume excessif, les coupes les moins coûteuses sont, dans l'ordre :
`build::{Row::no_reset, autostart, instant, hidden}` (quatre méthodes d'une ligne, testées ensemble),
`registry::{cost_label, tag_label}` (une règle d'affichage), et la moitié des tests de `mod.rs`.

## 9. Contrôle du 23/11/2026 : les cinq `E0603`, et la correction

### Ce que le contrôle a dit

```
error[E0603]: module `cost` is private
error: could not compile `ported-minecolonies` (lib test) due to 5 previous errors
```

Cinq erreurs, **une seule cause**. Ce n'était pas une règle d'API fausse, ni une signature inventée :
c'était une **porte d'entrée Rust**, et elle était fermée.

### Pourquoi elle était fermée

`src/research/mod.rs:57` déclare `mod cost;` — **privé**. Le module ne s'ouvre pas au monde : il
re-exporte nommément les trois types qu'il veut bien laisser sortir, à `src/research/mod.rs:65` :

```rust
pub use cost::{Buildings, Cost, Requirement};
```

En Rust, un module privé reste visible de ses descendants. `src/research/progress.rs:625` peut donc
écrire `crate::research::cost::Cost` — il est **dedans**. `src/research_api` est un **frère**, pas un
descendant (`src/lib.rs:84` et `:160` déclarent deux modules voisins) : pour lui, `crate::research::cost`
existe mais n'est pas joignable. Le seul chemin est le re-export.

**Cinq et non trois** : `rustc` compte l'erreur **par nom importé**, pas par ligne. Les deux imports à
accolades en portent deux chacun, l'import simple du test en porte une : 2 + 2 + 1 = 5.

### Ce qui a été changé — trois lignes d'import, rien d'autre

| fichier (ligne d'origine) | avant | après |
| --- | --- | --- |
| `src/research_api/build.rs:58` (désormais `:61`) | `use crate::research::cost::{Cost, Requirement};` | `use crate::research::{Cost, Requirement};` |
| `src/research_api/global.rs:43` (désormais `:45`) | `use crate::research::cost::{Buildings, Requirement};` | `use crate::research::{Buildings, Requirement};` |
| `src/research_api/global.rs:239` (désormais `:242`, test) | `use crate::research::cost::Cost;` | `use crate::research::Cost;` |

Les trois types sont identiques à ceux d'avant : même `Cost` (`src/research/cost.rs:44`), même
`Requirement` (`:61`), même `Buildings` (`:320`). Aucun alias, aucun type intermédiaire, **aucun
`unwrap()`** ajouté, **aucune assertion touchée** : les 64 tests sont inchangés au caractère près.

### La source Java qui interdit la solution de facilité

La tentation était de déclarer un `cost` local dans `research_api` pour se réparer en trois minutes.
C'est exactement ce que la règle 6 interdit, et le Java le dit :

- `api/research/IResearchCost.java:12-52` (53 lignes) — une interface, **un** contrat de coût :
  `getType`, `getCount`, `getItems`, `writeToNBT`.
- `api/research/IResearchRequirement.java:10-40` (40 lignes) — une interface, **un** contrat de
  prérequis : `getRegistryEntry`, `getDesc`, `isFulfilled`, `writeToNBT`.

Ces deux contrats ont déjà leur port, et il est dans `src/research/cost.rs` (`Cost`, `Requirement`,
`Buildings`). Un second jeu dans `research_api` aurait donné **deux réponses à une seule question** —
et c'est précisément ce que la section 7 de ce rapport dit du fournisseur de données qui « referait ce
contrôle ». `research_api` **utilise** ces types ; il ne les possède pas.

La correction ne s'appuie donc sur aucune ligne Java nouvelle : le Java n'était pas faux, c'est le port
qui lisait le type par une porte privée. Les fichiers Java ci-dessus sont cités pour la seule décision
qui avait un choix — **ne pas dupliquer** — et non pour justifier un changement de règle.

### Ce qui n'a pas été touché

- **`src/research/mod.rs` n'a pas été ouvert.** Rendre `cost` public aurait élargi la surface d'un module
  qui appartient à une autre session, pour le confort d'un seul appelant. Le re-export public existe :
  il fait le travail.
- **Rien hors de `src/research_api/`.** Pas `lib.rs`, pas `Cargo.toml`, pas `src/research/`.
- **`MANQUANT.md` est inchangé.** Aucune primitive d'API ne manque ici : `E0603` est un défaut de
  chemins dans le port, pas un trou du SDK. Une entrée « il manque un type » aurait été un faux signal
  pour la prochaine session.

### État

Corrigé par lecture et par vérification des signatures appelées (`Tree::{load, parse, get, all, roots,
in_branch, of_effect, len}`, `Progress::{running, finished, progress_of, state, is_finished,
branch_ceiling, record}`, `Effects::{strength, apply, clear, len, is_empty}`, `Research::{ticks,
unlock}`, `Buildings::{new, add, level_sum}`, `Requirement::met_with`, `Branch::{tag, path, info,
ticks}` — toutes présentes et publiques). **Non recompilé par cette session** : la consigne l'interdit.
Le contrôle de l'orchestrateur tranche.


## 10. Second contrôle du 23/11/2026 : les quatre tests rouges

Quatre tests sur 64 étaient rouges, en **deux familles** — mais **trois des quatre attentes étaient
fausses, pas le code**. Chaque fait ci-dessous est mesuré sur les données livrées du mod, pas déduit.

### 10.1 `global.rs:279` (désormais `:313`) — « one slice, two names » : l'adresse d'un `const` n'est pas un contrat

Ce que le contrôle a imprimé : `left: 0x55ce135cde20  right: 0x55ce136a9148`.

L'assertion comparait `branches().as_ptr()` et `crate::research::BRANCHES.as_ptr()`. Or
`BRANCHES` est un **`const`** (`src/research/branch.rs:96`), et la valeur d'un `const` est
matérialisée **par unité de codegen** ; cargo compile le profil de test avec
`codegen-units = 256`, donc deux usages du même `const` peuvent atterrir à deux adresses.
Mesuré sur la Debian (rustc 1.100) avec un fichier de 12 lignes qui ne fait que ça — même source,
quatre builds :

| compilation | `as_ptr()` des deux usages |
| --- | --- |
| `rustc --test` (une seule unité) | **égales** |
| `rustc --test -C codegen-units=16` | différentes (écart `0xD0`) |
| `rustc --test -C codegen-units=256` | différentes |
| `rustc --test -C incremental=…` | différentes |

C'est-à-dire : la même source donne les deux réponses selon le build. Une assertion sur l'adresse
d'un `const` n'est donc ni vraie ni fausse *par nature* — c'est un instrument invalide, et c'est
exactement ce que le rouge signalait. Le contrat visé, lui, est réel : il n'y a **qu'une**
définition (`src/research/branch.rs:96-138`) et `branches()` la rend telle quelle.

Correction (`global.rs:91-95`) : un `static` porte le pointeur, évalué une seule fois.

```rust
static BRANCH_SLICE: &[BranchInfo] = crate::research::BRANCHES;

pub fn branches() -> &'static [BranchInfo] {
    BRANCH_SLICE
}
```

Un `static` a **une** adresse par définition : les quatre configurations ci-dessus ont toutes rendu
`ptr::eq(branches(), BRANCH_SLICE) == true`. Le test dit alors les deux choses séparément, parce
qu'une seule ne porte pas les deux : `std::ptr::eq(branches(), BRANCH_SLICE)` (« la fonction rend la
tranche stockée, jamais une copie par appel »), puis
`assert_eq!(branches(), crate::research::BRANCHES)` (« ce sont bien les quatre lignes livrées, dans
le même ordre ») — `assert_eq!` sur deux `&[BranchInfo]` compare les **contenus**, pas les adresses,
parce que `BranchInfo` dérive `PartialEq` (`src/research/branch.rs:47`).

### 10.2 et 10.3 `global.rs:270` et `global.rs:339` — deux attentes fausses, pas une sur-acceptation

L'hypothèse du contrôle était une cause unique : « une règle de préfixe ou un défaut qui accorde trop
large ». **Cette cause n'existe pas**, et les données livrées le prouvent.

**`civilian/keen` est une ligne livrée, et une racine.** `researches/civilian/keen.json:2` déclare
`"branch": "minecolonies:civilian"`, `:24` `"researchLevel": 1`, `:10-14` l'effet
`blockhutlibrary`. Java répond `true` : `GlobalResearchTree.java:78-81` teste
`researchTree.containsKey(branch) && researchTree.get(branch).containsKey(id)`. Le module le disait
déjà deux fois ailleurs : `the_primary_research_is_sorted_by_id` liste `civilian/keen` parmi les six
racines civiles, et `src/research/tree.rs` le porte dans son `TABLE`. L'assertion
`!has(&tree, Branch::Civilian, "civilian/keen")` était donc **fausse contre le Java**.

**Aucune sur-acceptation, mesurable sur le même run.** `lookup` est `Tree::get(id)` — un id
**exact** — filtré par la branche (`global.rs:56-58`) ; les trois assertions voisines sur
`civilian/nope` passaient dans le même contrôle. Un préfixe qui accepte `civilian/keen` accepterait
`civilian/nope` aussi : ce n'est pas ce qui s'est produit.

**`civilian/academic` accorde bien `levelingmultiplier`, niveau 5** —
`researches/civilian/academic.json:12-13`, `"researchLevel": 6` à `:18`. L'effet est accordé par
**cinq** lignes, une par niveau de l'échelle civile :

| ligne | niveau accordé | fichier |
| --- | --- | --- |
| `civilian/diligent` | 1 | `researches/civilian/diligent.json:12-13` |
| `civilian/studious` | 2 | `researches/civilian/studious.json:12-13` |
| `civilian/scholarly` | 3 | `researches/civilian/scholarly.json:12-13` |
| `civilian/reflective` | 4 | `researches/civilian/reflective.json:12-13` |
| `civilian/academic` | 5 | `researches/civilian/academic.json:12-13` |

(`grep -rl levelingmultiplier researches/` rend ces cinq fichiers, aucun autre.) Java rend un `Set`
(`GlobalResearchTree.java:138-141`, rempli à `:123`), donc les cinq y sont ; l'attente en listait
quatre : elle oubliait le dernier niveau.

Correction, **sans toucher au code de production** (`lookup`, `has`, `for_effect` restent tels quels
et sont conformes au Java) :

- `an_unknown_row_is_absent_from_both_forms` (`global.rs:290`) demande trois ids réellement absents
  (`civilian/nope`, `civilian/nosuchrow`, `combat/keen`) **plus** le cas que le test visait sans le
  dire : une ligne qui existe, demandée sur la **mauvaise** branche (`has(tree, Technology,
  "civilian/keen")` est faux) — c'est-à-dire la moitié utile du contrat « l'argument de branche est
  une affirmation sur la ligne ».
- `an_effect_is_granted_by_the_rows_that_name_it` (`global.rs:382`) liste les cinq lignes, et
  vérifie en plus que leurs niveaux sont **exactement 1 à 5** : cinq lignes quelconques ne
  passeraient pas, l'échelle passe.

### 10.4 `registry.rs:382` — l'ordre est celui de l'enregistrement, pas l'alphabet

`single-building` et `alternate-building` sortaient inversés. Le Java tranche en deux endroits, et
les deux concordent :

- déclaration : `api/research/ModResearchRequirements.java:15-18` — `building`,
  `alternate-building`, `single-building`, `research` ;
- enregistrement : `apiimp/initializer/ModResearchRequirementInitializer.java:23-27` — même ordre.

Ce n'est **pas** l'ordre alphabétique (qui commencerait `alternate-building`, `building`,
`research`, `single-building`). Le code suivait l'alphabet : c'est le code qui était faux.
`RequirementKind::ALL` est remis dans l'ordre d'enregistrement (`registry.rs:174-179`). Rien d'autre
ne bouge : `ALL` n'est lu que par `of()` — un `find` sur des ids qui ne se collisionnent jamais
(`registry.rs:189-193`) — et par les tests ; `mod.rs` n'en lit que la longueur.

### 10.5 État de vérification de cette session

Ce qui est **mesuré** :

- les deux fichiers modifiés (`global.rs`, `registry.rs`) passent `rustfmt` (donc parsent) ;
- le mécanisme `const`/`static` et la forme exacte des deux assertions neuves ont été compilés et
  exécutés à part, sur l'hôte, dans les quatre configurations de §10.1 ;
- les attendus de §10.2 à §10.4 sont lus dans les JSON livrés et dans le Java, cités ligne par ligne.

Ce qui **n'est pas** observé : les 64 tests de ce module, y compris les quatre corrigés. La raison
n'est pas dans ce module. `port-check research_api` a été relancé trois fois, et **les trois runs
échouent avant d'atteindre les tests**, sur des `error` de dossiers d'autres agents — et pas le même
jeu d'un run à l'autre, ce qui montre bien que ce chantier bouge sous mes pieds :

| run | erreurs bloquantes | d'où |
| --- | --- | --- |
| 1 | `E0603 module kind is private`, `E0204 Copy`, `E0599 to_text` | `colony_commands/`, `loot_supply/` |
| 2 | + `E0583` × 3 (`surface`, `tags`, `workers`) | `buildings_api/` |
| 3 | `E0583 surface`, `E0432 enough_workers`, `E0277 ?` sur `Option`, `E0308` deux `Refusal` | `buildings_api/` |

Aucune de ces erreurs ne cite `src/research_api/`. Tant que `ported-minecolonies` (lib test) ne
compile pas, le binaire de test n'existe pas et **aucun** test du dépôt ne peut s'exécuter : ce rouge
n'est ni le mien ni contournable depuis mon dossier (corriger `buildings_api/` ou `colony_commands/`
est interdit ici — cinq autres agents y écrivent). Le contrôle doit être relancé une fois ces modules
réparés ; si un des quatre tests retombe rouge, le message dira lequel, et la correction se tranchera
encore contre le Java, pas contre l'assertion.
