# MANQUANT — `src/navigation`

Ce que ce module voudrait faire et que le SDK ne permet pas — ou n'aide pas à
faire. Chaque entrée dit **ce que je voulais faire** (avec la ligne Java), **ce
que le SDK offre réellement** (avec la déclaration), **ce que j'ai fait à la
place**, et **ce que ça coûte**.

Déclarations citées : `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`.
Le module n'importe pas `mod_api` : il rend des valeurs, l'appelant écrit.

**Ce qui existe et que ce module n'a donc pas à refuser** (vérifié, pour ne pas
gonfler cette liste) : `entity_on_ground` (`entities.rs:255`), `entity_dimensions`
(`:347`), `entity_pose` en lecture (`:546`), `entity_discard` (`:848`),
`entity_remove` (`:858`), `entity_set_velocity` (`:707`),
`mob_set_wanted_position` (`mobs.rs:466`), `mob_jump` (`:482`),
`mob_set_navigation_speed` (`:356`), `mob_move_to_path` (`:338`) et
`level_block_state` (`levels.rs:330`). C'est ce dernier qui portera un
`Path` du port vers le moteur : chaque `Node` devient un `PathNode`
(`entity/mobs.rs:176-183`), et le suivi est ensuite celui du jeu.

---

## 1. La hauteur de marche

**Voulu.** `MovementHandler.java:51` lit `mob.getStepHeight()` à la
construction, `:60` la relit tous les vingt ticks, et `:133` s'en sert pour
décider du saut : `yDif > stepHeight`. C'est la seule chose qui distingue « ce
bloc est une marche » de « ce bloc est un mur » quand le corps avance.

**Ce que le SDK offre.** Rien. `entity_on_ground` (`entities.rs:255`) dit si le
corps touche un bloc, `entity_bounding_box` (`:257`) donne sa boîte, mais aucune
déclaration ne lit `Entity.getStepHeight()` / `maxUpStep`. Pas de lecture, pas de
pose non plus.

**Fait à la place.** `Mover::new(step_height, speed_value, width)` prend la
valeur de l'appelant, et `MovementHandler` la relit par `Mover::refresh` : le
port garde la cadence des vingt ticks, il ne garde pas la lecture.

**Coût.** Un hook ne peut pas la lire : il doit la supposer. La valeur par défaut
de vanilla est `0.6` pour la plupart des mobs, ce qui est juste pour un citoyen
et faux pour une monture à marche haute (un cheval sellé, un ravager) — le corps
sautera une marche qu'il aurait pu monter, ou l'inverse. Le second cas est le
silencieux : avec une hauteur supposée trop grande, un mur d'un bloc est franchi
au lieu d'être vu.

---

## 2. La pose accroupie d'une descente d'échelle

**Voulu.** `MinecoloniesAdvancedPathNavigate.java:848-858`, branche `default` du
`switch` sur la face de l'échelle : le corps ne monte pas, donc Java le fait
s'accroupir (`mob.setShiftKeyDown(true)`, `:852`), parie sur un `isSneaking` pour
n'écrire qu'une fois, et le fait glisser à 0.2.

**Ce que le SDK offre.** La lecture seulement : `entity_is_shift_key_down`
(`entities.rs:454`). Aucune écriture — ni `set_shift_key_down`, ni un
`set_sneaking`, ni une pose imposable (`entity_pose`, `:546`, est un lecteur).

**Fait à la place.** `LadderAction::Descend { at, speed, crouch, hold }` porte
`crouch: true` : le fait est nommé, la valeur est juste, l'appelant décide s'il
peut l'honorer.

**Coût.** Un citoyen descend l'échelle à 0.2 sans la pose accroupie. Le
déplacement est le bon ; c'est l'apparence qui manque, et avec elle le seul
signal visuel qui distingue « il descend » de « il glisse ». Aucun test ne peut
couvrir un verbe qui n'existe pas.

---

## 3. La pose debout d'un corps qui prend un travail

**Voulu.** `MinecoloniesAdvancedPathNavigate.java:283-286` :
`if (ourEntity.getPose() != Pose.STANDING) ourEntity.setPose(Pose.STANDING);`
avant tout le reste de `setPathJob` — un corps qui nageait ou rampait se remet
debout pour marcher.

**Ce que le SDK offre.** `entity_pose` (`entities.rs:546-551`) en lecture, avec
les noms (`standing`, `crouching`, `swimming`…). Aucun `set_pose`.

**Fait à la place.** `Admit::reset_pose` : le booléen de Java, rendu à
l'appelant, sur **toutes** les issues sauf `Refused(Paused)` — parce que Java
remet la pose avant de regarder la destination.

**Coût.** Faible, et c'est dit sans se cacher : vanilla recalcule la pose du
corps à chaque tick à partir de son état, donc la valeur que Java écrit est
écrasée au tick suivant. Le refus ne prive de rien de fonctionnel ; il prive le
port d'une confirmation.

---

## 4. Rails et wagonnets

**Voulu.** `handleRails` et `handlePathOnRails`
(`MinecoloniesAdvancedPathNavigate.java:903-1010`, 108 lignes) : sur un nœud de
rail, Java lit `BaseRailBlock.getRailDirection(state, level, pos, null)`, fait
apparaître un `MinecoloniesMinecart` (`ModEntities.MINECART.create(level)`) à
`y + 0.625 + 0.5` si le rail monte, le pose, y fait monter le corps, puis pousse
la vitesse du wagon de ±0.01 par tick dans la direction du nœud suivant.

**Ce que le SDK offre.** Aucun verbe qui crée une entité d'un type donné :
`entity_spawn_at_location` (`entities.rs:869`) dépose un **objet**
(`ItemStack`) au sol, `level_spawn_mob` (`levels.rs:845`) fait apparaître un
**mob**, et il y a bien de quoi faire monter un passager, mais pas de constructeur
pour un wagonnet. La forme du rail est par ailleurs une valeur *dérivée*
(propriété `shape` de l'état plus les voisins pour les variantes ascendantes) :
`level_block_state` (`levels.rs:330`) donne l'état et ses propriétés, la
dérivation serait donc à refaire contre `BaseRailBlock`.

**Fait à la place.** La branche est refusée par son nom, et elle l'était déjà en
amont : `crate::pathfinding` n'a pas de coût de rail (`Costs` n'a pas de champ
`rails`) et refuse un nœud de rail, donc aucun `Path` de ce port ne contient le
nœud sur lequel `handleRails` se déclencherait.

**Coût.** Nul aujourd'hui, réel le jour où un travail de mineur demanderait un
chemin en wagonnet : il faudrait alors les deux moitiés (la forme du rail et le
constructeur du wagonnet), et elles ne sont pas dans le SDK.

---

## 5. Les témoins de débogage de chemin

**Voulu.** `PathfindingUtils.trackingMap` et
`syncDebugReachedPositions(previousNodePos, pathResult.getDebugWatchers())`
(`:734`, `:1311-1314`) : chaque nœud atteint est envoyé à un client abonné, ce
qui donne la vue « chemin » du mode debug de MineColonies.

**Ce que le SDK offre.** Rien dans la zone `mobs`, et ce n'est pas une surprise :
c'est un message réseau plus un rendu, donc deux domaines qui ne sont pas des
règles de déplacement.

**Fait à la place.** `Follower::previous(path)` donne le nœud que le corps vient
de quitter, avant `Follower::advance` — c'est exactement la position que Java
pousse aux témoins. L'appelant qui veut la vue peut la construire.

**Coût.** Aucune vue de débogage sans écrire le message et le rendu. Le port ne
s'en sert pas pour se vérifier : ses chemins sont vérifiés par
`pathfinding::is_walkable_path` et par les tests, pas par un œil sur un écran.
