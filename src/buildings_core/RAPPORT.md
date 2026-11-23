# `buildings_core` — rapport

Agent : portage du **cœur des bâtiments** (`core/colony/buildings/`, 8 fichiers, 4 472 lignes).
Écriture limitée à `src/buildings_core/`. Aucun autre fichier touché : ni `lib.rs`, ni `Cargo.toml`,
ni un module voisin, ni `data/`, ni `assets/`.

## 1. La prémisse du brief est en partie fausse, et c'est la première chose à dire

Le brief demande « l'enregistrement, les niveaux et leurs coûts, l'emplacement, l'ouvrier assigné, la
montée de niveau et ce qui la refuse, la destruction et ce qu'elle rend ». **Tout cela est déjà porté**,
et le brief le dit lui-même (4 fichiers sur 8 couverts). Voici où, mesure en main :

| Demande | Où c'est déjà |
| --- | --- |
| les 54 types, l'enregistrement | `building::Kind` (54, macro unique), `colony_buildings::{catalog, key}` (157 clés, 279 attaches) |
| les niveaux et leurs coûts | `building::Building::set_level`, `building::CostTable` |
| l'emplacement | `building::{Site, Footprint, Requirements, Rules, Standing}` |
| l'ouvrier assigné | `building::Building::{can_assign_citizens, hire, fire}` |
| la montée, et ce qui la refuse | `building::behaviour::{amelioration, pose}`, `Standing::check_upgrade`, 22 refus nommés |
| la destruction, et ce qu'elle rend | `building::behaviour::casse` (`Pickup`, `Removal`, `Cleanup`, ordre de `destroy`) |
| le plafond par type | `building::behaviour::max_level` (`DefaultBuildingInstance`, `BuildingMysticalSite`) |

C'est `AbstractBuilding`, `AbstractSchematicProvider`, `DefaultBuildingInstance` et
`BuildingMysticalSite` : les quatre fichiers « couverts ». **Je n'ai rien réécrit de tout ça.** Créer un
second modèle du bâtiment aurait été le contraire de la consigne 6.

Ce qui restait vraiment, ce sont les **trois fichiers que personne n'avait pris**, et qui sont bien
« ce que tout bâtiment partage » dès qu'une hutte contient quelque chose, se défend, ou se construit :

| Fichier porté | Lignes Java | Ce qu'il porte |
| --- | ---: | --- |
| `AbstractBuildingContainer` | 229 | les coffres de la hutte, sa priorité de ramassage, ce que l'ouvrier garde sur lui |
| `AbstractBuildingGuards` | 815 | le poste, l'anneau de patrouille et son minuteur, la mine, la laisse de ralliement, les trois bonus |
| `AbstractBuildingStructureBuilder` | 572 | où le constructeur s'est arrêté, les fluides à évacuer, l'ordre de travail qu'il tient |

## 2. Mesures

| Mesure | Valeur |
| --- | --- |
| Fichiers écrits | 5 (`mod`, `nbt`, `container`, `guards`, `builder_state`) + ce rapport + `MANQUANT.md` |
| Lignes | **2 480** de Rust, dont **1 618** de code (commentaires de source compris) et **862** de tests |
| Tests | **44**, tous verts (`builder_state` 14, `guards` 14, `container` 9, `nbt` 5, `mod` 2) |
| Références `fichier.java:ligne` | dans chaque doc de règle et sur chaque constante |
| APIs ajoutées au SDK | **0** |

**Dépassement assumé du budget de lignes** (800–1 200 visés) : le code fait 1 618 lignes, le double des
848 lignes de test mises à part. La raison est la règle 3 — chaque constante et chaque refus porte sa
ligne Java — plus trois fichiers de référence là où les autres modules en couvrent un seul. Je préfère
le dire que rogner les sources ou descendre sous 40 tests.

## 3. Les refus, demandés par le brief

Le brief demande « les refus (pas de place, niveau maximum, ouvrier absent) ». **Ces trois-là existent
déjà** (`Refusal::FootprintTooSmall`, `AlreadyMaxLevel`, `NotBuilt`/`Vacant` dans `src/building`), et je
ne les ai pas redupliqués. Mes trois fichiers ont leurs propres refus, chacun nommé sur sa variante :

| Refus | Ce que Java fait | Ligne |
| --- | --- | --- |
| `NotAMine` | ne fait **rien** et garde l'ancienne mine | `AbstractBuildingGuards.java:506-521` |
| `NoGuardAssigned` | `NoSuchElementException` sur un itérateur vide | `:416` |
| `UnknownProgressStage` | `ArrayIndexOutOfBoundsException` → `Colony.loadColony` **perd la colonie** | `AbstractBuildingStructureBuilder.java:217` |
| `ProgressWithoutStage` | accepte `null` puis lève un NPE dans `serializeNBT` | `:249` |
| `NoWorkOrder` | rend `null` et remet l'id à 0 | `:523-527` |
| `OrderNotMine` | idem, sur `getClaimedBy() != getID()` | `:528-533` |

## 4. Six choses que la lecture du Java a révélées

### 4.1 Deux orthographes de position dans la même classe

`AbstractBuildingContainer` écrit sa liste de coffres avec `NbtUtils.writeBlockPos` (`:107`) — clés
**`X`, `Y`, `Z`** — et `AbstractBuildingGuards` écrit ses cibles de patrouille avec
`BlockPosUtil.write` (`:254`) — clés **`x`, `y`, `z`**. Les deux lecteurs sont aussi exclusifs :
`NbtUtils.readBlockPos` lit les capitales, `BlockPosUtil.read` les minuscules, et **un lecteur qui ne
trouve pas la clé répond 0**, pas une erreur.

Conséquence : une liste de coffres lue avec le mauvais lecteur donne des coffres en `0,0,0`, sans un
seul message. Le port écrit **strictement** (`nbt::position_upper` contre `nbt::position`) et lit
**tolérant** (`nbt::position_either`), avec un test qui prouve que les deux formes ne sont pas le même
tag (`nbt.rs::the_two_spellings_are_not_the_same_tag`). C'est le genre de bug qu'on ne trouve qu'en
lisant les deux appelants.

### 4.2 L'ordinal d'étape est un format de sauvegarde, pas un ordre de lecture

`progressStage.ordinal()` (`:249`) et `values()[…]` (`:217`) suivent l'ordre de **déclaration** de
`BuildingProgressStage.java:6-17`, où `WEAK_SOLID` est le **dixième**. Or `crate::ai::facts::Stage`
liste les mêmes dix étapes dans l'ordre où un poseur les parcourt, avec `WeakSolid` en **troisième**.
Écrire un `ordinal()` avec cette table-là ferait relire `WEAK_SOLID` (9) comme `BUILD_SOLID` (2) — une
sauvegarde corrompue sans erreur. `ProgressStage` est donc sa propre énumération, et
`builder_state.rs::the_saved_ordinal_is_the_declaration_order_not_the_walking_order` tient les deux
tables séparées.

### 4.3 Une étape absente vaut 0, et c'est `CLEAR`

`deserializeNBT` ne teste pas la clé `newProgressStage` (`:217`) : `getInt` répond 0. Une sauvegarde
avec une position et sans étape est donc un `CLEAR` en cours. Le port copie ça et le teste. En
revanche, une position **sans** étape est refusée à l'écriture, parce que `progressStage.ordinal()`
lèverait un NPE.

### 4.4 Le poste du garde est lu sans condition

`guardPos = NbtUtils.readBlockPos(compound.getCompound(NBT_GUARD))` (`:232`) est exécuté même quand la
clé manque : `getCompound` rend un compound vide et `readBlockPos` rend trois zéros. Une sauvegarde
sans `guard` met donc le poste à `0,0,0`, **pas** sur la hutte. Le port garde ça et le teste ; c'est
une curiosité, pas une règle à « corriger ».

### 4.5 `NBT_JOB` n'est jamais écrit

`:83` déclare `NBT_JOB = "guardType"` et **aucun `put` du fichier ne l'utilise** ; la tâche vient du
réglage `guardType` du module (`getTask`, `:301-305`). Le port garde la constante pour que l'absence
soit écrite, et n'écrit pas de clé morte.

### 4.6 La priorité de ramassage est lue sans borne

`alterPickUpPriority` borne `0..=10` (`:124`, `AbstractDeliverymanRequestable.java:15`) mais
`deserializeNBT` copie l'entier tel quel (`:87`). Une sauvegarde à 99 reste à 99 jusqu'à la prochaine
modification. Le port copie, et le test le dit.

## 5. Deux raccordements que je n'ai pas faits, et qui sont à l'orchestrateur

`src/buildings_core` ne réécrit aucun module voisin. Deux faits existants devraient se nourrir de ce
modèle, et **ne sont aujourd'hui jamais remplis** :

| Fait | État mesuré | Ce que le modèle donne |
| --- | --- | --- |
| `ai::facts::BuildingFacts.pickup_priority` (`src/ai/facts.rs:363`) | affecté à `0` en un seul endroit, la valeur par défaut (`:411`) ; personne ne le remplit | `container::PickUpPriority` — 5 par défaut, donc `> 0` pour toute hutte |
| `entity_ai::facts::GuardFacts.patrol_point` (`src/entity_ai/facts.rs:976`) | `None` par défaut (`:1052`), jamais rempli | `guards::Guard::next_target` — l'anneau, le temporaire, la laisse |

**Conséquence mesurable du premier** : dans `ai::worker::dump_inventory`, les deux branches gardées par
`pickup_priority > 0` (`src/ai/worker.rs:1070`, `:1085-1087`) **ne s'exécutent jamais** aujourd'hui,
parce que le fait vaut toujours 0. Java, lui, a 5 par défaut. Brancher `PickUpPriority` sur ce fait
suffit à les rallumer ; ce n'est pas un changement de modèle, c'est une ligne dans
`ai/facts.rs` — un fichier que je n'ai pas le droit de toucher.

## 6. Vérification

**`module-check buildings_core` → VERT, 44 tests passés, 0 échec.** C'est l'outil juste ici :
`port-check` compile l'arbre de travail partagé, que les autres agents cassent en continu, et surtout
son `lib.rs` ne déclare pas mon module — d'où six passes à « 0 test » (`7817 filtered out`,
0 occurrence de `buildings_core` dans le binaire). `module-check` exporte l'arbre dans
`/tmp/verify-mod`, remet `lib.rs` à HEAD, **déclare explicitement les modules demandés**, compile et
lance leurs tests. C'est la mesure qui compte.

Ce que le premier passage a trouvé, et que j'ai corrigé **dans les tests, pas dans le code** (règle du
dépôt : un test qui échoue se tranche contre le Java) :

| Test faux | Attente | Ligne qui tranche |
| --- | --- | --- |
| `fifty_one_identical_updates…` | je comptais 50 mises à jour silencieuses ; il y en a **51**, parce que le garde est `progressCounter > COUNT_TO_STORE_POS` et que le 51ᵉ trouve encore 50 | `AbstractBuildingStructureBuilder.java:377` |
| `the_rally_leash_is_manhattan…` | je croyais la laisse de 500 active hors colonie ; Java joint les deux conditions par `\|\|`, donc **sans `TELESCOPE` tout point hors colonie est hors de portée**, même à 300 blocs | `AbstractBuildingGuards.java:578` |

`port-check buildings_core` sur l'arbre partagé reste ROUGE, mais aucune de ses erreurs ne cite
`src/buildings_core/` (mesures : `E0603 module cost is private` ×5, `E0618 LadderStep`,
`E0599 Stonemason` sur `jobs::job::Job`, `E0716` temporaires — toutes dans des modules d'autres
agents, en cours d'écriture).


## 7. `MANQUANT.md`

Huit sections, chacune avec ce que le port fait à la place : la carte de tags du tile entity, les trois
branches de garde qui écrivent ailleurs (bannière, événement d'IA, saturation), la vue client,
la rétention d'objets (`buildingRequiresCertainAmountOfItem`), les onze méthodes qui délèguent au
module de ressources, `markDirty` rendu comme un drapeau, et les capacités Forge.
