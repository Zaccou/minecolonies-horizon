# Ce que ce module ne peut pas porter

Chaque entrée : ce que je voulais faire, l'API que le SDK n'a pas, et ce qui est
écrit à la place. Rien ici n'est simulé dans du code.

## §1 — Il n'y a pas de `Mob`, donc pas de `Predicate<Mob>`

`IPathNavigateRegistry.java:18` prend une `Predicate<Mob>` et un
`Function<Mob, AbstractAdvancedPathNavigate>`. Un mod wasm reçoit un
`MobRef`/`GoalContext`, jamais un `Mob`, et ne peut pas faire tourner une lambda
que le moteur a compilée. La clé du port est donc **le nom de la classe dont le
`getNavigation()` demande** (`path_navigation::Subject`), et une règle associe ce
nom à un `Profile`. Conséquence assumée : un mod tiers qui veut un navigateur
différent pour *une instance* et non pour *une classe* ne peut pas l'exprimer ;
il lui faudrait une clé par entité (un id d'entité, pas une classe), et la table
`Profile` n'en a pas.

## §2 — Quatre réglages de `PathingOptions` n'ont pas de champ dans `Costs`

`costs` (module `crate::pathfinding`) porte douze valeurs :
`base`, `jump`, `drop`, `swim`, `swim_enter`, `climb`, `toggle`, `turn`,
`can_swim`, `can_drop`, `enter_doors`, `enter_gates`. Les cinq corps de
`getNavigation()` en écrivent quatre qu'il n'a pas :

| Réglage | Ligne | Où il est rangé ici |
| --- | --- | --- |
| `setCanOpenDoors(true)` | `PathingOptions.java:140` | `Profile::open_doors` |
| `setPassDanger(true)` | `PathingOptions.java:214` | `Profile::pass_danger` |
| `withWalkUnderWater(true)` | `PathingOptions.java:346` | non porté du tout (§3) |
| `withDivingCost(0.0D)` | `PathingOptions.java:296` | non porté du tout (§3) |

Les deux premiers sont des champs de `Profile` et `Profile::costs()` ne les
reporte pas — un appelant qui ne lit que `Costs` perd « ce corps ouvre les
portes » et « ce corps traverse le danger ». Corriger proprement demande
d'ajouter deux champs à `Costs` dans `src/pathfinding/node.rs` : **fichier d'un
autre agent, non modifié ici** (règle 1 de la mission).

## §3 — Le moteur ne donne pas d'objet navigateur, il donne un déplacement

`AbstractAdvancedPathNavigate` est un objet : on lui pose un `PathingOptions`, un
`PathingStuckHandler`, un facteur de nage, une vitesse. Le SDK n'expose rien de
tel ; ce qu'il expose est un ordre de mouvement, sur un handle ou dans un objectif :

- `MobRef::move_to_path(path, speed)` — `entity/goals.rs:254`
- `GoalContext::move_to(at, speed)` — `entity/goals.rs:242`
- `GoalContext::stop_navigation()` — `entity/goals.rs:258`

Donc les cinq tunings de `path_navigation` sont des **valeurs que l'appelant
applique lui-même** : les prix partent dans `crate::pathfinding::plan`, la
vitesse dans l'argument `speed` du déplacement, et le reste (stuck, nage, float)
n'a pas de destinataire. « Recalculer le chemin quand le corps est coincé »
(`PathingStuckHandler.checkStuck`, appelé à chaque tick du navigateur) n'a pas
d'équivalent : un mod ne voit pas le tick d'un déplacement qu'il a lancé. C'est
pourquoi `Stuck` est une valeur décrite et testée, pas un comportement simulé.

## §4 — Le producteur `DEFAULT` ne se construit pas

`PathNavigateRegistry.java:18` construit `new MinecoloniesAdvancedPathNavigate(entity, entity.level)`.
Ce constructeur (1 387 lignes de classe, `MinecoloniesAdvancedPathNavigate.java:146`)
prend un `Mob` et un `Level` et bâtit
une structure de navigation que le moteur possède. `path_navigation::DEFAULT_PRODUCER`
ne fait que **nommer** ce producteur et son profil nu (`Profile::BARE`, les
défauts de `PathingOptions` sans aucun réglage) ; il n'y a pas de fonction qui
fabrique un navigateur.

## §5 — `Registry::register` du registre de modèles exige `&'static`

`crate::model_registry::registry::Registry::register` prend un
`&'static ModelType`. Les 42 lignes du mod sont statiques, donc cela suffit pour
lui ; un mod tiers qui voudrait enregistrer une ligne construite à l'exécution
n'a pas de `'static` à donner (sauf à fuiter la valeur). Ce n'est pas corrigé
ici : le fichier appartient à `model_registry`, et `model_type.rs` ne fait que
tenir le singleton et les trois sites d'appel.

## §6 — Pas d'horloge

`RotatingItemIcon.drawSelf` lit `System.currentTimeMillis()` (`:82`). Un mod wasm
n'a pas de lecture d'horloge murale dans le SDK, et une icône qui dépendrait de
l'heure rendrait un test non déterministe. `rotating_icon::Icon` prend donc `now`
en argument à chaque méthode ; c'est à l'appelant (un écran, avec
`SystemTime`/`Instant` côté hôte, ou un compteur de ticks converti) de le fournir.
Le contrat est le même que celui de Java, y compris l'effet d'une trame lente
(une seule avance, horloge relancée) et d'une horloge qui recule (aucune avance).

## §7 — `ItemIcon.setItem` n'existe pas côté mod

`updateItem()` (`RotatingItemIcon.java:108-112`) pousse la pile courante dans le
composant BlockUI (`this.setItem(newItem)`), qui la dessine. Un mod wasm ne
possède pas ce composant : `Icon::shown()` rend la `Stack` à dessiner et
l'appelant la pose où il veut. Aucun dessin, aucun composant dans ce module.
