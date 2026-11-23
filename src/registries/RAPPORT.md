# Les registres de modèles de rendu et de navigation

Mission : porter (1) le registre qui associe un id de modèle à son rendu,
(2) le registre qui associe un corps à sa navigation, (3) `RotatingItemIcon`.
Fichiers écrits : `src/registries/mod.rs`, `model_type.rs`, `path_navigation.rs`,
`rotating_icon.rs`, `MANQUANT.md`, ce rapport. **Rien d'autre** : ni `lib.rs`
(déjà `pub mod registries;` en `:151`), ni `Cargo.toml`, ni `data/`, ni
`assets/`.

## 1. Le recensement : chaque classe du Java a son entrée

| Classe Java | Lignes | Entrée du port | Où |
| --- | --- | --- | --- |
| `api/…/modeltype/registry/IModelTypeRegistry` | 38 | oui — l'interface est la façade `client()` / `on(side)` / `CallSite` | `model_type` |
| `core/…/modeltype/registry/ModelTypeRegistry` | 30 | oui — **déjà portée** avant moi, je n'ai rien réécrit | `crate::model_registry::registry::Registry` |
| `core/client/gui/blockui/RotatingItemIcon` | 113 | oui — l'état de rotation, la période, les deux refus | `rotating_icon::Icon` |
| `core/…/pathfinding/registry/PathNavigateRegistry` | 38 | oui — règles, ordre inverse, repli `DEFAULT` | `path_navigation::Registry` |
| `api/…/pathfinding/registry/IPathNavigateRegistry` | 21 | oui — la même façade, `plan()` | `path_navigation` |
| `MinecoloniesAdvancedPathNavigate` (le producteur `DEFAULT`, `:53`, `:146`) | 1 387 | **non**, et pourquoi : il se construit avec un `Mob` et un `Level` | `MANQUANT.md` §4 — le port en décrit le profil (`Profile::BARE`) et nomme la ligne |

Les appelants, eux aussi recensés cette fois par site d'appel :

| Appelant | Ligne | Entrée | Ce qu'elle dit |
| --- | --- | --- | --- |
| `AbstractEntityCitizen.setTexture` | `:248` | `CallSite::Texture` | un id inconnu = log + ancienne texture gardée |
| `RenderBipedCitizen.setupMainModelFrom` | `:82` | `CallSite::Render` | un id inconnu = `NullPointerException` |
| `WindowColonyMap.addCitizens` | `:611` | `CallSite::MapIcon` | un id inconnu = `NullPointerException` |
| `AbstractEntityCitizen.getNavigation` | `:342-356` | `path_navigation::CITIZEN` | portes ouvertes, nage 2.0, téléport 5 pas |
| `AbstractEntityMinecoloniesRaider.getNavigation` | `:172-198` | `RAIDER` | saut 1, danger, morsure 0.4 |
| `AbstractEntityMinecoloniesMonster.getNavigation` | `:174-199` | `MONSTER` | raider + portes, sans le handler agressif |
| `AbstractDrownedEntityPirate.getNavigation` | `:70-97` | `DROWNED_PIRATE` | eau et grimpe gratuites, vitesse 0.5 |
| `AbstractDrownedEntityPirateRaider.getNavigation` | `:74-100` | `DROWNED_PIRATE_RAIDER` | le même sous son propre nom |
| `WindowResearchTree` (deux `new RotatingItemIcon`) | `:869`, `:911` | `rotating_icon::Icon` | 2 000 ms, jamais changée |

Aucune classe de la liste de mission n'est absente sans ligne ci-dessus.

## 2. Ce qui existait déjà, et ce que ces fichiers ajoutent

**Déjà là.** `crate::model_registry::registry` porte la carte : `register` qui
rapporte un remplacement, `get` qui refuse par nom (malformé, chemin vide,
mauvais namespace, inconnu), `model_for`, `layer_id`, `load()` et `for_side`.
`crate::model_registry::choice::choose` résout déjà le modèle **et** la texture
d'une trame, avec l'écrasement `custom` de `:90-93`. `crate::render::models`
porte les 42 lignes, `crate::render::above` les badges de tête,
`crate::model_registry::texture::icon` l'icône de la carte.

**Ajouté par `model_type.rs`.**
1. `client_load()` / `client()` / `on(side)` : **le singleton** que
   `IModelTypeRegistry.getInstance()` est en Java et que rien ne tenait ici —
   sans lui, `choose` n'avait aucun `&Registry` à recevoir et `model_registry`
   restait une île (mesure : `grep 'model_registry::' src` ne rendait que la
   déclaration de `lib.rs`).
2. `CallSite`, `OnMiss` et `lookup()` : **les trois sites d'appel comme une
   table**, chacun avec sa ligne et son comportement sur un id inconnu. Java ne
   l'écrit nulle part ; c'est la seule chose qui diffère entre les trois.
3. `frame()` et `map_icon()` : les deux chaînes de Java recousues en un appel
   (`choose` d'un côté, `get` → `icon_style` → `icon` de l'autre), sans
   réimplémenter une ligne de ce qui existait.

**Ajouté par `path_navigation.rs` : tout.** `crate::pathfinding` n'a pas de
registre, et il n'en avait pas besoin pour chercher un chemin. Ce fichier
ajoute `Registry` (règles, ordre inverse, repli), `Profile`/`Stuck`/`Config`
(les cinq tunings et la seule option serveur qu'ils lisent), `FAMILIES` (les
cinq constantes de nage) et `plan()` qui les enchaîne dans l'ordre de Java.

**Ajouté par `rotating_icon.rs` : tout.** Aucun module ne portait d'icône qui
tourne ; `render::above` est le monde, pas la GUI.

## 3. Trois prémisses de la mission, vérifiées contre la source

1. **« un type d'entité à son modèle de rendu » — la clé est un id de modèle,
   pas un type d'entité.** `register` écrit sous `type.getName()`
   (`ModelTypeRegistry.java:20`) et les trois appelants passent
   `citizen.getModelType()`, un `ResourceLocation` écrit **avant**, par
   `CitizenJobHandler.setModelDependingOnJob` (déjà porté dans
   `citizen_handlers::job`). L'étape type d'entité → id n'est dans aucun des
   deux fichiers de la mission.
2. **« celui qui associe un type d'entité à sa navigation » — personne n'y
   enregistre rien.** `registerNewPathNavigate` a **une** implémentation
   (`PathNavigateRegistry.java:23`) et **zéro** appel dans tout
   `minecolonies-src` (`grep registerNewPathNavigate` : l'interface `:18`, la
   classe `:23`, rien d'autre). Donc `getNavigateFor` rend toujours `DEFAULT`
   (`:18`, `:31-38`), et ce qui distingue le navigateur d'un citoyen de celui
   d'un pirate n'est pas le registre : c'est le corps qui demande. J'ai donc
   porté les deux moitiés et les ai séparées (`Registry` / `Profile`), au lieu
   de faire croire que la table des règles décidait quelque chose aujourd'hui.
3. **« sa période » — millisecondes dans le code, ticks dans la javadoc.**
   `duration = 2000` (`:27`) comparé à `System.currentTimeMillis()` (`:82-83`) ;
   la javadoc de `setDuration` annonce « ticks … defaults to 40 (2 seconds),
   minimum of 1 tick » (`:62-64`). 40 ticks **est** 2 s et 2 000 **est** 2 s,
   donc rien ne casse — mais un appelant qui suit la doc et passe `40` obtient
   une icône à 40 ms. `DEFAULT_DURATION` du port est en millisecondes et le dit.

Quatre autres faits mesurés, qui changent le portage :

- **`getModelType` a trois appelants et deux plantent.** `setTexture` teste
  `null` (`:250-254`) ; `RenderBipedCitizen:83-84` et `WindowColonyMap:611`
  déréférencent. Le `if (model == null)` de `:85-89` réévalue **la même
  expression** et ne peut rien rattraper.
- **Le seul repli du registre de modèles est `custom`**, et il n'est pas un
  repli sur id inconnu : c'est `:90-93`, une texture de joueur qui remplace le
  modèle. Il était déjà porté par `choice::choose` ; `model_type::frame` le
  réutilise tel quel.
- **`setDuration` n'est appelé nulle part** dans `minecolonies-src` : les deux
  icônes de l'arbre de recherche tournent à 2 000 ms, point. `WindowResearchTree:869`
  et `:911` sont les deux seuls `new RotatingItemIcon()` du dépôt.
- **La liste vide est gardée à un seul des deux endroits.** `:914-917` teste
  `cost.getItems().size() == 0` avant `setItems` ; la variante « bâtiments
  alternatifs » (`:869-874`) ne teste rien. Une exigence sans bâtiment lève donc
  `IllegalArgumentException` dans le Java ; le port refuse (`Refusal::EmptyItems`).

## 4. Les 36 tests, et ce que chacun épingle

`model_type` (11) — le singleton est chargé une fois et tient 42 lignes ; un
serveur dédié n'a pas de registre et le refus est nommé ; les trois sites citent
leur ligne ; seul `Texture` survit à un id inconnu ; un id inconnu est refusé par
nom aux trois sites ; un id nu est refusé par namespace ; le rendu passe par
`choice::choose` (deux fois : sans skin, et visiteur à skin → ligne `custom`) ;
l'icône de carte recoud registre → style → dossier, y compris le style caché
`nether` ; un id inconnu y est un refus et pas une texture manquante ; la clé est
un id namespacé et pas un chemin.

`path_navigation` (14) — le mod n'enregistre aucune règle donc les cinq corps
tombent sur `DEFAULT` ; la dernière règle gagne (ordre inversé) ; une règle qui
ne correspond pas n'est pas choisie ; réenregistrer un nom remplace sur place et
ne gagne pas de priorité ; citoyen (portes, nage 2.0, téléport 5) ; raider (saut
1, danger, morsure 0.4, 20 %) ; monstre (portes, pas de morsure) ; pirate noyé
(eau et grimpe gratuites, vitesse 0.5) ; son jumeau raider ; la porte
`raidersbreakblocks` est une seule décision et son défaut est ON ; les cinq
constantes de nage ; `BARE` = `PathingOptions` intact ; classe vide ou inconnue
refusée par nom ; un sujet sans classe retombe au lieu d'attraper la première
règle.

`rotating_icon` (11) — 2 000 ms par défaut ; la première alternative s'affiche ;
la rotation tombe exactement à la période ; trois alternatives font un tour
complet ; une trame lente avance d'un seul cran et relance l'horloge ; une horloge
qui recule ne tourne pas ; liste vide refusée sans rien remplacer ; période nulle
refusée et 1 ms acceptée ; changer la période ramène à la première ; une icône
jamais alimentée ne divise pas par zéro ; une seule alternative reste sur elle.

## 5. Vérification
- **Compilation et tests : `port-check registries`** (le wrapper du dépôt, verrou
  global). Six passes :
  1. ROUGE — deux erreurs de moi, corrigées : `assert_eq!` sur un
     `Result<&Registry, _>` alors que `Registry` n'implémente pas `PartialEq`
     (remplacé par `.err()`), et `MONSTER` qui héritait du handler de blocage du
     raider alors que son Java n'en configure aucun (le test
     `a_monster_is_a_raider_that_opens_doors_but_never_gets_unstuck_violently`
     a tranché contre `AbstractEntityMinecoloniesMonster.java:187-193`).
  2 à 5. ROUGE — **plus aucune ligne de `src/registries/` dans la sortie** ; il
     reste des erreurs d'autres agents, hors de mon dossier et que je ne touche
     pas (règle 1). Elles ont changé au fil des passes, ce qui montre que ce sont
     des chantiers en cours : `src/api_impl/{api,tests}.rs`
     (`unresolved import mod_api::IdentifierError`),
     `src/manager_04/` (`no method named java_name on manager_04::events::Kind`),
     `src/camps/tests.rs:450` (`non-exhaustive patterns` sur
     `(Peuple::Pirates, Classe::Archer)`), puis une salve de
     `file not found for module` (`pond`, `predicate`, `shapes`, `states`,
     `stats`, `tags`, `vector`) sur un `mod.rs` en cours de découpage.
  6. **VERT** — les autres agents ont réparé leurs fichiers et le binaire de test
     s'est lié :
     `test result: ok. 36 passed; 0 failed; 0 ignored; 7809 filtered out`.
     Les 36 tests de ce module passent, et la crate entière compile.
- **Aucun des 36 tests n'a été réécrit pour passer.** Le seul désaccord code/test
  de la session (le handler de blocage de `MONSTER`) a été tranché **contre le
  Java** : `AbstractEntityMinecoloniesMonster.java:187-193` ne configure que la
  porte `raidersbreakblocks`, sans morsure ni pont de feuilles ni échelle — c'est
  le code qui était faux, pas le test.
- **La sélection était exacte** : `port-check registries` filtre sur le chemin du
  test, et les 36 portent tous `registries::` — les 7 809 filtrés appartiennent
  aux autres modules.
- **Aucun `unwrap()`** : les seuls `expect`/`expect_err` sont dans les tests.
- **Aucune API inventée** : les types venus du SDK sont `mod_api::Identifier`
  (via `model_registry`), et rien d'autre. Ce qui manque est en `MANQUANT.md`,
  pas simulé.
- **Le module ne casse rien d'autre** : il n'ajoute aucune dépendance, ne
  modifie aucun fichier hors de `src/registries/`, et `lib.rs` le déclarait déjà
  (`:151`).

## 6. La cible de lignes est fausse, et voici la mesure

La mission demande 350–600 lignes et 25 tests. Mesure (`wc -l`, en fin de
travail) :

| Fichier | Total | Dont doc | Dont code |
| --- | --- | --- | --- |
| `mod.rs` | 92 | 88 | 3 |
| `model_type.rs` | 316 | 114 | 176 |
| `path_navigation.rs` | 867 | 254 | 550 |
| `rotating_icon.rs` | 369 | 109 | 224 |
| **total** | **1 644** | **565** | **953** |

**Les deux exigences se contredisent.** 36 tests à la densité de ce dépôt
(≈ 12 lignes par test, avec son commentaire) font ≈ 430 lignes à eux seuls ;
les cinq profils, le registre, l'icône et les trois sites d'appel en font ≈ 520 ;
il ne reste rien pour les 564 lignes de citation `fichier.java:ligne` que la
règle 3 impose au-dessus de chaque règle. Tenir 600 lignes demandait de couper
soit les sources, soit la moitié des tests — deux règles plus dures que la
cible. J'ai gardé les sources et les 36 tests, et je le signale au lieu de
contourner en silence (règle 7).
