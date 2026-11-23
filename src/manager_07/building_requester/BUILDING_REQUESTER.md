# Rapport — `manager_07::building_requester` : BuildingBasedRequester

Sources demandées : `core/colony/requestsystem/requesters/BuildingBasedRequester.java` (125 lignes)
et `api/colony/requestsystem/requesters/IBuildingBasedRequester.java` (20). J'y ai joint la fabrique
qui le construit, `requesters/factories/BuildingBasedRequesterFactory.java` (79), parce que **la
position du détenteur ne se lit nulle part ailleurs** (`:42-45`).
Écrit : `mod.rs` (refus nommés), `requester.rs` (le détenteur, le trait, la recherche),
`save.rs` (les deux clés), `BUILDING_REQUESTER.md`, `MANQUANT.md`.

**Vérification : `port-check building_requester` → `test result: ok. 17 passed; 0 failed`**, puis
`port-check: VERT`. Aucun avertissement ni erreur ne cite mes trois fichiers (vérifié par
`cargo test --no-run 2>&1 | grep -B3 building_requester` → rien).

**Deux runs rouges sont venus d'ailleurs, et l'orchestrateur doit le savoir** : entre 20:14 et 20:52 le
crate n'a pas compilé à cause d'autres dossiers (modules en cours d'écriture dans
`entity/visitor/`, `commands/citizen_admin/`, `ai_work_09/`), puis — plus gênant — deux fichiers se
sont retrouvés terminés par une déclaration **vide** :

```
src/game_events/mod.rs:172        pub mod ;
src/colony_buildings/mod.rs:369   pub mod ;
```

Les deux ont disparu depuis (un `pub mod attacking_player;` correct a pris la place du premier). Rien
de tel dans `manager_07/mod.rs`, dont la ligne `pub mod building_requester;` était déjà posée. Si un
script ajoute des `pub mod <nom>;`, il lui arrive d'écrire un nom vide : c'est à regarder côté
orchestrateur, pas dans mon dossier.


**Rien n'est écrit hors de `src/manager_07/building_requester/`** : pas de `pub mod`, pas de
`Cargo.toml`, pas de `data/`. `pub mod building_requester;` était déjà posé par l'orchestrateur
(`src/manager_07/mod.rs:124`).

---

## 1. Le test qui compte, et ce qu'il rend

> « une demande émise par un bâtiment rend le bâtiment et la colonie du Java ; le même bâtiment
>  détruit rend le refus nommé, pas une demande orpheline. »

`requester.rs::a_request_from_a_hut_carries_that_hut_and_that_colony` : `held()` rend
`Held { colony, building }` — la colonie du `manager.getColony()` (`:107`) et le bâtiment du
`getBuilding` (`:123`) — et `requester()` en tire le `requests::Requester` que `Request::new` exige
(nature + position). La requête est créée dans le test, donc la chaîne
**bâtiment → propriétaire → requête** est exercée en entier.

`requester.rs::a_demolished_hut_is_a_named_refusal_and_not_an_orphan` : la hutte retirée de la
colonie, `held()` rend `Refusal::NotInColony { colony: 7, at: [10, 64, 10] }`, et `requester()` rend
**le même refus** — il n'y a pas d'autre chemin vers un `Requester`, donc pas de requête sans
propriétaire.

**Une réserve que je dois dire** : ce second test passe sur un détenteur **neuf**. Sur un détenteur
qui a déjà répondu une fois, le Java garde la hutte en cache et répond encore (`:113-116`) ; c'est
porté tel quel et prouvé par `the_first_answer_is_kept_after_the_hut_is_gone`, qui teste aussi
`forget()`, l'invalidation que Java n'a pas. Détail en §3.

---

## 2. Ce qui est porté, règle par règle

| Règle | Java | Où | Test |
| --- | --- | --- | --- |
| les deux champs et le cache (`location`, `requesterId`, `building`) | `:29-33` | `requester.rs:104-116` | — (structure) |
| constructeur à trois champs | `:35-39` | `BuildingRequester::new` | — |
| la fabrique : lieu = position de la hutte + dimension de la colonie, jeton neuf | `BuildingBasedRequesterFactory.java:42-45` | `BuildingRequester::on_building` | `the_location_is_the_hut_block_in_the_colonys_dimension` |
| `getId` | `:73-76` | `id()` | `the_holder_says_which_colony_which_hut_and_which_module` |
| `getLocation` (`@NotNull`) | `:78-83` | `site()`, `at()`, `dimension()` | idem |
| `getInDimensionLocation` d'un lieu fixe | `StaticLocation.java:43-46` | `at()` | idem |
| recherche : colonie nulle → vide, sans rien mémoriser | `:118-121` | `Refusal::NoColony` | `no_colony_is_the_refusal_java_answers_with_an_empty_optional` |
| recherche : `colony.getRequesterBuildingForPosition(...)` | `:123`, `Colony.java:1366-1371` | `held()` | `a_request_from_a_hut_carries_that_hut_and_that_colony` |
| la carte est indexée **par position exacte** | `ICommonRegisteredStructureManager.java:48-51` | `held()` | `only_the_hut_block_itself_names_the_hut` (trois positions, dont deux à un bloc) |
| le refus de Java = `Optional.empty()`, une seule réponse pour « démolie » et « jamais là » | `:123` | `Refusal::NotInColony` | `a_demolished_hut_is_a_named_refusal_and_not_an_orphan` |
| le cache : `building != null` → on rend, sans jamais réinterroger | `:113-116` | `building()`, `cached()` | `the_first_answer_is_kept_after_the_hut_is_gone` |
| nom d'affichage : la hutte, sinon `Component.literal("<UNKNOWN>")` | `:97-102` | `display_name()`, `UNKNOWN_NAME` | `the_display_name_is_the_hut_or_the_unknown_literal` |
| les deux clés `Location` / `Id` | `:25-26` | `save::KEY_LOCATION`, `save::KEY_ID` | `a_saved_requester_reads_back_with_its_location_and_its_id` |
| lieu sauvegardé = `Pos` (un `long`) + `Dim` (nom de dimension) | `:49-57`, `StaticLocation.java:151-175` | `save::write`, `pack` | idem + `the_packed_position_round_trips_including_the_negative_ones` |
| jeton sauvegardé = deux `long` `Id_MSB` / `Id_LSB` | `AbstractTokenFactory.java:17-46` | `save::write`, `Token::from_halves` | idem |
| l'interface : « le bâtiment, retrouvé », une méthode | `IBuildingBasedRequester.java:10-20` | trait `BuildingBased` | `the_interface_is_all_a_non_hut_asker_needs` |
| le détenteur est rangé dans le compound de la hutte sous `Requestor` | `AbstractBuilding.java:1295`, `:1310-1319`, `NbtTagConstants.java:230` | `save::BUILDING_KEY` | — (constante citée) |

**Refus nommés, un test par refus** (`mod.rs::every_refusal_has_its_own_name_in_one_namespace` et
`the_two_java_absences_and_the_two_port_guards_are_both_named`) : `NoColony`, `NotInColony`,
`OtherColony`, `Elsewhere`, `NoLocation`, `NoId`. Les deux derniers sont aussi testés
individuellement (`save.rs::a_saved_requester_without_a_location_or_an_id_is_refused_by_name`), et
`NoId` une seconde fois sur un jeton à moitié écrit.

**Total : 17 tests**, tous verts. Un test par règle du tableau, un par refus, plus le rond-point de
l'empaquetage et la tolérance de largeur (`nbt::long` lit un `Int` comme le fait `getLong`).

---

## 3. Les prémisses, dont trois fausses dans le Java

### 3.1 « quel module a émis la demande » n'est pas dans le détenteur, et ne peut pas y être

Java construit **un détenteur par bâtiment**, au constructeur (`AbstractBuilding.java:173`) puis au
chargement (`:1310-1319`), et le range dans un champ de la hutte. Aucune clé de module n'apparaît
dans la classe, dans ses deux clés sauvées (`:25-26`) ni dans sa fabrique (`:34-46`). Le module est
celui qui **demande**, pas ce que le détenteur **est**.

Ce que j'ai fait plutôt que d'inventer un champ dans une sauvegarde Java : `Origin` — colonie,
bâtiment, position, module — rendu par `origin(colony, module)`. Il n'est **jamais sauvé**, donc une
hutte rechargée garde exactement les deux clés de Java. Test :
`the_holder_says_which_colony_which_hut_and_which_module` (deux modules de la même hutte → même
position, deux `Origin` différents).

### 3.2 « le même bâtiment détruit rend le refus nommé » n'est vrai qu'avant la première réponse

`updateBuilding` sort immédiatement dès que son champ est rempli (`:113-116`) et ne l'invalide
jamais : une hutte démolie continue de répondre tant que la hutte n'est pas reconstruite (et une
reconstruction rappelle la fabrique, `AbstractBuilding.java:1310-1319`).

Je n'ai pas contourné : **deux méthodes**, nommées, et les deux testées contre la même hutte détruite.

- `held(&Colony)` — la réponse d'**aujourd'hui**, sans cache. C'est celle que le test du brief
  emploie.
- `building(Option<&Colony>)` — la réponse de **Java**, cache compris ; c'est celle que les trois
  callbacks et le nom d'affichage appellent réellement (`:88`, `:94`, `:101`).
- `forget()` — l'invalidation que Java n'a pas.

Divergence assumée dans le cache : Java garde l'**objet vivant**, donc un niveau gagné après la
première recherche est visible à travers lui ; le port garde une **copie** (la colonie rend
`&Building` depuis un `Vec`), donc ce niveau-là est invisible par `building()`. `held()` n'a pas cet
écart, et la doc le dit à l'endroit où ça mord.

### 3.3 `getBuilding` ne lit jamais son jeton

La signature prend l'id de la requête (`IBuildingBasedRequester.java:19`), le corps ne le mentionne
pas (`:105-109`). La méthode du port ne prend donc **pas** de jeton ; c'est écrit dans la doc du
trait et ici pour qu'un relecteur ne cherche pas un paramètre « manquant ».

### 3.4 Rien ne compare la dimension, rien ne compare la colonie

`getBuilding` est une clé `BlockPos` dans la carte d'**une** colonie (`:123` →
`Colony.java:1368-1371` → `:48-51`) ; `location.getDimension()` n'est jamais demandé. Deux
conséquences que Java accepte et que le port **nomme** :

- un lieu du Nether résout la hutte de l'Overworld aux mêmes coordonnées → `Refusal::Elsewhere`
  (la règle appliquée est celle qu'`ILocation.isReachableFromLocation` énonce et que ce chemin
  n'appelle pas, `StaticLocation.java:66-70`) ;
- une recherche faite dans la mauvaise colonie rend la hutte de **cette** colonie → `Refusal::OtherColony`
  (le détenteur garde l'id que la fabrique connaissait, `BuildingBasedRequesterFactory.java:42`).

Ces deux variantes sont **des gardes du port**, marquées comme telles dans leurs docs. Tests :
`a_requester_in_another_dimension_than_the_colony_is_refused` et
`a_requester_looked_up_in_another_colony_is_refused` — le second construit exprès une hutte de
l'autre colonie aux mêmes coordonnées, c'est-à-dire la requête orpheline que Java aurait servie.

---

## 4. Ce qui n'est pas porté, et pourquoi

1. **Les deux méthodes de paquet** (`:59-70`). Pas de tampon d'octets dans ce crate, et
   `colony_requests` n'envoie rien (son `MANQUANT.md` §3). Ce qu'un client a besoin de savoir d'une
   requête, c'est son propriétaire, et c'est `requests::Requester`, déjà sur le fil. `MANQUANT.md` §2.
2. **Les trois callbacks** (`:86-102`). Ils délèguent à un `IRequester` qui n'existe pas ici :
   `requests::Request` porte un `Requester` **en valeur**, sans méthode ni écouteur. Ce qui reste
   décidable est porté (la recherche, le repli `<UNKNOWN>`), et le silence d'`ifPresent` est le
   comportement par défaut du port. `MANQUANT.md` §3.
3. **`EntityLocation`**. Un détenteur est toujours une hutte, et une hutte ne bouge pas ; les cinq
   implémenteurs de l'interface passent tous par la position d'un bâtiment. `MANQUANT.md` §4.
4. **Un `Component`**. `display_name` rend le nom d'enregistrement du bâtiment ou `<UNKNOWN>` : même
   compromis que `ui_window_13::select_request::requester_name` (`:183-187`), qui le dit déjà pour une
   requête. `MANQUANT.md` §5.
5. **L'empaquetage `BlockPos.asLong`** : recopié (5 lignes) au lieu d'être importé de
   `ui_window_17::reactivate::as_long`, qui n'a pas la lecture inverse et ferait dépendre un
   gestionnaire d'une fenêtre. `MANQUANT.md` §1 demande une maison dans `base::coords`.

---

## 5. Ce que je n'ai pas dupliqué, vérifié avant d'écrire

| Ce qui existait | Où | Ce que j'en fais |
| --- | --- | --- |
| le propriétaire d'une requête (nature + position) | `crate::requests::Requester` (`src/requests/request.rs:108-122`) | réutilisé : `requester()` en produit un, je n'ai pas créé de second type |
| le lieu fixe de Java (`ILocation` / `StaticLocation`) | `crate::base::ident::{Site, Positioned, is_reachable}` (`src/base/ident.rs:64-132`) | réutilisé : `site()`, `dimension()`, et `is_reachable` pour `Elsewhere` |
| la liste des bâtiments d'une colonie, indexée par position | `Colony::building_at` (`src/colony/colonie.rs:215-218`) | réutilisé : c'est la carte de Java |
| l'identité d'une requête ou d'un résolveur, 128 bits, sauvée en deux `long` | `crate::colony_requests::Token` (`src/colony_requests/token.rs:30-77`) | réutilisé, y compris `from_halves` |
| une source de jetons neufs sans aléa | `crate::colony_requests::Tokens` | réutilisée par l'appelant ; la fabrique prend le jeton en argument |
| les lectures tolérantes de compound (`getLong`, `getString`, `getCompound`) | `crate::manager_07::nbt` (`:36-62`) | réutilisées par `save::read` |
| le nom d'affichage d'une requête | `ui_window_13::select_request::requester_name` | cité, pas réécrit : il répond pour une **requête**, moi pour la **hutte retrouvée** (avec le repli `<UNKNOWN>`) |

Le seul doublon assumé est `pack`/`unpack` (§4.5).

---

## 6. Le point à trancher par l'orchestrateur

`manager_08` et `colony_requests::factories` portent les **fabriques de résolveurs** ; ce module
porte le bout **demandeur**. Les deux se rejoignent au même endroit sans se dupliquer :
`colony_requests::factories::Site` est le bâtiment *tel que la fabrique de résolveur le lit*
(nature + capacité), `base::ident::Site` est le lieu, et `requests::Requester` est le propriétaire.
Si une session ultérieure veut brancher `held()` sur la boucle d'affectation, le point d'entrée est
`requester()` : il rend exactement le type que `Request::new` attend, et il refuse avant, comme
`BuildingRequestResolver.java:186` refuse en rendant `Optional.empty()`.
