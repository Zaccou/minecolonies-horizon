# RAPPORT_AUDIT — `src/manager_02/` contre le Java de MineColonies

Audit de fidélité, 18/11/2026. Aucune compilation lancée (consigne : deux compilations simultanées ont
déjà gelé l'hôte). La commande que j'aurais lancée est en §6.

---

## 0. Point de départ réel

`src/manager_02/` n'avait **ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`**. La liste de travail vient donc,
comme la méthode le prévoit, de `MANQUANT.md` (162 lignes) et des doc-comments des cinq fichiers, et
chaque affirmation qui y cite un `fichier.java:ligne` a été ouverte dans
`/home/zaccou/opencode-server/workspace/minecolonies-src/`.

### Deux prémisses du brief sont fausses, et je les corrige ici plutôt que de les contourner

**1. `manager_02` n'est pas le lot décrit.** Le brief annonce « demande de construction, travail,
recherche et leurs abonnés », 2 668 lignes. Le dossier contient en réalité quatre **registres**, un
**magasin de recettes** et un aide NBT — et fait bien 2 668 lignes de Rust (296 + 804 + 1014 + 332 +
94 + 128), ce qui confirme que c'est ce dossier-là que le brief chiffrait, mais pas ce qu'il décrivait :

| Fichier | Ce qu'il porte | Java |
| --- | --- | --- |
| `building_data.rs` (296) | quel `type` sauvegardé nomme quel `Kind`, et l'alias `home` | `BuildingDataManager.java` (102) |
| `building_extension.rs` (804) | les 3 tags d'une extension, les 14 entrées, les 2 payloads de champ | `BuildingExtensionDataManager.java` (111), `FarmField.java` (288), `PlantationField.java` (127) |
| `custom_recipes.rs` (1014) | le magasin `crafterrecipes/` : deux index, trois tables de côté, une file de retraits | `CustomRecipeManager.java` (445), `CustomRecipe.java` (1001), `LootTableAnalyzer.java` (535) |
| `guard_type.rs` (332) | les 6 types de garde, leurs 6 métiers, 3 sons, 2 compétences | `GuardTypeDataManager.java` (20), `ModGuardTypesInitializer.java` (92) |
| `nbt.rs` (128) | l'écrivain de position et la liste de positions des payloads | `BlockPosUtil.java` |

Les compteurs sont ceux d'avant l'audit ; les tests et les doc-comments ajoutés portent le dossier à
2 968 lignes. Les trois sujets annoncés **sont portés ailleurs**, et je le dis pour qu'aucun lecteur ne
croie à un trou : les ordres de travail sont `src/manager_08/work.rs` (`WorkManager.java:74-518`), les
demandes de construction `src/requests/` + `src/colony_requests/` (le système de requêtes), la
recherche `src/research/` (`tree.rs`, `branch.rs`, `cost.rs`, `effect.rs`, `gate.rs`, `progress.rs`). Je
n'ai touché à aucun de ces dossiers.

**2. « Sans le monde » ne veut pas dire « sans contenu ».** Le brief demande de porter les règles
« sans le monde ». Ici l'intéressant d'un `GuardTypeDataManager` de 20 lignes n'est pas sa règle —
c'est le **contenu du registre** qu'il lit, dans `apiimp/initializer/` ; idem pour
`BuildingExtensionDataManager`, dont la moitié utile est le payload de deux classes. Le module porte
donc des tables complètes, avec la ligne d'initialisation au-dessus de chaque ligne de table — et il le
dit. C'était déjà assumé dans `mod.rs` ; vérifié exact, conservé.

---

## 1. Écarts trouvés et corrigés

### F1 — Compteur faux : « three of those deserialisers can throw »

`building_extension.rs`, note de module.

Ce qui était écrit : *« Three of those deserialisers can throw: `FarmField`'s `Stage.valueOf` … and
`ItemStack.of` on a seed compound without an id, which answers `EMPTY` instead of throwing. »*
La phrase annonce **trois** puis en cite **deux**, dont une qui **ne peut pas** lever.

Ce que le Java dit :

- `FarmField.java:119` — `fieldStage = Stage.valueOf(compound.getString(TAG_STAGE));` : `valueOf("")`
  lève `IllegalArgumentException`. **C'est le seul qui lève.**
- `FarmField.java:117` — `setSeed(ItemStack.of(compound.getCompound(TAG_SEED)))` : `ItemStack.of`
  répond `EMPTY` pour un id absent ou non résoluble, il ne lève pas.
- `PlantationField.java:102` — `BlockPosUtil.readPosListFromNBT(...)`, dont le corps
  (`BlockPosUtil.java:252-262`) est une boucle `getList`/`add` : aucun chemin d'exception.
- `AbstractBuildingExtensionModule.java:141-152` — l'`owner` : `contains` puis `BlockPosUtil.read`,
  qui ne lève pas non plus.

Correction : « **One** of those deserialisers can throw », les trois autres cas nommés avec leur ligne.

### F2 — Compteur faux : « les 468 lignes de `LootTableAnalyzer` »

`MANQUANT.md` §5, et la même erreur dans la note de module de `custom_recipes.rs` (« 468 lines of
loot-table walking »).

Ce que le fichier est : **535 lignes**. `468` n'est pas une longueur, c'est la ligne où commence la
classe `LootDrop` (`:468-534`). L'analyse, c'est `toDrops(LootDataManager, JsonObject)`
(`:93-463`), soit **371 lignes** — les deux surcharges qui la précèdent sont `:56-60` et `:69-83` (celle
que la citation `:80-…` visait tombe au milieu d'un `Log.getLogger().error`, `:79-80`).

Correction : §5 donne `:93-463`, « 371 lignes », et rappelle que `LootDrop` occupe `:468-534` d'un
fichier de 535 lignes ; la note de module dit la même chose.

### F3 — Une doc qui dit l'inverse du champ : la « divergence » de `residence`

`building_data.rs`, note de module (paragraphe « One divergence, inherited and named »).

Ce qui était écrit : `kind_for` accepterait un `residence` **nu** parce que `Kind::from_path` tolère un
nom sans namespace, là où Java en fait `minecraft:residence` et rate le registre.

Ce que le code fait : `kind_for` et `view_kind` passent **toujours** `id.to_string()`, et un
`Identifier` de ce moteur porte **toujours** un namespace —
`.horizon/sdk/api/crates/horizon-core/src/identifier.rs:59-67` : `parse` fait
`split_once(':').unwrap_or(("minecraft", text))`, et `Display` écrit `ns:path` (`:88-92`). La tolérance
de `Kind::from_path` (`src/building/kind.rs:134-140`) n'est donc **jamais atteinte** depuis ce module,
et `kind_for("residence")` répond la même chose que Java (`BuildingDataManager.java:30`, `:63-64`,
`:66`, `:70-71`) : un refus.

Correction : le paragraphe dit maintenant la vérité (« une tolérance que ce fichier n'atteint pas »),
et un test la tient.

### F4 — Ordre d'opérations annoncé « kept » mais non tenu (deux endroits)

**(a) `Extension::from_compound`** — la doc disait « Java's order … the name and the position are read
first (`:36-37`), the registry is asked before anything is produced (`:39`) ». Le code lisait `name`,
puis **le registre**, puis `position`. Java lit `name` (`:36`), `position` (`:37`), puis le registre
(`:39`). Correction appliquée : `let at = nbt::position_in(...)` remonte au-dessus de
`Kind::from_identifier`, avec la citation. Aucun changement de valeur (les deux lectures ne peuvent pas
échouer), mais la doc et le code disent maintenant la même chose.

**(b) `from_record`** — la doc disait « the type and the position are **both** read before the lookup
(`:30-31`) … Java's order, kept ». Le port lit le type, fait le lookup, et la position est lue par
`Building::from_compound` **après**. Je ne peux pas déplacer cette lecture (elle appartient à
`src/building/instance.rs`, un autre agent), donc c'est la doc qui est corrigée : elle dit ce que le
port fait, et pourquoi ce n'est pas observable — `BlockPosUtil.read`
(`api/util/BlockPosUtil.java:190-197`) ne peut pas échouer, un `location` absent ou mal typé valant
`(0,0,0)` (`getCompound` → compound vide, `getInt` → 0).

### F5 — L'identité d'une recette selon `equals` n'était pas portée (le vrai trou)

`CustomRecipe` déclare `equals`/`hashCode` (`core/colony/crafting/CustomRecipe.java:828-855`). Un seul
site du gestionnaire en dépend **de façon observable**, et c'est celui qui change une valeur :

| Site Java | Ce qu'il fait de `equals` |
| --- | --- |
| `:261` puis `:264`, `:267` | `crafterRecipeMap.remove(toRemove)` retire l'entrée de l'id, puis `recipeOutputMap.getOrDefault(...).remove(recipe)` — `List.remove(Object)` retire le **premier élément égal**, qui n'est pas forcément celui dont l'id vient d'être retiré |

Et un second site qui y **ressemble** sans en dépendre, ce qui est précisément le piège :

| Site Java | Ce qu'il fait vraiment |
| --- | --- |
| `:156` | `getRecipes` répond `new HashSet<>(values())`. `HashSet` compare `hashCode` **d'abord**, et `CustomRecipe.hashCode` (`:828-832`) hache `result`, un `ItemStack` — qui ne redéfinit ni `equals` ni `hashCode` (le gestionnaire le dit lui-même à `:191`). Deux recettes égales issues de deux fichiers ont donc deux hachages différents : **elles restent toutes les deux**. Le `Set` ne fusionne que deux recettes partageant la *même instance* de stack, ce que `parse` et `deserialize` ne produisent jamais |

Les six choses comparées par `equals`, et rien d'autre (`:849-854`) :

```text
:849  compareItemStacksIgnoreStackSize(result, that.result)   item + tags, PAS le count
:850  researchIds.equals(that.researchIds)                     Set → l'ordre ne compte pas
:851  excludedResearchIds.equals(that.excludedResearchIds)      Set
:852  Objects.equals(lootTable, that.lootTable)
:853  Objects.equals(requiredTool, that.requiredTool)
:854  inputs.equals(that.inputs)                               List → l'ORDRE compte
```

Ni l'id, ni les counts, ni `alternate-output`, ni `additional-output`, ni les niveaux de bâtiment, ni
`must-exist`, ni `show-tooltip`, ni le bloc intermédiaire. Et le count est ignoré des deux côtés :
`ItemStackUtils.compareItemStacksIgnoreStackSize(a, b)` (`ItemStackUtils.java:472-475`) est
`compareItemStacksIgnoreStackSize(a, b, true, true)` — damage et NBT comparés, taille non ; pour un
élément d'`inputs`, `ItemStorage.equals` (`ItemStorage.java:254-267`) va jusqu'à ignorer l'`amount`.

Ce que le port faisait : `recipes()` rendait **toutes** les valeurs de la map — ce qui est juste, et qui
le reste (voir ci-dessous) — mais `flush()` retirait de l'index de sortie par `stored == &recipe`,
c'est-à-dire par l'égalité **dérivée** de `CrafterRecipe` (tous les champs, id compris). La doc, elle,
disait déjà « one **equal** element » : une doc juste sur une sémantique absente du code.

Correction : `custom_recipe_equals` (privée) implémente les six lignes ci-dessus, et `flush()` l'utilise
à la place de l'égalité dérivée. **Ce n'est pas** `CrafterRecipe::same_recipe`
(`src/crafting/crafter.rs:340-350`), qui répond à une autre question — `isPrecursorRecipeMissing`
(`CustomRecipe.java:771-796`) : id d'abord, entrées en **ensembles** (`containsAll` dans les deux
sens), tags de la sortie ignorés. La doc de la nouvelle fonction dit pourquoi les deux ne doivent pas
être confondues (règle 6 : ne pas dupliquer — ici ce n'est pas un doublon, c'est une autre règle).

**Un demi-correctif que j'ai écrit puis retiré, et je le dis.** Ma première version dédupliquait aussi
`recipes()`, en lisant `new HashSet<>(...)` comme « les recettes égales n'en font qu'une ». C'est faux
en pratique, pour la raison donnée dans le tableau ci-dessus : `hashCode` hache une instance
d'`ItemStack`, donc deux recettes égales ne tombent pas dans le même seau et le `Set` les garde
toutes les deux. J'ai remis `recipes()` à l'identique, et sa doc dit maintenant pourquoi le `Set` ne
fusionne rien — sinon le prochain lecteur « corrigera » dans le mauvais sens. La prémisse non
vérifiable qui reste (la définition de `ItemStack.hashCode` dans vanilla) est en §5.

### F6 — Valeur par défaut différente du Java : une position incomplète

`nbt.rs::positions_in` (donc `PlantationField::read`, `PlantationField.java:102`).

Ce que faisait le port : un élément de liste qui n'est pas une position complète était **jeté**
(`filter_map(position_of)`), avec la justification « contributes nothing rather than a wrong
coordinate ».

Ce que Java fait : `BlockPosUtil.readPosListFromNBT` (`:252-262`) ajoute **une position par compound**,
et `readFromListNBT` (`:271-279`) lit chaque coordonnée avec `getInt`, qui rend **0** pour une clé
absente ou d'un autre type. Une position à moitié écrite est donc `(x, 0, z)` en Java, pas une entrée
disparue — et un `workingPositions` tronqué fait travailler le plantation sur une mauvaise position
plutôt que d'en perdre une. La valeur par défaut du Java est 0, le port en inventait une autre.

Correction : `positions_in` garde un élément par compound et lit chaque coordonnée avec le défaut 0 de
`getInt` (`coordinate`). Un élément non-compound ne contribue toujours rien — c'est juste, parce que
`getList(key, Tag.TAG_COMPOUND)` (`:255`) rend une liste vide quand le tag est une liste d'autre chose.

### F7 — Un refus inatteignable, nommé au lieu d'être caché

`building_data.rs`, `Refusal::Unreadable`. La doc le présentait comme « the case where Java's
`deserializeNBT` threw and it dropped the whole building (`:40-49`) ». En pratique il ne peut pas
sortir : `Building::from_compound` (`src/building/instance.rs:450`) ne refuse rien dès que le `type`
résout — il clampe ce qui dépasse et jette ce qu'il ne sait pas attacher (c'est écrit dans sa propre
doc, `:432-447`), là où Java jette **tout** le bâtiment sur n'importe quelle exception.

Correction : la variante reste (le refus garde un nom pour le jour où ce lecteur grandira) et sa doc
dit maintenant qu'elle est inatteignable **aujourd'hui**, avec la raison. La correction de fond est
dans `src/building/instance.rs`, qui n'est pas à moi.

### F8 — Citations fausses, corrigées une par une

Le brief demande de dire ce que la ligne citée dit vraiment quand la citation est fausse. Table
complète ; « dit » = ce que la ligne citée contient réellement.

| Fichier | Citation | Ce que la ligne dit | Corrigé en |
| --- | --- | --- | --- |
| `building_data.rs` (KEY_TYPE) | `AbstractSchematicProvider.java:171` « written by » | `compound.putInt(TAG_SCHEMATIC_LEVEL, buildingLevel)` — le **niveau**, pas le type | `AbstractBuilding.java:379` (+ `TileEntityColonyBuilding.java:448`) |
| `building_data.rs` (`TypeInvalid`) | `:30;32` | `:32` est une ligne vide | `:30` |
| `building_data.rs`, `mod.rs` | `RegisteredStructureManager.java:172-176` | `:172` est `addBuilding(b)` ; le garde `if (b != null)` est `:170` | `:165-175` |
| `building_extension.rs` (`owner`) | `AbstractBuildingExtensionModule.java:40-41` | la javadoc du champ ; le champ est `:44-45` | `:44-45` |
| `building_extension.rs` (`owner` lu) | `:152-162` pour `deserializeNBT` | `:152` ferme `deserializeNBT` ; `:154` est `@Override` de `serialize` | `:141-152` |
| `building_extension.rs` (`OwnerNotAPosition`) | `:154` | `@Override` ; le test est `:144`, la lecture `:146` | `:144-146` |
| `building_extension.rs` (`isTaken`, `getSqDistance`) | `:118-123`, `:126-129` | corps à `:118-122` et `:124-128` | idem corrigé |
| `building_extension.rs` (tags du champ) | `FarmField.java:43-46` | `:45` est `TAG_MAX_RANGE = "maxRange"`, **déclaré et jamais lu ni écrit** | `:43`, `:44`, `:46` + la note qui le dit |
| `custom_recipes.rs` ×2 | `MANQUANT.md` §3 pour `parseTemplate` | §3 est la forme réseau d'une extension ; `parseTemplate` est **§1** | §1 |
| `custom_recipes.rs`, `MANQUANT.md` §4 | `src/channel/registry.rs:313` « id 129 » | `:313` est `entry(96, …)` ; l'id 129 est `:349` | `:349` |
| `custom_recipes.rs`, `building_data.rs`, `MANQUANT.md`, `mod.rs` | `src/building/instance.rs:373-421` / `:350-421` | `from_compound` est `:450`, `Building::new` `:159` | `:450` (et `:159`) |
| `custom_recipes.rs`, `building_data.rs`, `MANQUANT.md`, `mod.rs` | `src/persistence/workshop.rs:56-124` | `read` va de `:61` à `:109` | `:61-109` |
| `building_data.rs` | `src/building/kind.rs:130-139` | `from_path` commence `:134` | `:134-140` |
| `mod.rs`, `MANQUANT.md` | `src/crafting/crafter.rs:48-52` | la note « is a layer above » est `:49-53` | `:49-53` |
| `custom_recipes.rs` | `src/crafting/crafter.rs:128-360` pour le modèle | `CrafterRecipe` + son `impl` sont `:143-425` | `:143-425` |
| `custom_recipes.rs` (`LootDrop::stacks`) | `:470` pour `getItemStacks()` | `:470` est le champ `stacks` ; le getter est `:492` | `:492` |

---

## 2. Tests ajoutés

Cinq, aucun test existant supprimé, désactivé ou réécrit (tous les ajouts sont des fonctions
nouvelles, insérées avant ou après les existantes). Chaque attente porte ses lignes Java en
commentaire.

| Test | Ce qu'il tient | Java |
| --- | --- | --- |
| `building_data::a_bare_residence_is_minecraft_residence_and_a_miss_like_java` | un `residence` nu devient `minecraft:residence` et **rate**, comme Java ; la tolérance de `Kind::from_path` n'est pas atteignable d'ici | `BuildingDataManager.java:30`, `:63-64`, `:66`, `:70-71` ; `identifier.rs:59-67` |
| `nbt::a_half_written_position_reads_zero_for_the_coordinate_it_lacks` | une position sans `y` vaut `(4,0,-2)`, une coordonnée de type chaîne vaut 0 — pas d'entrée jetée | `BlockPosUtil.java:255`, `:271-279` |
| `custom_recipes::a_removal_takes_the_first_recipe_java_calls_equal_not_the_one_with_the_id` | retirer l'id `alpha` retire quand même `zulu` de l'index de sortie, parce que c'est le premier **égal** — même sortie mais **counts différents** (4 et 1), et l'id ignoré : le map perd `alpha`, la liste perd `zulu` | `:261`, `:264`, `:267`, `:834-855`, `:472-475` |
| `custom_recipes::a_removal_ignores_the_research_order_because_the_two_lists_are_sets` | `["r1","r2"]` et `["r2","r1"]` sont la même recette : retirer l'une retire l'autre de l'index | `:850-851`, `:264` |
| `custom_recipes::a_removal_leaves_a_recipe_whose_research_differs` | `["r1","r3"]` n'est pas `["r1","r2"]` : le retrait ne trouve rien et l'index garde l'entrée périmée — c'est le Java, pas un oubli | `:850-851`, `:264-268` |

Un test qui échoue se tranche contre le Java : si l'un des trois casse un jour, c'est `flush()` qui est
à relire, pas l'attente (la ligne `:264` est sans ambiguïté).

---

## 3. Ce que j'ai vérifié et trouvé juste (pour que l'absence d'écart soit une mesure)

- **Les six types de garde** contre `ModGuardTypesInitializer.java:25-89`, ligne à ligne : `knight`
  (Adaptability/Stamina, son `knight`), `ranger` (Agility/Adaptability, `archer`), `marksman`
  (Agility/Adaptability, `archer`), `huscarl` (Adaptability/Stamina, `knight`), `druid` (Mana/Focus,
  `druid`), `cavalry` (Adaptability/Stamina, `archer`). Les six ids (`ModGuardTypes.java:11-16`), les
  six clés de métier (`:31`, `:42`, `:53`, `:64`, `:75`, `:86`) et les six clés de bouton
  (`JobTranslationConstants.java:12-22`, `:25-35`) sont exactes. `ARCHER_ID = "ranger"`
  (`ModJobs.java:28`) : confirmé, `minecolonies:archer` n'existe dans aucun des deux registres.
- **« Forty-four of the fifty jobs are not guards »** : l'enum `Job` du port a bien **50** variantes,
  six sont des gardes. Compté, pas cru.
- **`getFrom` n'a aucun appelant** : `grep -rn "getFrom"` sur `core/` et `api/` ne rend que la
  déclaration, le proxy et l'implémentation. Exact.
- **Les 14 extensions** et leur ordre contre `BuildingExtensionRegistries.java:24-37` et
  `ModBuildingExtensionsInitializer.java:23-71` : 14, `farmfield` d'abord, tout le reste en
  `PlantationField`. Exact, et les tables du port citent la bonne ligne d'initialisation par entrée.
- **`FarmField`** : `MAX_RANGE = 20`, `DEFAULT_RANGE = 5` (`:40-41`), `int[] radii` à quatre `5`
  (`:58`), ordre `S, W, N, E` (`:53-58`), `Math.min` **sans plancher** (`:211`), `Stage` et ses trois
  icônes (`:240-251`), `nextState` qui boucle (`:166-175`), `valueOf` exact (`:119`). Le port est
  fidèle, y compris le `Math.min` qui garde un rayon négatif.
- **`CustomRecipeManager`** : les cinq tables (`:46`, `:51`, `:57`, `:62`, `:67`), les huit signatures
  (`:87-109`, `:115-121`, `:249-275`, `:152-157`, `:162-165`, `:172-233`, `:138-145`, `:242-247`) et
  l'ordre des écritures (`:89-94` avant `:96-108`, `:360` avant `:361`, `:414` avant `:436`) sont
  exacts. `reset()` vide bien les cinq tables dans cet ordre (`:140-144`).
- **`serializeNetworkData` n'écrit pas la clé du crafter** (`:386-394`) : exact, et `MANQUANT.md` §4
  le dit.
- **`removeRecipes` n'est appelé que depuis `getRecipes`** (`:154`) : exact, un seul autre site est sa
  déclaration (`:249`).
- **`LootDrop.hashCode` sans `equals`** (`:501-505`) : exact, `LootDrop` n'a pas d'`equals`, donc
  `Set<LootDrop>` ne fusionne rien. Le port le dit et n'utilise pas de set.
- **`ItemStorage.equals`** (`:254-267`) et `compareItemStacksIgnoreStackSize` : exact, y compris
  « les tags sont comparés sauf si l'un des deux côtés ignore » (`:266`), et `new ItemStorage(stack)`
  met les deux drapeaux à `false` (`:117-123`).
- **L'asymétrie `home`** : alias sur `createFrom` (`:64-72`) et **pas** sur `createViewFrom`
  (`:77-95`). `HOME_ID = "residence"` (`ModBuildings.java:25`), l'entrée est enregistrée sous
  `"residence"` (`ModBuildingsInitializer.java:245-253`). `largeQuarry` est bien commenté
  (`:643-648`) : le test qui le refuse est juste.

---

## 4. Ce que je n'ai pas corrigé, et pourquoi

1. **`resolveTemplates` — un coin qui diverge.** Java enveloppe le `parseTemplate` **et** la boucle
   d'ajout dans un même `try` (`:286-296`) : si un `addRecipe` levait au 3ᵉ membre d'un template, les
   deux premiers resteraient et le reste du template serait abandonné. Le port, lui, continue les
   membres suivants. Inatteignable en pratique — `add` ne refuse qu'une recette sans id, et
   `parseTemplate` en fournit un par construction (`:430`) — donc je ne l'ai pas changé : ce serait
   inventer une règle d'API pour un cas que Java lui-même ne peut pas produire. Signalé, pas tu.
2. **Le count d'un `result: "minecraft:air"`.** `ItemStackUtils.idToItemStack` résout `air` en
   `ItemStack.EMPTY` (`ItemStackUtils.java:824-827`), et `:341` interdit alors de lui poser un count :
   Java garde `EMPTY`, count 0. `CrafterRecipe::parse` (`src/crafting/crafter.rs`) garde, lui,
   `Some(ItemId minecraft:air)` avec le count du fichier — donc une requête `air`/count 1 peut matcher
   ici et pas en Java. C'est `src/crafting/`, pas `manager_02` : dit, pas touché. Ma
   `custom_recipe_equals` traite déjà `None` et `Some(air)` comme un seul stack, ce qui est la lecture
   fidèle.
3. **Le `i64` de `distance_to`.** `BlockPosUtil.getDistanceSquared` calcule en `long` et **lève** une
   `IllegalStateException` au débordement (`:401-413`) ; le port calcule en `i64` et déborderait
   silencieusement (ou paniquerait en debug) pour des positions voisines de ±2³¹. Non atteignable avec
   des coordonnées réelles de colonie ; signalé pour ne pas le taire.
4. **Les cinq copies de l'écrivain de position** (`MANQUANT.md` §7) : inchangé, la correction demande
   `pub(crate) mod nbt;` dans trois autres dossiers.

---

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé.** Consigne respectée : aucune commande `cargo`, aucun `port-check`. Les
   quatre corrections de code (`custom_recipe_equals` + `flush`, `positions_in`, l'ordre de
   `from_compound`, `custom_recipe_equals` lui-même) sont relues à la main, pas validées par le
   compilateur. La première chose à faire après ce rapport est le run ci-dessous ; les risques que je
   vois sont des emprunts dans `custom_recipe_equals` (`zip` sur `&Vec<Input>`, `sort_unstable` sur
   `Vec<&Identifier>`), pas de la sémantique.
2. **`ItemStack.hashCode` dans vanilla.** C'est la seule prémisse non lue de mes conclusions : les
   sources de Minecraft ne sont pas dans l'arbre, et `CustomRecipe.hashCode` (`:831`) hache `result`,
   un `ItemStack`. Tout ce que je peux prouver, c'est que le gestionnaire écrit lui-même « ItemStacks
   don't override `equals` » (`:191`) ; j'en déduis qu'il ne redéfinit pas non plus `hashCode`, donc
   que le `HashSet` de `getRecipes` ne fusionne pas deux recettes égales. Si cette déduction était
   fausse (si `ItemStack` hachait par valeur), Java fusionnerait et `recipes()` devrait dédupliquer —
   c'est la seule ligne à revoir dans ce cas, et `custom_recipe_equals` est déjà là pour le faire.
   Aucun test n'affirme la fusion, précisément parce que je ne peux pas la prouver.
3. **La forme binaire d'un `ItemStack.EMPTY` sauvegardé.** `FarmField.java:107` écrit
   `seed.serializeNBT()`, et les sources de vanilla ne sont pas dans l'arbre : je ne peux pas dire si
   `EMPTY` donne `{}` ou `{id:"minecraft:air", Count:0b}`. Le port écrit `{}` et relit les deux comme
   « pas de graine », donc c'est sans effet sur les valeurs ; seule une comparaison octet à octet
   contre un monde Java le trancherait.
4. **Les indices de registre sur le réseau** (`MANQUANT.md` §3) : toujours indémontrable depuis cet
   arbre, comme le dit déjà le fichier. Rien de neuf, rien de changé.
5. **Le contenu des `alternate-output` d'un vrai pack.** Je n'ai pas mesuré combien de fichiers
   `crafterrecipes/` réels portent deux recettes java-égales sous un même crafter — donc à quelle
   fréquence le retrait de F5 emporte une entrée qui n'est pas celle de l'id. La règle est portée ; sa
   fréquence dans les données de MineColonies n'est pas mesurée.
6. **`CustomRecipe.deserialize`** (`:886-969`) : lu pour situer l'enjeu de `MANQUANT.md` §4, pas audité
   champ par champ — sa sérialisation appartient à `src/crafting/`, hors de ce dossier.

---

## 6. La commande que j'aurais lancée

```sh
# le wrapper de l'hôte, qui compile et teste sous verrou global :
ssh deb '/home/zaccou/bin/port-check manager_02'

# l'équivalent direct, si le verrou est libre :
ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 manager_02'
```

Les cinq tests ajoutés sont dans `manager_02` et seront pris par les deux formes.
