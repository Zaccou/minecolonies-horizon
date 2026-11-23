# Audit de fidélité — `src/manager_07/` contre le Java de MineColonies

Septième lot de gestionnaires de `core/colony/managers/` : `VisitorManager`, `StandardDataStoreManager`,
`StandardRecipeManager`, `StandardRequestManager`, plus `nbt` (les lectures de tags que les quatre
partagent). 3 266 lignes au départ, 3 677 après les corrections et les neuf tests ajoutés.

## 0. D'où vient la liste de travail, et une contradiction de consigne

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans le module. La liste de travail vient donc
de `src/manager_07/MANQUANT.md` (les dix sections qui déclarent ce qui n'est pas porté) et des
doc-comments `//!` des cinq fichiers — c'est-à-dire, en pratique, de **toutes** les affirmations qui y
citent un `fichier.java:ligne`. Chacune a été ouverte et comparée.

**Contradiction de consigne, dite au lieu d'être contournée.** La consigne donne le module à auditer
comme `src/manager_07/`, mais nomme le livrable `src/render/RAPPORT_AUDIT.md` et dit « tu n'écris QUE
dans `src/render/` ». `src/render/` est le dossier d'un **autre** lot (il a son propre `MANQUANT.md`
et ses fichiers ont bougé le 18/11 à 15 h). Écrire dedans aurait cassé le travail d'un autre agent.
J'ai donc suivi la règle 1 (« tu n'écris que dans `src/manager_07` ») et le titre (« audit de
`src/manager_07/` ») : tout est écrit dans `src/manager_07/`, rien dans `src/render/`.

## 1. Méthode

1. Les cinq fichiers du module lus en entier, puis **chaque** citation Java ouverte dans
   `/home/zaccou/opencode-server/workspace/minecolonies-src/src/main/java/com/minecolonies/…`.
2. Les quatre classes de défauts cherchées en premier : compteur faux, refus qui ne cite qu'un de ses
   deux sites, doc inverse du champ, argument renommé.
3. Correction minimale et ciblée, avec la ligne Java au-dessus du code ; test ajouté pour chaque règle
   qui n'en avait pas ; **aucun test supprimé**.
4. **Aucune compilation lancée** (règle 5). La commande que j'aurais lancée est en §6.

## 2. Défauts de code corrigés

### 2.1 Un état qui survit à un rechargement sans que Java le laisse survivre — `needs_reset`

**Ce que le module affirmait.** `Loaded::needs_reset` : « no store book, **a key that was not read**, or
a version under `CURRENT_VERSION` ».

**Ce que fait le code (avant).** `loaded.needs_reset = book_missing || self.version < CURRENT_VERSION`.
Les clés non lues étaient bien *rapportées* dans `mends`, mais **jamais comptées** : une sauvegarde qui
dit `Version = 15`, porte son livre de magasins et perd **une** des sept clés de jeton ne demandait
aucun `reset`.

**Ce que dit Java.** `executeDeserializationStepOrMarkForUpdate` marque pour mise à jour quand la clé
manque (`StandardRequestManager.java:557-561`) **et** quand la lecture lève (`:563-572`) ;
`markForUpdate` écrit `version = -1` (`:577-580`) ; `updateIfRequired` remet à zéro tout ce qui est
sous `UpdateHandler.getCurrentVersion()` (`:663-669`). Une clé illisible est donc un **reset**, même
sur une sauvegarde qui se déclare à jour.

**Correction.** `loaded.needs_reset = book_missing || !loaded.mends.is_empty() || self.version <
CURRENT_VERSION`, avec le commentaire qui nomme `markForUpdate`.

**Tests.** `a_key_that_was_not_read_wipes_the_system_even_at_version_fifteen` (une clé absente, version
15, reset demandé, clé nommée), `a_token_key_of_the_wrong_kind_is_unreadable_and_wipes_the_system`.

### 2.2 Une clé de jeton du mauvais type lue comme le jeton `0`

**Ce que fait le code (avant).** `read_token` passait le tag à `token_of`, qui répondait `Ok(0)` pour
tout ce qui n'est pas un compound : une clé `RequestIdentitiesStoreId` contenant une chaîne devenait le
jeton `0`, silencieusement, et Java n'aurait jamais gardé ce système.

**Ce que dit Java.** L'extracteur est `CompoundTag::getCompound` (`:468-497`) : une valeur qui n'est
pas un compound répond **un compound vide**, `StandardFactoryController.deserialize` n'y trouve ni
`NType` ni `Type` et lève (`StandardFactoryController.java:291-300`), le `catch` de `:563-572` marque
pour mise à jour. C'est une clé illisible, pas un jeton zéro.

**Correction.** `read_token` ouvre l'enveloppe ([`payload`]) puis refuse explicitement :
`MendReason::Unreadable` quand il n'y a pas de compound, `MendReason::NotExpressible { msb, lsb }`
(raison **ajoutée**) quand le UUID ne tient pas dans l'`i32` du port — Java, lui, le garde.

### 2.3 Une entrée de magasin sans `Token` rangée sous le jeton zéro

**Ce que le module affirmait, et testait.** `Mend::DefaultToken` : « No `Token` on the entry, or a
`Token` that is not a compound: Java's `getCompound` answers an empty one and `getLong` answers `0`, so
the store files itself under the zero token ». Un test entier —
`a_missing_token_files_the_store_under_the_zero_token_as_java_does` — verrouillait cette lecture.

**Ce que dit la ligne citée.** `StandardDataStoreManager.java:124` lit
`controller.deserialize(tag.getCompound(NbtTagConstants.TAG_TOKEN))`. `getCompound` répond bien un
compound vide, mais `StandardFactoryController.deserialize` **ne s'arrête pas là** : sans `NType` ni
`Type` il ne trouve aucune fabrique et lève (`StandardFactoryController.java:291-300`). Le `try` de
`:122` couvre les deux appels et le `catch` de `:128-131` **jette l'entrée**. Java ne range rien sous
zéro : il perd le magasin. Le commentaire citait donc un site (`getLong`) que le code n'atteint jamais.

**Correction.** `Mend::DefaultToken` supprimé, `SkipReason::NoToken` ajouté ; une entrée sans `Token`
exploitable est **écartée et nommée**, comme Java. Le test est retourné contre le Java, avec les lignes
qui le prouvent, et non réécrit pour passer.

**Tests.** `a_missing_token_costs_the_entry_as_java_does` (remplace le test faux),
`a_token_with_neither_half_is_not_a_token`.

### 2.4 Le formulaire NBT de Java n'était pas lu : toute sauvegarde Java se relisait comme un seul magasin sous `0`

**C'est le défaut le plus lourd du module, et il n'était dit nulle part.** Le
`StandardFactoryController` **enveloppe** tout ce qu'il sérialise :
`serialize(CompoundTag)` répond `{NType: <short>, Data: <ce que la fabrique a rendu>}`
(`StandardFactoryController.java:267-268`), et `deserialize` ne rend à la fabrique que
`compound.getCompound(NBT_DATA)` (`:305` ; branche héritée `Type` en `:291`). Cela couvre :

- les **sept jetons** et **le livre** de `StandardRequestManager` (`:437-445`) ;
- le `Token` **et** le corps de chaque entrée de magasin (`StandardDataStoreManager.java:104-105`,
  `StandardRequestIdentitiesDataStore.java:103`) ;
- **chaque recette** (`StandardRecipeManager.java:101`, `RecipeStorageFactory.java:117`).

Le port cherchait `Id_MSB`/`Id_LSB` à la racine de l'enveloppe : dans une vraie sauvegarde Java, **tous**
les jetons se lisaient `0` (donc une seule entrée, les autres en `Duplicate`) et le livre restait
opaque. Autrement dit : le port ne savait pas relire un fichier Java, et son `MANQUANT.md` ne le disait
pas.

**Correction.** `datastores::payload` ouvre l'enveloppe (`{NType|Type, Data}` → `Data`, sinon le
compound tel quel) et les trois chemins de lecture l'utilisent : `Book::read` (entrée **et** jeton
intérieur), `Manager::load` (les sept clés **et** le livre), `RecipeBook::read`.

**Ce qui n'est **pas** corrigé, et qui est maintenant écrit** : le port **écrit** encore la forme nue.
Un serveur Java ne peut donc pas relire un fichier écrit ici (`NType` est un identifiant par fabrique,
table `SerializationIdentifierConstants` que ce crate ne porte pas) — c'est `MANQUANT.md` §11, avec la
conséquence exacte.

**Tests.** `the_controller_envelope_is_unwrapped_on_the_way_in` (magasin),
`a_save_java_wrote_is_read_through_the_controller_envelope` (gestionnaire),
`a_recipe_java_wrote_is_read_out_of_its_controller_envelope` (recettes).

### 2.5 Un livre présent mais illisible traité comme un livre absent — et l'inverse

**Ce que le module affirmait.** « Java's `if (dataStoreManager == null) reset()` is at `:499-502`: a
present but empty book is *not* null. » La règle est juste, mais le code l'appliquait à l'envers : un
`DataStores` qui n'est pas un compound était traité comme **absent** (`Missing` + reset), alors que
Java y voit un compound vide que le contrôleur refuse (`:563-572` → `markForUpdate`, et
`dataStoreManager` reste nul → `reset()` en `:499`).

**Correction.** Trois cas distincts, chacun nommé : absent → `Missing` + reset ; présent sans compound →
`Unreadable` + reset ; présent et lisible, même vide (`{List: []}`) → **pas** de reset.

**Test.** `a_book_that_reads_is_not_a_missing_book_even_when_it_holds_nothing` couvre les deux bords.

### 2.6 Une recette dont la sortie primaire a un compte nul était gardée

`StandardRecipeManager.java:115` garde une recette si `!recipe.getPrimaryOutput().isEmpty()`. Le port
ne regardait que l'identifiant d'item. `ItemStack.save` écrit aussi `Count`, et `ItemStack.isEmpty` est
vrai pour un item d'air **ou** un compte nul. Le port gardait donc une recette que Java jette.

**Correction.** `primary_is_empty` lit `Count` (byte sur disque, lu par `nbt::int`), défaut `1` comme
`ItemStack.of`. La doc qui disait « `getItem() == AIR && count == 0` » (mauvais opérateur, et le compte
jamais lu) est corrigée.

**Test.** `a_primary_output_of_zero_count_is_empty_as_java_says`.

## 3. Compteurs faux et citations fausses corrigés

Aucun de ces points ne change le comportement ; chacun faisait mentir une doc qui sert de référence.

| Où | Ce qui était écrit | Ce que dit le Java | Correction |
| --- | --- | --- | --- |
| `datastores.rs:1` | « The **nine** data stores of the request system » | `core/…/data/` contient neuf fichiers : **huit** magasins et le conteneur | « the container of the request system's data stores » |
| `datastores.rs:5` | « the **six** stores it holds » | `setup` en enregistre **cinq** (`StandardRequestManager.java:129-133`) ; trois autres appartiennent à un bâtiment, un métier de craft, un métier de livreur | « eight … five of them » |
| `datastores.rs` (constantes) | `AbstractTokenFactory.java:26` / `:27` | `NBT_MSB` = `:18`, `NBT_LSB` = `:19` | lignes corrigées |
| `datastores.rs` | `token_of` ← `AbstractTokenFactory.java:44-73`, `getLong` en `:66-67` | les deux `getLong` sont en `:59-60` | ligne corrigée |
| `datastores.rs` | `Token` réécrit par le magasin en `StandardRequestIdentitiesDataStore.java:101` | le `put(TAG_TOKEN, …)` est en **`:103`** | ligne corrigée (doc + test) |
| `requestmanager.rs:10` | « the manager itself is **nine** token slots » | sept champs `IToken` (`:65-77`) : cinq magasins + deux résolveurs ; neuf, c'est le nombre de **clés NBT** | « seven token slots (`:65-77`) » |
| `requestmanager.rs` | `getRequest` qui lève ← `RequestHandler.java:57-70` | `getRequest` est en **`:602-610`** ; `:57-70` est la fin de `createRequest` et le début de `registerRequest` | ligne corrigée |
| `requestmanager.rs` | le tableau d'états ← `RequestHandler.java:328-520` | `cleanRequestData` est en **`:565`**, hors de l'intervalle cité | `:328-565` |
| `requestmanager.rs` (doc de `assign`) | « returns null when none is found (`:218-221`), **state untouched** » | `return null` est en **`:224`**, et l'état n'est pas intact : la requête reste en `ASSIGNING` posée en `:130`. Et une affectation **réussie** la fait passer en `IN_PROGRESS` dans le même appel (`:244-273`) | doc réécrite : les deux moitiés sont nommées, avec le choix du port (deux étapes, `assign` puis `begin`) |
| `requestmanager.rs` (doc de `deliver`) | « the resolver is that decides », cité par `AbstractRequest.java:137-154` | le résolveur passe la requête en `RESOLVED` (`AbstractWarehouseRequestResolver.java:233`) et l'échelle du gestionnaire la termine (`RequestHandler.java:354-357`) | citations exactes ajoutées |
| `mod.rs:17` | « **Three of the four** take their data from `crate::requests` » | un seul fichier importe `crate::requests` : `requestmanager` (`visitors`, `datastores`, `recipes` n'en importent rien) | « One of the four … » + ce que font les trois autres |
| `recipes.rs` | `INPUT_TAG` ← `:58`, `ALTOUTPUT_TAG` ← `:70`, `LOOT_TAG` ← `:82`, `Token` ← `:135` | `:52`, `:57`, `:77`, et le `Token` est écrit en **`:117`** | lignes corrigées |
| `recipes.rs` | « the **two** places where tag equality is stricter than `equals` » | trois : compte (`:551`), **dégâts** (`matchDamage = false`, `ItemStackUtils.java:513`), fusion des entrées (`RecipeStorage.java:348-420`) | trois, avec les deux paramètres nommés |
| `recipes.rs` (doc de `SkipReason::NoToken`) | « `deserialize` throws and the catch at `:121-124` eats it » | `:121-124` garde le `recipes.put`, pas le `deserialize` de `:114` ; c'est le contrôleur qui répond **null** (`StandardFactoryController.java:307-311`) et `:115` qui jette le null | les deux sites nommés |
| `recipes.rs:52` | « the cost is stated in `MANQUANT.md` §4 » | §4 parle du formulaire réseau des magasins ; le coût du `reset` n'était écrit nulle part | nouveau §12 |
| `datastores.rs` | « `MANQUANT.md` §3 says what a reader would need » | le désaccord réseau est §4 (§3 = les paquets) | §4 |
| `requestmanager.rs` | réouverture de requête : « `MANQUANT.md` §5 names it » | §5 = `IRecipeStorage` ; la réouverture est §6 | §6 |
| `visitors.rs` (`TickPlan::respawn`) | le spawn ← `:935` | `:935` est le commentaire « we don't spawn an entity if we are traveling » ; l'appel est `spawnOrCreateCivilian(…, true)` en **`:972`** | ligne corrigée |
| `MANQUANT.md` §5 | `RecipeStorage` « fait **780** lignes », `equals` sur « **quatorze** champs », `:547` | 909 lignes ; **onze** champs ; `compareItemStacksIgnoreStackSize` en `:551` | corrigés, liste des onze champs donnée |
| `MANQUANT.md` §9 | « les **six** magasins typés » | cinq getters (`:600-631`) | cinq |
| `MANQUANT.md` §7 | titre « quatre suites impossibles », corps qui n'en nomme que trois | six cas dans le `switch`, deux représentés → quatre absents, `FAILED` oublié dans le corps | `FAILED` nommé |

## 4. Tests ajoutés (aucun supprimé, un retourné contre le Java)

| Fichier | Test | Règle prouvée |
| --- | --- | --- |
| `datastores` | `a_missing_token_costs_the_entry_as_java_does` *(remplace `…under_the_zero_token…`)* | `:124` + `StandardFactoryController.java:291-300` : l'entrée tombe, elle n'est pas reclassée |
| `datastores` | `a_token_with_neither_half_is_not_a_token` | idem, avec un `Token` compound mais sans `Id_MSB`/`Id_LSB` |
| `datastores` | `the_controller_envelope_is_unwrapped_on_the_way_in` | `:104-105` + `:305` : jeton et corps sortent du `Data` |
| `requestmanager` | `a_save_java_wrote_is_read_through_the_controller_envelope` | `:437-445` : les sept clés et le livre traversent l'enveloppe |
| `requestmanager` | `a_key_that_was_not_read_wipes_the_system_even_at_version_fifteen` | `:557-561`, `:577-580`, `:665` |
| `requestmanager` | `a_token_key_of_the_wrong_kind_is_unreadable_and_wipes_the_system` | `:468-497`, `:563-572` |
| `requestmanager` | `a_book_that_reads_is_not_a_missing_book_even_when_it_holds_nothing` | `:499-502` dans les deux sens |
| `recipes` | `a_primary_output_of_zero_count_is_empty_as_java_says` | `:115` + `ItemStack.save`/`isEmpty` |
| `recipes` | `a_recipe_java_wrote_is_read_out_of_its_controller_envelope` | `:101`, `:114`, `:117` |

## 5. Corrections de doc sans changement de comportement

- `datastores.rs` : nouvelle note « Java's factory controller wraps every value, and this port writes it
  bare », et `MANQUANT.md` §11 qui dit ce que ça coûte et ce qu'il faudrait pour le fermer.
- `MANQUANT.md` §12 : le `reset` de recettes que Java peut défaire (`:132-136` laisse `nbtCache` et
  `dirty`, donc le `write` suivant `:99-106` réécrit la liste d'avant). Divergence assumée du port, avec
  son prix — elle n'était écrite nulle part.
- `requestmanager.rs` : `Loaded::needs_reset` porte maintenant les **trois** voies de Java, pas une
  phrase qui en promettait trois.

## 6. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé** : la consigne l'interdit, et deux compilations simultanées ont déjà gelé
   l'hôte. Commande à lancer :
   ```sh
   ssh deb '/home/zaccou/bin/port-check manager_07'
   ```
   (ou `ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 manager_07'`).
   **Je ne prétends pas que c'est vert** : les changements sont lus et relus, pas exécutés.
2. **Les sources vanilla ne sont pas sur le disque.** `ItemStack.isEmpty` (`air || count <= 0`),
   `ItemStack.save` (`Count` écrit seulement si ≠ 1) et `ItemStack.of` (défaut 1) sont donc cités de
   mémoire : la règle du §2.6 est celle de Minecraft 1.20.1, pas une ligne que j'ai pu ouvrir ici.
3. **`SerializationIdentifierConstants`** (les `short` de `NType`) n'a pas été ouvert : sans la table des
   fabriques, la forme exacte de l'enveloppe en **écriture** reste hors d'atteinte (§11). Je n'ai vérifié
   que ce qui est **lu** : `{NType|Type, Data}` → `Data`.
4. **`ColonyView.java:633-643`** (le renvoi d'un id non positif vers la carte des visiteurs), cité par
   `manager_01/views.rs` et donc par `visitors.rs:12` : lu en survol, pas confronté ligne à ligne — ce
   n'est pas mon dossier.
5. **Le corps des quatre étapes de `UpdateHandler`** (`InitialUpdate`, `ResetRSToStoreJobInResolvers`,
   `ResetRSToUpdateRestaurantResolver`, `ResetRSToRemoveAssistantCookResolver`) : seuls leurs
   `updatesToVersion()` (0, 13, 14, 15) ont été vérifiés, pas ce que leur `update(type, manager)` fait.
   Le port les remplace par une affectation à `CURRENT_VERSION`, ce qui suppose qu'aucune ne laisse de
   travail observable sur un système vide — **non vérifié**.
6. **`Tokens::store`** garde un `unwrap_or(0)` sur `Kind::ALL.iter().position(…)` : silencieux mais
   inatteignable aujourd'hui (les cinq variantes sont dans `ALL`). Non corrigé, signalé.
7. Les affirmations qui restent en place parce que la ligne citée les confirme, et que je n'ai donc pas
   touchées : `:337`/`:173`/`:148`/`:682` (les quatre tailles annoncées), `:65`+`:298` (compteur de
   visiteurs), `:75`/`:87`/`:99`/`:106`/`:111`/`:119` (les six branches de `registerCivilian`),
   `:171-216` (`sendPackets`), `:238-292` (`spawnOrCreateCivilian`), `:304-331` (l'échelle des suites),
   `:101-108` (`{Token, Value}`), `:137-145`+`:152-162` (le désaccord réseau), `:129-133` (l'ordre des
   cinq magasins), `:594-595` (l'ordre du tick), `:18-19` (`HALF_A_BLOCK`, `SLIGHTLY_UP`).
