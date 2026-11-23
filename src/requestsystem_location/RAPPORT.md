# L'adresse d'un objet demandable — état du port

Source Java : `api/colony/requestsystem/location/` — **3 fichiers, 101 lignes**
(`ILocatable` 18, `ILocation` 37, `ILocationFactory` 46), mesurés sur cet arbre.
Le port n'en comptait **aucune occurrence** avant ce module.

Port : `src/requestsystem_location/` — **4 fichiers, 1 893 lignes, 41 tests.**

| Fichier | Lignes | Ce qu'il porte |
| --- | ---: | --- |
| `mod.rs` | 268 | les trois contrats en tête, `Refusal` (19 variantes, chacune avec sa ligne Java) |
| `address.rs` | 458 | `Location` (les deux bras de Java), `Site`, `Entities`, égalité/hachage/ordre, `Display` |
| `factory.rs` | 977 | `LocationFactory`, les deux usines, charge utile (`Pos`/`Dim`, `Id_MSB`/`Id_LSB`), enveloppe `NType`/`Data` |
| `locatable.rs` | 190 | `Locatable`, un implémenteur réel (une hutte) et un refus réel (un citoyen) |

**Le brief visait 400 à 700 lignes : ce module les dépasse de loin, et voici où.**
Les tests (41, pas 25) et la documentation qui porte une ligne Java par règle en
font l'essentiel — 1 893 lignes pour 101 lignes de Java, quand les modules voisins
sont à 1 100-1 700 pour des sources dix fois plus grosses. Si le budget de lignes
prime sur la couverture, les deux tests de raccord
(`a_saved_requester_location_is_the_payload_this_module_writes`,
`the_two_ids_are_the_ones_the_registration_table_holds`) et les six tests de refus
de charge utile sont ceux à retirer, pour ~250 lignes.

**Ce module n'a pas encore été exécuté, et voici exactement où il en est.** Deux
passes de `ssh deb '/home/zaccou/bin/port-check requestsystem_location'` (30/11,
verrou global) rendent **ROUGE sur `src/compat_journeymap/`** — un module neuf d'un
autre agent, non suivi par git, avec onze erreurs de type (`options::Value` sans
`PartialEq` ni `Debug`). Ce dossier-ci produit **zéro diagnostic** dans les deux
sorties : les imports résolvent, les corps typent, aucune lint. Ce qui reste non
vérifié : **les 41 tests**, que `cargo test` ne peut pas compiler tant que la
caisse ne build pas. Dès que `compat_journeymap` compile, une passe de
`port-check` donne le verdict des tests.

```sh
ssh deb '/home/zaccou/bin/port-check requestsystem_location'
```

---

## 1. Le contrat, méthode par méthode

### `ILocation` (`ILocation.java:11-37`) → `address::Location`

| Méthode Java | Sort ici |
| --- | --- |
| `getInDimensionLocation()` (`:20`) | **Portée** par `Location::place`, qui rend un `Site` (position incluse). Le type de position est **délégué** à `base::ident::Site` (un `[i32; 3]`), pas réinventé. |
| `getDimension()` (`:28`) | **Portée** par le même `place`. Le type de dimension est **délégué** à `base::Dimension` (`base/ident.rs:38-50`). |
| `isReachableFromLocation(ILocation)` (`:36`) | **Portée** par `Location::is_reachable_from` ; la règle elle-même est **déléguée** à `base::ident::is_reachable` (`base/ident.rs:126-132`), qui la tenait déjà de `StaticLocation.java:66-70`. Divergence assumée : la relation est symétrique (voir §4). |

Les membres propres aux deux implémentations :

| Membre Java | Sort ici |
| --- | --- |
| `StaticLocation.getInDimensionLocation/getDimension/getDimension` (`:41-58`) | **Délégués** au `Site` porté par `Location::Fixed`. |
| `StaticLocation.equals` (`:73-91`) | **Porté** par l'égalité dérivée de l'enum : dimension puis bloc, exactement. |
| `StaticLocation.hashCode` (`:93-99`) | **Porté** par le `Hash` dérivé. La *valeur* entière de Java n'est pas reproduite — un code de hachage n'est ni sauvegardé ni comparé entre implémentations, seule la relation compte. |
| `StaticLocation.toString` (`:101-105`) | **Porté** dans `Display`, espace de fin compris. |
| `EntityLocation.getInDimensionLocation` (`:71-84`) | **Porté** avec un refus : `UnknownEntity` au lieu de `BlockPos.ZERO`. |
| `EntityLocation.getDimension` (`:91-105`) | Idem, au lieu de `Level.OVERWORLD`. |
| `EntityLocation.checkEntity` (`:40-63`) | **Délégué** à `Entities::place_of` : le guest n'a ni `ServerLifecycleHooks` ni `WeakReference<Entity>`. Le coût est dit dans `address.rs`. |
| `EntityLocation.getPlayerEntity` (`:120-130`) | **Refusé** : le port n'a aucun type d'entité. `MANQUANT.md` M-5. |

### `ILocatable` (`ILocatable.java:8-18`) → `locatable::Locatable`

| Membre Java | Sort ici |
| --- | --- |
| `getLocation()` (`:16-17`) | **Porté** par `Locatable::location`, qui rend `Result<Location, Refusal>`. **Aucun implémenteur Java à copier** (voir §2) ; deux implémenteurs portés : une hutte (`Ok`) et un citoyen (`NotLocatable`). |
| `@NotNull` (`:16`) | **Remplacé** par le `Result` : l'annotation n'est vérifiée par rien en Java, et `EntityLocation` la viole déjà. |

### `ILocationFactory` (`ILocationFactory.java:13-46`) → `factory::LocationFactory`

| Membre Java | Sort ici |
| --- | --- |
| `getNewInstance(controller, T)` (`:45`) | **Porté** par `LocationFactory::get_location`. Statique : `NoDimension` là où Java prend `Level.OVERWORLD` (`StaticLocation.java:204`). Entité : l'identifiant, en forme `Id_MSB`/`Id_LSB`. |
| `getNewInstance(controller, T, Object...)` **default** (`:27-35`) | **Porté** par `LocationFactory::with_context` ; chaque usine applique **sa** règle : l'entité refuse tout contexte (Java ne surcharge pas, `:207-212`), la statique en exige exactement un et c'est la dimension (Java surcharge, `:179-192`). |
| `IFactory.getSerializationId` (`IFactory.java:36`) | **Porté** : 3 et 4, vérifiés contre `rs_factory::VERIFIED_IDS`. |
| `IFactory.getFactoryOutputType` (`:22`) | **Porté** en nom de classe (`LocationFactory::output`) : `TypeToken` suppose un `Class`, absent en wasm. |
| `IFactory.getFactoryInputType` (`:30`) | **Porté** en constantes (`POSITION_INPUT`, `ENTITY_INPUT`) : une usine a une seule entrée, une méthode n'apporterait rien. |
| `IFactory.serialize(controller, output)` (`:58`) | **Porté** par `payload` / `LocationFactory::payload`, et l'enveloppe par `write`. |
| `IFactory.deserialize(controller, nbt)` (`:69`) | **Porté** par `address_in` / `LocationFactory::address`, et l'enveloppe par `read`. |
| `IFactory.serialize/deserialize(FriendlyByteBuf)` (`:79`, `:90`) | **Refusés** : `mod_api` n'a pas de `FriendlyByteBuf`. `MANQUANT.md` M-4. |
| `IFactoryController` en paramètre | **Retiré** : aucune des deux usines ne le lit (elles appellent un constructeur, `StaticLocation.java:191`, `EntityLocation.java:211`). Seule `BuildingBasedRequesterFactory.java:44` demande un jeton au contrôleur, et ce n'est pas une usine d'adresse. |
| enregistrement dans le contrôleur | **Refusé** : `rs_factory::Refusal` n'a pas de variante pour six de nos refus. `MANQUANT.md` M-3 ; l'enveloppe est écrite ici avec **les clés** du contrôleur et un test la fixe octet pour octet. |

---

## 2. Les prémisses du brief, vérifiées une par une

**1. « `ILocatable` : ce qu'un objet localisable expose » — l'interface n'est
implémentée ni appelée nulle part.**
`grep -rn Locatable minecolonies-src` répond **une seule ligne**, sa propre
déclaration. Aucune classe ne l'implémente, aucune interface ne l'étend, aucun
appel ne la nomme. Le nom `getLocation()` est redéclaré **onze fois**, sans
lien : `IRequester.java:28`, `AbstractRequestResolver.java:40`,
`StandardPlayerRequestResolver.java:164`, `StandardRetryingRequestResolver.java:223`,
`BuildingBasedRequester.java:80`, `AbstractBuilding.java:1946`,
`AbstractBuildingView.java:622`, `AbstractEntityCitizen.java:541`,
`EntityCitizen.java:963`, `VisitorCitizen.java:151`,
`RequestWindowCitizen.java:115`. Java n'unifie pas ça ; le port le fait, et le
dit. `Locatable` est donc la *traduction* du contrat, pas sa copie.

**2. « le refus quand l'objet n'a pas d'adresse stable » — Java n'a aucun refus.**
Les trois getters portent `@NotNull` (`ILocatable.java:16`, `ILocation.java:19`,
`:27`), annotation que rien ne vérifie à l'exécution, et chaque implémenteur rend
un champ. `Refusal::NotLocatable` est **du port**, et le seul cas réel qu'il
couvre (le citoyen) vient d'une primitive absente, pas d'un choix de style.

**3. « `ILocation` : identifiant, dimension, position » — vrai pour moitié, et
pas pour les deux bras à la fois.** `StaticLocation` n'a **aucun identifiant** :
son identité est (dimension, bloc). `EntityLocation` n'a **que** l'identifiant :
la dimension et la position sont lues sur l'entité à chaque appel, et remplacées
par `BlockPos.ZERO` / `Level.OVERWORLD` quand elle a disparu (`:76-79`,
`:96-100`). C'est pour ça que `Location` est un **enum à deux bras** et non une
structure à trois champs : une structure aurait dû inventer un identifiant à la
hutte, ou une position à l'entité.

**4. « `ILocationFactory` avec ses refus nommés » — les quatre n'existent pas
tels quels dans Java.** Identifiant inconnu → `getFactoryForSerializationId`
rend `null` (`StandardFactoryController.java:217`) alors que son interface promet
une exception (`IFactoryController.java:133-137`) ; dimension absente →
`Level.OVERWORLD` (`:204`) et `getString` → `""` (`:173`) ; coordonnées hors
bornes → **masquées** par `BlockPos.asLong` (`:156`), donc une *autre* adresse ;
objet non localisable → impossible, Java répond toujours. Les quatre variantes du
port sont donc des **ajouts**, chacune citée à sa ligne, ce que le brief demandait
implicitement (« le refus ») sans que le Java les contienne.

**5. « Raccorde-toi à `colony_requests`, `colony`, `base`, `building` » — fait.**
`base::ident::Site` est le bras fixe (pas un second type de position),
`base::Dimension` le nom de dimension, `base::ident::is_reachable` la règle de
joignabilité, `colony_requests::Token` l'identifiant 128 bits (le même que
`AbstractTokenFactory` sauvegarde), `colony::{Colony, Building, Citizen}` les
objets localisables, `manager_07::building_requester::save::pack/unpack` le
`BlockPos.asLong` (seul exemplaire du dépôt). Aucun identifiant n'est recréé.

---

## 3. Ce que j'ai trouvé faux ailleurs dans le dépôt

**a. `manager_07/building_requester/save.rs:101-104` écrit une charge utile là où
Java écrit une enveloppe.** Java : `compound.put(NBT_LOCATION, controller.serialize(getLocation()))`
(`BuildingBasedRequester.java:53`), et `controller.serialize` produit
`{NType, Data}` (`StandardFactoryController.java:262-271`). Le module déjà porté
écrit directement `{Pos, Dim}` sous `Location` : **une sauvegarde écrite par ce
port n'est pas relisible par un serveur Java, et inversement** — et comme
`getLocation()` d'un `BuildingBasedRequester` est *toujours* une `StaticLocation`,
c'est la totalité des requêteurs qui est concernée.

Ce n'est pas corrigé ici (hors dossier). Le test
`a_saved_requester_location_is_the_payload_this_module_writes` le **fige** :
`payload()` rend exactement les octets de ce module, `address_in` les relit,
`read` les refuse par `NoSerializationId` — ce qui prouve que la différence est
bien l'enveloppe et pas autre chose. Le correctif est d'une ligne :
`write(&location)?` au lieu du compound à la main.

**b. `base/ident.rs:11` annonce `ILocation` → `Positioned` sans réserve.** C'est
vrai pour `StaticLocation` seulement : `EntityLocation` n'a de position que tant
que l'entité vit, et Java répond `BlockPos.ZERO` sinon. La table de ce module
aurait dû dire « un bras sur deux ». Le commentaire de `base/ident.rs:22-25` le
reconnaît pourtant (« the entity variant is the exception »), mais la ligne du
tableau, non.

---

## 4. Les divergences assumées, chacune tenue par un test

1. **Égalité d'une adresse suivie = son UUID.** Java hérite `Object.equals` :
   deux `EntityLocation` du même UUID sont inégales, et `deserialize`
   (`:191-198`) en construit une neuve à chaque lecture — une adresse rechargée
   ne retrouve donc jamais son entrée de map. Le port fait de l'UUID l'identité.
   Test : `a_tracked_address_is_equal_by_its_id_and_never_to_a_fixed_one`.
2. **Entité disparue = refus**, pas `0,0,0`/overworld. Tests :
   `an_entity_that_left_the_world_is_refused_by_name`, et côté `Locatable`,
   `a_citizen_has_no_address_and_says_which_piece_is_missing`.
3. **Joignabilité symétrique.** Java répond selon le côté interrogé
   (`:113-118` contre `:66-70`) : une adresse morte dit `false`, son vis-à-vis
   vivant dit « même dimension que ta dimension de repli ». Test :
   `an_entity_that_left_the_world_is_refused_by_name` (les deux sens).
4. **Pas de dimension = refus**, pas `Level.OVERWORLD`. Test :
   `the_static_factory_does_not_pick_the_overworld_for_the_caller`.
5. **Hors grille = refus**, pas masquage. Bornes : x/z ±2^25−1, y ±2^11−1, ce que
   `BlockPos.asLong` peut tenir (26/26/12 bits). Tests :
   `a_position_outside_the_packed_grid_is_refused_by_its_axis`,
   `a_position_outside_the_grid_is_refused_on_the_way_to_the_save`,
   `a_hut_outside_the_packed_grid_refuses_its_address`.
6. **Trous de sauvegarde = refus nommés** (`Pos`, `Dim`, `Id_MSB`/`Id_LSB`).
   Tests : `a_payload_without_a_dimension_is_refused`,
   `a_payload_without_a_position_is_refused`,
   `an_entity_payload_missing_a_half_is_refused`,
   `a_position_of_another_kind_is_refused_and_named_by_its_key`,
   `a_dimension_of_another_kind_is_refused_and_named_by_its_key`,
   `a_narrower_integer_reads_as_the_long_it_was_meant_to_be`.
7. **Charge utile ambiguë = refus.** Java ne peut pas l'écrire ; un fichier
   corrompu peut la contenir. Test : `a_payload_naming_both_shapes_is_refused`.
8. **`Display` d'une adresse suivie = son id.** Java imprime
   `EntityLocation@1b6d3586`, qui change à chaque exécution, alors que cette
   chaîne est une ligne de fenêtre (`ui_window_01::rally`, `Tower::location`).
   Test : `a_tracked_address_displays_the_same_text_twice`.

Une neuvième chose n'est pas une divergence mais un **ajout utile** : un ordre
total (`Ord`), parce que les sauvegardes du port sont des `BTreeMap` et qu'un
ensemble d'adresses doit produire les mêmes octets à chaque exécution. Java n'en
a pas ; aucun test ne le compare à Java, et c'est dit dans le doc de l'impl.

---

## 5. Les 41 tests, par fichier

| Fichier | Tests | Ce qu'ils tiennent |
| --- | ---: | --- |
| `address.rs` | 10 | égalité exacte, hachage = clé de map (les deux saveurs), joignabilité par dimension seule, nether ≠ overworld, résolution par le monde, entité disparue, bornes de grille par axe, `Display` de Java, `Display` stable |
| `factory.rs` | 26 | aller-retour des deux charges utiles, long packé ≠ trois entiers, les six trous, ambiguïté, enveloppe des deux sortes, identifiant inconnu avant la charge utile, quatre trous d'enveloppe, ids contre la table du contrôleur, noms de classe, contexte statique (0/1/2/non-nom/vide) et hors grille, pas d'overworld par défaut, contexte entité refusé, entrée entité, mauvais genre dans les deux sens, largeurs tolérées, raccord octet pour octet avec `manager_07` |
| `locatable.rs` | 4 | une hutte nomme son bloc et la dimension de sa colonie, la même adresse que son requêteur, un citoyen refuse, une hutte hors grille refuse |
| `mod.rs` | 1 | 19 refus, 19 noms distincts, tous hors du namespace `lang` |

---

## 6. Ce qui n'est pas porté, et où c'est dit

| Manque | Pourquoi | Où |
| --- | --- | --- |
| codec réseau des deux adresses | pas de `FriendlyByteBuf` dans `mod_api` | `MANQUANT.md` M-4 |
| `EntityLocation.getPlayerEntity()` | le port n'a aucun type d'entité | M-5 |
| enregistrement dans `rs_factory::Controller` | `rs_factory::Refusal` n'a pas les variantes | M-3 |
| l'adresse d'un citoyen | `UUID.nameUUIDFromBytes` = MD5, absent | M-2 |
| une maison pour `pack`/`unpack` et les lectures de tag | 4 copies privées + 1 publique ailleurs | M-1 |
