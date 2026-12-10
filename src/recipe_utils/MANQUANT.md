# MANQUANT — `src/recipe_utils`

Sept choses que ces règles demandent et que ce dépôt ne peut pas fournir depuis
`src/recipe_utils/`. Chacune dit **ce que je voulais faire**, **ce que j'ai fait à
la place**, et **quelle pièce manque**. Aucune n'est contournée par du code fictif.

---

## §1 — `TexturedBlocks` : « ce bloc est-il retexturable ? »

**Ce que je voulais faire.** `GenericRecipeUtils.isDomumRecipe` (`:117-127`) :
`output.getItem() instanceof BlockItem && blockItem.getBlock() instanceof
IMateriallyTexturedBlock`.

**Où j'en suis.** La première moitié **existe** dans le SDK :
`Host::item_block(item: ItemKey) -> Option<BlockKey>`
(`crates/horizon-mod-vocab/src/host/block_states.rs:56`) est exactement
`instanceof BlockItem` + `getBlock()`. C'est la seconde moitié qui manque : aucun
crate de `.horizon/sdk/api/crates/` ne nomme `IMateriallyTexturedBlock`, qui est un
type de **Domum Ornamentum**, pas de MineColonies ni d'Horizon.

**Ce que j'ai fait.** `recipe_utils::TexturedBlocks`, une méthode, et
`is_domum_recipe(recipe, blocks)` / `filter_inputs(…, blocks)` qui la reçoivent.
Le prédicat est donc testable (deux tests le prouvent), mais **son implémentation
réelle n'existe pas** : en l'état, un appelant ne peut pas construire l'objet.

**Les deux routes possibles, aucune n'est dans mon périmètre d'écriture :**

1. **Une table de contenu** : les blocs de Domum portés dans `port-domum/` (53
   blocs, 363 fichiers) sont une liste finie et vérifiable. Un module qui possède
   ce contenu peut répondre « oui » pour chaque id qui s'y trouve, après
   `Host::item_key` → `Host::item_block`. Coût : la table doit être tenue à jour
   si Domum change ; c'est une jointure contenu, pas une règle.
2. **Un `[[native.bridge]]`** vers la classe de Domum, qui répond au *type* et non
   à la liste d'ids. Coût : lie le mod à un build exact du jeu
   (`[native] horizon`), comme tout le chemin natif.

**Conséquence mesurée.** Tant que la route 1 ou 2 n'est pas branchée,
`filter_inputs` sur une recette Domum utilisera toujours `fallback_accept = true`
(la recette n'est jamais reconnue comme Domum) si l'appelant passe une
implémentation vide. C'est dit, pas masqué : le comportement par défaut n'est
**pas** celui de Java pour les recettes Domum.

---

## §2 — `GenericRecipe.restrictions` : le champ que `crafting_api` n'a pas

**Ce que je voulais faire.** `GenericRecipeUtils.create` (`:61-68`) construit
`GenericRecipe.builder(storage).withRestrictions(…).withLevelSort(…)` : les
restrictions **sont un champ du recipe** (`GenericRecipe.java:52`, `:422-426`), et
`filterInputs` les recopie en reconstruisant la recette
(`GenericRecipe.java:62-74`).

**Ce que j'ai fait.** `crafting_api::recipes::GenericRecipe`
(`crafting_api/recipes.rs:561-582`) n'a pas ce champ, et je n'écris pas dans ce
fichier. J'ai donc `Restricted { recipe: GenericRecipe, restrictions:
Vec<Restriction> }`, plus `Restricted::filter_inputs` pour rendre la garantie de
Java (« le filtre garde les lignes »).

**Ce qui manque.** Un champ `restrictions` sur `GenericRecipe` (ou un type qui
l'enveloppe dans `crafting_api`). Ajout : `GenericRecipeUtils.create` devient une
poignée de lignes et `Restricted` disparaît. Ce n'est pas une demande d'API
nouvelle : la classe Java a le champ depuis toujours.

---

## §3 — `RequestState` : treize états contre cinq

**Ce que je voulais faire.** `IRequestFactory.getNewInstance` (`:57-66`) prend un
`RequestState` en troisième position, et la désérialisation passe **l'état
sauvegardé** (`StandardRequestFactories.java:117-121`).

**Où j'en suis.** `requests::State` a cinq valeurs (`requests/request.rs:56-75`)
et `requests/mod.rs:33-41` explique pourquoi : l'ordinal des treize états de Java
(`RequestState.java:99-118`) ne tient pas dans un enum à cinq. `recipe_utils`
accepte donc les cinq, et **refuse silencieusement** les huit autres : un
`RequestFactory::new_instance` ne peut pas recevoir `REPORTING`, `REPORTED`,
`ASSIGNING`, `RESOLVING`, `RESOLVED`, `FOLLOWUP_IN_PROGRESS`, `RECEIVED`,
`FINALIZING`, `FAILED`.

**Ce qui manque.** Le modèle d'état à treize valeurs (ou une table de
correspondance documentée sauvegarde ↔ cinq). Sans lui, un appelant qui lit une
sauvegarde Java doit décider lui-même quoi faire des huit états manquants — et
`recipe_utils` ne le fera pas à sa place.

**Ce que ça coûte concrètement.** Une requête `IN_PROGRESS` sauvegardée se relit
correctement (elle est dans les cinq). Une requête `RECEIVED` sauvegardée ne se
relit pas ; c'est `crate::colony_requests::transition` qui décide, pas ce module.

---

## §4 — Les vingt `IRequestFactory` concrets

**Ce que je voulais faire.** Porter `StandardRequestFactories.java` : 20 classes
(`ItemStackRequestFactory`, `DeliveryRequestFactory`, `ToolRequestFactory`, …),
chacune construisant sa classe de requête avec `(requester, token, state, input)`.

**Où j'en suis.** `rs_factory/init.rs:31-96` **nomme** les 59 usines déclarées par
`StandardFactoryControllerInitializer.onPreInit` mais n'en installe que deux
(`IntegerFactory`, `TypeTokenFactory` — `rs_factory/init.rs:118`). Les vingt
usines de requête sont dans la liste `DECLARED` et pas dans `OWNED`.

**Ce que j'ai fait.** Le **contrat** seulement : `RequestFactory` (trois méthodes
= Java's trois surcharges) plus `slots()`, la validation du tableau typé. Les
implémentations manquent parce que leurs sortes de requête (`StandardRequests$…)`
n'existent pas non plus : `crate::requests::Request` est un seul type
(`requests/request.rs:130-140`) qui ne porte ni `Stack`, ni `Delivery`, ni `Tool`.

**Ce qui manque.** Les vingt classes de requête. C'est un module entier, pas une
poignée de lignes ; le rapport le dit plutôt que d'écrire seize `todo!()`.

---

## §5 — `Tree` : où vivent les enfants d'une requête

**Ce que je voulais faire.** `RequestUtils.requestChainNeedsPlayer` (`:30-55`)
lit `request.hasChildren()` et `request.getChildren()`.

**Où j'en suis.** `requests::Request` n'a pas de liste d'enfants :
`requests/mod.rs:22-27` le dit (« request chains … because a parent is a second
entry in the manager's map ») et `requests/request.rs:130-140` n'a que
`assigned_to`. `colony_requests::Chain` modélise *l'ordre d'interrogation des
résolveurs*, pas la parenté (`colony_requests/chain.rs`).

**Ce que j'ai fait.** `Tree`, deux méthodes (`request(token) -> Option<Node>`,
`resolver(token) -> ResolverKind`), `Node { state, children }`. Une implémentation
au-dessus du vrai gestionnaire a besoin d'une table `token → enfants`
quelque part ; personne ne la tient encore.

**Ce qui manque.** `addChild` / `getChildren` sur le modèle de requête
(`AbstractRequest.java:245-248`, `:327-345`), ou une carte `parent → enfants`
dans `colony_requests`. Sans l'un des deux, `chain_needs_player` est correct mais
personne ne peut l'appeler sur des données réelles.

---

## §6 — `Stack` n'a pas de composants : la moitié NBT de la clé de fusion

**Ce que je voulais faire.** `addDelivery` fusionne avec
`compareItemStacksIgnoreStackSize` (`InventoryUtils.java:2815`), qui compare
**item + NBT** et ignore le compte.

**Où j'en suis.** `inventory::Stack` est `{ item: ItemName, count: u32 }`
(`inventory/stack.rs:70-73`) et le dit lui-même : « this port carries none »
(`:93-98`). `ItemName` est un id sans composant.

**Ce que j'ai fait.** `merge_deliveries` fusionne sur l'id d'item seul. Deux
pioches en diamant **abîmées** à des niveaux différents sont **une** pile ici et
**deux** en Java. C'est pour ça que l'entrée de livraison n'est pas la même dans
les deux cas, et ce n'est pas une décision de ce module : c'est le modèle de pile.

**Ce qui manque.** Un composant / patch NBT sur `Stack` (ou un type de pile
« exacte » comme `crafting_api::ExactMatch`, `storage.rs:280`). `crafting_api`
sait déjà porter les drapeaux (`ignore_nbt`, `ignore_damage`) sur `ItemStorage` ;
c'est l'`inventory::Stack` qui ne les a pas.

---

## §7 — La carte JEI ne peut pas porter un argument

**Ce que je voulais faire.** `calculateRestrictions` produit des
`Component.translatable(clé, arg1, arg2)` (`:38-56`) — une clé **et ses
arguments**.

**Où j'en suis.** `compatibility::recipes::JobRecipe.restrictions` est
`Vec<&'static str>` (`compatibility/recipes.rs:472-500`) : des clés nues, sans
argument. Une restriction `levelrestriction` a besoin de `min` **et** `max` ; une
`minresearch` a besoin du nom.

**Ce que j'ai fait.** `Restriction` + `Arguments` (`recipe_utils::restriction`) :
la clé et les nombres, séparés mais typés, et `Restriction::key()` pour le
côté clé.

**Ce qui manque.** Un porteur par carte, dans `compatibility` :
`Vec<Restriction>` dans `JobRecipe` (le type est dans `recipe_utils`, donc
`compatibility` peut l'importer — c'est une dépendance dans le bon sens, de
l'affichage vers la règle), ou un `Vec<(clé, Arguments)>`. En l'état, une carte
construite depuis `JobRecipe` affiche le **nom** de la règle et perd ses nombres.

---

## Ce qui n'est PAS manquant, et a été vérifié

Deux choses que j'attendais manquantes et qui ne le sont pas — dites ici pour
qu'on ne les cherche pas deux fois :

- **`IRecipeStorage`** : porté. `crafting_api::recipes::RecipeStorage`
  (`crafting_api/recipes.rs:57`), avec `cleaned_input`, `primary_output`,
  `alternate_outputs`, `grid_size`, `source`, et un `Builder`
  (`:365-490`) qui rejoue `processInputsAndTools`.
- **`GenericRecipe.builder(IRecipeStorage)`** : porté aussi.
  `crafting_api::recipes::GenericRecipe::from_storage`
  (`crafting_api/recipes.rs:584-607`) est exactement `:294-309` — un emplacement
  d'un élément par entrée nettoyée, sortie principale puis alternatives.

C'est pour ça que `recipe_utils` ne définit **ni** `Storage` **ni**
`GenericRecipe` : ma première version les avait, la lecture de `crafting_api/` les
a fait supprimer (voir `RAPPORT.md` §3).

---

## §8 — Aucun site d'appel de production dans l'arbre (T-0153, 10/12/2026)

**Mesure.** Hors `src/recipe_utils/`, `grep recipe_utils src/` ne rend que
`src/lib.rs:195` (`pub mod`) et de la documentation. Les cinq familles ci-dessus
n'ont aucun appelant runtime : seuls leurs tests les appellent. Le ticket
T-0153 interdisait d'inventer un appel que Java ne fait pas et bornait
l'écriture aux six `.rs` de ce dossier — dont aucun n'est une fonction de tick,
un gestionnaire de paquet, un initialiseur de registre ni un gestionnaire de
commande. Il n'y a donc **rien à brancher depuis ce périmètre** ; ce §8 tient
lieu de site manquant, pour le module appelant comme pour celui-ci.

| Fonction | Appelant Java réel | Ce qui manque côté Rust |
|---|---|---|
| `create` / `filter_inputs` | `RecipeAnalyzer.java:96` / `:74` (`core/colony/crafting/`) | pas de `RecipeAnalyzer` porté ; champ `restrictions` absent de `GenericRecipe` (`crafting_api/recipes.rs:561`) ; §1, §2 |
| `calculate_restrictions` / `display_name` | `GenericRecipeUtils.java:32-59`, `:129-151` | `JobRecipe.restrictions` sans arguments (`compatibility/recipes.rs:497`) ; `ResearchTree` sans impl. de production (`research::Tree` n'a pas de nom, `research/tree.rs:124`) ; §7 |
| `chain_needs_player` | `RequestUtils.java:30-55` via `InteractionValidatorInitializer.java:140` | ni enfants ni résolveur (`manager_07/requestmanager.rs:616-617`) ; prédicat identité (`interaction_registry/validators.rs:370`) ; §5 |
| `add_delivery` / `merge_deliveries` | `AbstractRequest.java:403,410` via `AbstractWarehouseRequestResolver.java:289` | `Request` sans liste de livraisons (`requests/request.rs:130,138`) ; §6 |
| `slots` / `RequestFactory::build` | `IRequestFactory.java:32-67` via `StandardRequestFactories.java:117-121` | fabriques concrètes absentes (2/59, `rs_factory/init.rs:45,121`) ; §3, §4 |

**Pour brancher demain** : élargir le périmètre d'écriture aux modules
appelants (`crafting_api`, `compatibility`, `requests`/`colony_requests`,
`rs_factory`, `interaction_registry`), lever §1-§7, puis ajouter l'appel dans
le flux runtime correspondant avec sa citation Java — pas dans un test.
