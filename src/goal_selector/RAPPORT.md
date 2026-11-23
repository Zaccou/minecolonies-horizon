# `goal_selector` — le sélecteur de buts

État : **livré et vert** — `module-check goal_selector` → `VERT`, **58 tests**, 0 échec.

## 1. Ce que contient la source (mesuré)

Source : `minecolonies-src/src/main/java/com/minecolonies/api/entity/CustomGoalSelector.java`,
**292 lignes**, `extends GoalSelector` (vanilla). C'est une réécriture du sélecteur vanilla pour la
performance (« about 6 times faster », `:195-197`).

Mesure du brief confirmée le 23/11 : le nom n'apparaissait **nulle part** dans `src/` avant ce module
(`grep -rn CustomGoalSelector src` : 0 occurrence hors `src/goal_selector`), alors que 8 sites l'instancient.

| Ce que fait le fichier | Ligne |
| --- | --- |
| `FLAG_COUNT = Goal.Flag.values().length` (4) | `:62` |
| un but factice `DUMMY`, priorité `Integer.MAX_VALUE`, `canUse() == false`, `isRunning() == false` | `:23-37` |
| `flagGoalsArray[FLAG_COUNT]` : **un but par drapeau** | `:42` |
| `availableGoals` : un `Set<WrappedGoal>` | `:47` |
| `disabledFlagsArray[FLAG_COUNT]` : drapeaux désactivés | `:57` |
| `counter` : compteur de tiques | `:67` |
| `addGoal(priority, task)` crée un `WrappedGoal` **neuf** à chaque appel | `:135` |
| `removeGoal(task)` arrête **toutes** les entrées de ce `Goal` et les retire | `:142-152` |
| `goalContainsDisabledFlag` : le but touche-t-il un drapeau désactivé | `:160-173` |
| `isPreemptedByAll` : aucun but en cours ne refuse d'être remplacé | `:181-192` |
| `tick()` : arrêt, puis démarrage, puis tique des buts en cours | `:200-240` |
| `getRunningGoals()` : filtre `isRunning` | `:247-251` |
| `disable/enable/setControlFlag` | `:258-292` |

Les quatre règles que le fichier porte réellement :

1. **Une priorité n'est pas un rang.** `addGoal(int priority, Goal task)` prend un entier libre, et
   `isPreemptedByAll` demande `canBeReplacedBy` au but en cours (`:186`), c'est-à-dire *interruptible et
   priorité strictement plus petite*. Deux buts de même priorité ne se remplacent pas.
2. **Un but par drapeau.** `flagGoalsArray` (`:42`) retient le but qui tient chaque drapeau ; un but qui
   démarre arrête les détenteurs de ses drapeaux **avant** de les prendre (`:220-226`).
3. **Le démarrage est échantillonné, l'arrêt non.** `counter` est incrémenté à chaque tique (`:205`) mais
   la condition de démarrage exige `counter == 1` (`:217`) : un but ne peut démarrer qu'une tique sur
   quatre. L'arrêt (`:211-214`) et la tique des buts en cours (`:229-232`) sont vérifiés à chaque tique.
   C'est de là que vient le facteur 6.
4. **Un but sans drapeau échappe au mécanisme.** `hasFlags` (`:209`, `:218`) : un but qui ne déclare aucun
   drapeau démarre sans consulter `flagGoalsArray` et **aucun autre but ne peut l'arrêter** par préemption.

### Ce que le fichier laisse ouvert (constaté, pas supposé)

- `removeGoal` (`:142-152`) n'efface **pas** `flagGoalsArray` : le tableau peut désigner un but qui n'est
  plus dans `availableGoals`. Sans effet observable (le but est arrêté, donc `isRunning()` est faux et
  `isPreemptedByAll` l'ignore, `:186`), mais c'est une référence morte qui survit.
- `importFrom` (`:104-127`) **partage la même instance** de set : `availableGoals = selector.availableGoals`
  (`:118`) puis `super.availableGoals = this.availableGoals` (`:78`). Deux champs, un seul set.
- `importFrom` ne fait que **poser** les drapeaux désactivés (`:123-126`) : il ne remet jamais un drapeau à
  `false`. Importer dans un sélecteur qui avait déjà des drapeaux coupés les garde coupés.
- `availableGoals` est déclaré `Sets.newHashSet()` (`:47`), donc d'ordre d'itération non spécifié, alors que
  l'ordre d'itération **décide** des ex æquo (voir §6). En pratique `importFrom` (`:118`) remplace le champ
  par le set de l'ancien sélecteur, celui de vanilla, ordonné par insertion : le `HashSet` du constructeur
  `:87` n'est atteint que par les sites d'appel qui passent un `Supplier<ProfilerFiller>`, et **il n'y en a
  aucun** dans MineColonies. Les 8 sites mesurés passent tous un sélecteur existant :
  `EntityCitizen.java:256-257`, `EntityMercenary.java:150-151`,
  `AbstractEntityMinecoloniesMonster.java:98-99`, `AbstractEntityMinecoloniesRaider.java:163-164`.
- `addGoal` (`:135`) crée un `WrappedGoal` neuf : enregistrer deux fois le même `Goal` donne deux entrées
  qui partagent l'état `isRunning` du but (le booléen est dans le `Goal`), et `removeGoal` les retire
  **les deux**. Aucune ligne ne refuse le doublon.

### La table réelle des priorités

Le fichier n'a **pas** de table : les priorités arrivent des entités. Mesuré sur les quatre qui l'utilisent :

- **Citoyen** — `EntityCitizen.java:350-355` : `0` `EntityAIFloat`, `0` `EntityAIInteractToggleAble`,
  `1` `LookAtEntityInteractGoal(Player)`, `2` `LookAtEntityInteractGoal(EntityCitizen)`,
  `3` `LookAtEntityGoal(LivingEntity)`.
- **Visiteur** — `VisitorCitizen.java:140-146` : `0` `FloatGoal`, `1` `OpenDoorGoal`, `1`
  `EntityAIInteractToggleAble`, `2`, `3`, `4` les trois buts de regard.
- **Cheval de cavalerie** — `CavalryHorseEntity.java:188-198` : `0`, `3`, `4`, `6`, `7`, `8`, `9`, et
  `10` sous condition `canPerformRearing()`.
- **Cibles hostiles** — `EventHandler.java:143-145` : `6` et `7` sur le `targetSelector` de tout `Enemy`
  quand `mobAttackCitizens` est vrai.

Les drapeaux, mesurés : `LookAtEntityInteractGoal.java:17` → `LOOK|MOVE` ; `LookAtEntityGoal.java:45` →
`LOOK` ; `ReturnToStableGoal.java:109` → `MOVE|LOOK` ; `EntityAIBreakDoor.java:50` → `MOVE` ;
`EntityAIInteractToggleAble` (`:34`) **n'appelle jamais `setFlags`** (`grep setFlags` sur `src/main/java` :
4 sites, aucun dans ce fichier) → **aucun drapeau** ; `EntityMercenaryAI` (`:25`) non plus. Les buts
vanilla (`FloatGoal`, `OpenDoorGoal`, `FollowParentGoal`, `BreedGoal`, `LookAtPlayerGoal`,
`RandomLookAroundGoal`, `RandomStandGoal`, `WaterAvoidingRandomStrollGoal`,
`NearestAttackableTargetGoal`) ne sont pas dans ce checkout : leurs drapeaux sont marqués `vanilla` dans la
table, **jamais** présentés comme mesurés.

Deux conséquences visibles dans les tables réelles :

- le citoyen a **deux** buts aux drapeaux identiques (`LOOK|MOVE`) en `1` et `2` : celui de `2` ne peut
  démarrer que quand celui de `1` ne tourne pas (`canBeReplacedBy` est strict, `:186`) ;
- `EntityAIInteractToggleAble` est en `0` **sans drapeau** : il peut tourner en même temps que tout et rien
  ne peut le remplacer — c'est la règle 4 en vrai, pas un cas d'école.

## 2. Trois prémisses du brief corrigées

1. **« buts incompatibles entre eux (masques de bits) »** — la source n'a pas de masque de bits : elle a
   **deux tableaux de `boolean[4]`** (`:42`, `:57`) et un `EnumSet` par but. Le masque est la *lecture* qui
   rend l'incompatibilité calculable, et le port l'écrit comme tel ([`flags::Flags`]) en reprenant
   l'encodage que le SDK utilise déjà (`GoalFlags`, `MOVE=1, LOOK=2, JUMP=4, TARGET=8`), vérifié par test.
2. **« la table des priorités »** — le fichier n'en contient aucune (voir §1) : il *reçoit* des priorités.
   Les quatre tables mesurées sont donc dans [`table`], avec la ligne `addGoal` de chacune, et le module
   sépare ce qui est mesuré (`flags_source`) de ce qui vient de vanilla.
3. **« un but dont les drapeaux se contredisent »** — Java ne le refuse pas : `setFlags` reçoit un
   `EnumSet` (`LookAtEntityInteractGoal.java:17`), qui absorbe un doublon sans un mot. Le port nomme deux
   choses à la place : `RepeatedFlag` (une liste de drapeaux construite à la main, refus nommé) et
   `table::Ambiguity` — dont le cas **réellement mesurable** est l'ex æquo : même priorité, même
   sélecteur, drapeaux qui se croisent, tranché par l'ordre d'itération (`:186`). Aucune des quatre tables
   mesurées n'en a (test `no_measured_table_is_ambiguous`), et une table fabriquée qui en a un est refusée
   et nommée.

## 3. Ce qui est livré

2 810 lignes de Rust, **58 tests**, tous citant leur ligne Java.

| Fichier | Lignes | Tests | Ce qu'il porte |
| --- | --- | --- | --- |
| `mod.rs` | 72 | — | la doctrine, les quatre règles, ce qui est couvert ailleurs |
| `flags.rs` | 459 | 14 | `Flag` (4, ordinaux `:62`), `Flags` (masque), `conflicts_with`/`intersection` (l'incompatibilité), `RepeatedFlag`, le pont `GoalFlags` |
| `table.rs` | 783 | 14 | `GoalKind` (17 genres, drapeaux + source), `Registration`, les 4 tables mesurées (21 lignes), `ambiguities` (ex æquo, doublons) |
| `selector.rs` | 774 | — | `Selector` : `tick` (`:200-240`), `isPreemptedByAll` (`:181-192`), démarrage (`:220-226`), arrêt (`:211-214`), `importFrom` (`:104-127`), `can_be_replaced_by`, `Use`/`Report`, `Refusal` (6), `StopReason` (3), `Event`, `Trace` |
| `tests.rs` | 722 | 30 | 30 scénarios de bout en bout, dont les quatre tables réelles comme cas de référence |
| `MANQUANT.md` | — | — | l'API qui manque, point par point, avec ce que j'aurais voulu écrire |

Les 30 tests de `tests.rs`, par ce qu'ils tranchent :

| Groupe | Tests | Ce qu'ils exigent |
| --- | --- | --- |
| échantillonnage | 3 | démarrer seulement à `counter == 1` (`:217`), la séquence `1,2,3,4,1…` (`:205`, `:235-238`) |
| priorité / préemption | 6 | priorité plus petite gagne (`:186`), égalité = personne ne remplace, plus fort arrête le détenteur puis démarre (`:223`, `:226`), `AlreadyRunning` (`:217`), `interruptable` faux bloque tout remplaçant |
| drapeaux désactivés | 3 | arrêt à la tique suivante (`:211`), refus nommé qui cite le drapeau (`:218`), réactivation puis démarrage à la tique d'échantillonnage |
| buts sans drapeau | 2 | démarre à côté de tout (`:218`), et **rien** ne le remplace (`:186`) |
| refus | 3 | cible disparue = même état que « pas prêt » (`TargetGoal.canUse()`), absence d'observation refusée et arrêt, `Blocked` porte la priorité du bloqueur |
| les 4 tables | 4 | citoyen : `[0,1,2]` démarrent, `3`/`4` bloqués par `2` ; visiteur : `[0,1,2,5]` ; cheval : `[0,1,5]` (et non `Breed`) ; cibles : une seule des deux à la fois |
| enregistrement | 3 | même `Goal` deux fois = deux entrées et un état partagé, `remove_goal` retire les deux, `import_from` accumule les drapeaux coupés |
| divers | 9 | ordre `stop → start → tick`, redémarrage dans la même tique, `running_entries` filtré par `isRunning` (`:247-251`), rien n'est évalué hors tique d'échantillonnage, sources des entrées, sélecteur vide |

## 4. Ce qui est couvert ailleurs, et pourquoi ce n'est pas recopié ici

- **`src/entity_ai/goals.rs:29-44`** — `Rule<S>.priority: u16` est un **rang dans une liste d'états**, et
  le module le dit lui-même (`goals.rs:4-8` : « Java's priority is *registration order* »). C'est l'axe
  « quelle transition part », pas « quel but tourne ». Rien à recopier, rien à corriger : les deux tables
  sont complémentaires, et ce module ne redéclare aucune des 14 tables d'`entity_ai`.
- **`src/ai/state.rs:527`** — `Machine<S, F>` est la machine d'un métier, un cran plus bas : le sélecteur
  décide *si* le métier tourne, la machine décide *où* il en est.
- **`src/entity_mobs_behaviour/goals.rs:8-13`** — le seul module qui disait déjà qu'« une priorité Java
  n'est pas un rang, c'est une clé ». Il porte l'**enregistrement** pour les monstres (`REGISTRY:146`,
  `goals_for:313`, `ordered:171`, `ties:177`) et **pas la sélection** : ni drapeaux, ni préemption, ni
  compteur, ni arrêt. C'est exactement ce que ce module ajoute, et `table::ambiguities` généralise son
  `ties` aux drapeaux. Sa phrase de `:96-99` (« à priorité égale, l'ordre d'insertion décide ») est
  **confirmée** par `:118` + `:78` : le `HashSet` de `:47` n'est pas celui qu'on itère. Point ouvert :
  ses 5 lignes n'ont pas de drapeaux (MANQUANT §6).
- **`src/entity_mobs_behaviour/mod.rs:63`** — même constat, écrit une deuxième fois côté module.
- **`src/entity_ai/avoid.rs:374-400`** — porte le **comportement** d'`EntityAIFloat` ; ce module ne dit que
  *quand* il a le droit de tourner.

## 5. Le jeu et le SDK : ce qui existe déjà, et pourquoi ce n'est pas un doublon

Trois choses existent et n'ont pas été refaites en silence :

1. **`mod_api::GoalFlags`** (`horizon-mod-vocab/src/entity/goals.rs:70-98`) : les quatre bits, exactement
   au même encodage. Le port garde `Flags` parce que le sélecteur doit **itérer** les drapeaux dans l'ordre
   des ordinaux (`:166`, `:222`), les **nommer** dans un refus et les **croiser** (`:186`) — trois choses
   qu'un type à champ privé et `contains` en inclusion ne donne pas. La correspondance est **prouvée** :
   `Flags::to_goal_flags`/`from_goal_flags` et les tests `the_mask_is_the_sdk_goal_flags_encoding` +
   `every_mask_round_trips_through_goal_flags` (16 masques).
2. **`horizon-client/src/mobs/goals.rs:104-198`** : le jeu a déjà un `GoalSelector`. Il n'est **pas**
   celui de MineColonies : il démarre à chaque tique (`:157-191`, pas de `counter`), purge les verrous
   périmés à chaque tique (`:166-170`, ce que `removeGoal` ne fait pas), et consulte `interruptable()`
   (`:182`). C'est précisément pourquoi le mod remplace le sélecteur : le port porte la **variante
   MineColonies**, pas un doublon du jeu. L'écart est nommé dans `MANQUANT.md` §1-2 — on ne peut pas
   installer cette variante par l'API de mods.
3. **`mod_api::Goal`/`GoalRegistrar`** (`goals.rs:105-171`) : l'exécution des buts existe côté API, les
   comportements existent côté port, mais rien ne les relie (`MANQUANT.md` §3).

## 6. Divergences assumées (et figées par un test)

- **Ordre d'itération.** Deux buts de même priorité qui veulent le même drapeau : le premier visité
  démarre, le second est bloqué (`:186`). Java n'a pas d'ordre garanti (`:47`) ; le port itère dans
  **l'ordre d'enregistrement**, qui est celui de la table et celui de vanilla. Divergence avec la lettre
  du fichier, convergence avec son comportement réel (`:118`).
- **`removeGoal` efface la case du drapeau**, Java la laisse. Non observable (le but est arrêté, donc
  `isRunning()` est faux et `isPreemptedByAll` l'ignorait), testé par
  `the_same_goal_registered_twice_shares_its_running_state`.
- **`importFrom` copie au lieu d'aliaser** (`:118`) : un `Selector` Rust n'a pas d'alias sans
  `Rc<RefCell<…>>`, et l'alias est un piège. Testé par
  `the_import_copies_the_registrations_instead_of_aliasing_them`.
- **`can_be_replaced_by` inclut `interruptable`.** La méthode est vanilla, pas dans ce checkout : la
  définition est reprise de l'implémentation du jeu (`horizon-client/src/mobs/goals.rs:182-183`) et du
  commentaire de l'API (`goals.rs:128-131`). MineColonies ne redéfinit jamais `isInterruptable` (0
  occurrence), donc aucune des 21 lignes mesurées n'est concernée — test
  `every_measured_row_is_interruptable`.
- **La taille.** 2 810 lignes là où le brief visait 600-900 : le surplus est dans les citations (chaque
  ligne de table porte ses deux sources) et dans les 58 tests. Je n'ai pas coupé de citation pour rentrer
  dans la fourchette.

## 7. Vérification

```
$ ssh deb '/home/zaccou/bin/module-check goal_selector'
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 9475 filtered out
module-check: VERT (goal_selector)
```

Trois erreurs de compilation ont été corrigées en bouclant sur cette commande, toutes les trois dans ce
module : `E0631` (`map(Flags::to_string)` — `ToString::to_string` prend `&self`, pas `self`), et deux
attentes de test fausses contre le code (un but qui ne peut pas démarrer à la tique 2 ne démarre pas à la
tique 2, et un `#[test]` collé à la fin d'un commentaire par une édition, qui laissait 57 tests au lieu de
58).

Une mesure intermédiaire est passée au rouge sur du code qui **n'est pas** de ce module :
`error[E0433]: cannot find 'decisions' in the crate root`, dans `src/ai_work_01..12` et `src/ai_gather`,
qui citaient `crate::decisions` alors que ce module n'existait pas encore dans l'arbre. C'est la panne
croisée décrite par `AGENTS.md` §1 (plusieurs agents écrivent en même temps) ; elle s'est résolue seule et
la mesure finale ci-dessus est verte sur l'arbre complet.
