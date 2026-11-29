# Ce qui manque au sélecteur de buts

Ce que le port ne peut pas faire, avec l'API exacte qui manque. Rien de ce qui suit n'est écrit en code
fictif : le module ne compile que ce qui existe, et il ne dépend du SDK que par `mod_api::GoalFlags`
(`horizon-mod-vocab/src/entity/goals.rs:70-98`), dont l'encodage est vérifié par test.

## 1. Remplacer le sélecteur d'une entité — le manque principal

`CustomGoalSelector` **est** le sélecteur : `EntityCitizen.java:256-257`,
`EntityMercenary.java:150-151`, `AbstractEntityMinecoloniesMonster.java:98-99` et
`AbstractEntityMinecoloniesRaider.java:163-164` remplacent le `GoalSelector` vanilla par le leur.

L'API de mods ne permet que d'**ajouter** des buts à un sélecteur existant :

- `EntityPart::register_goals(&mut GoalRegistrar<'_>)` (`horizon-mod-vocab/src/entity/goals.rs:9-46`) ;
- `GoalRegistrar::add_goal(priority: i32, goal)` / `add_target_goal(priority, goal)`
  (`goals.rs:156-163`).

Il n'existe ni `wrap_selector`, ni hook qui rende le `GoalSelector` d'une entité, donc le port ne peut pas
installer sa propre règle de sélection. Conséquence **mesurable** : la tique 1 sur 4 (`:217`) n'est pas
reproductible. Le sélecteur du jeu démarre à **chaque** tique (`horizon-client/src/mobs/goals.rs:171-191`)
et purge les verrous périmés à chaque tique (`:166-170`), là où `CustomGoalSelector` les garde. Ce que
j'aurais voulu écrire : un `[[native.mixin]]` sur `Mob.registerGoals` qui remplace le sélecteur par
`Selector`, ou une `EntityPart` qui rend un sélecteur de remplacement. Aucun des deux n'existe dans
`entity/goals.rs`.

## 2. Observer l'état du sélecteur vivant

`GoalContext` (`goals.rs:214-275`) donne `mob()`, `host()`, `random()`, `move_to`, `move_to_path`,
`stop_navigation`, `look_at`, `set_target`, `jump`. Il ne donne **ni** `is_running(name)`, **ni**
`flag_holder(MOVE)`, **ni** la liste des priorités enregistrées.

Ce que j'aurais voulu écrire : `GoalRegistrar::registered() -> impl Iterator<Item = (i32, GoalFlags,
&'static str)>` et `GoalContext::running_goals()`. Sans eux, `Selector::trace` ne peut pas être comparée
à l'état du jeu : la trace est la seule vérité, et un désaccord avec le jeu serait invisible. C'est la
raison pour laquelle tous les tests de ce module sont des tests de la **règle**, pas des tests
d'intégration.

## 3. Exécuter les buts déjà portés — la mesure, but par but (29/11/2026)

Les cinq buts de `CITIZEN` ont leur comportement porté (`crate::entity_ai::avoid`), et aucun
n'implémente `mod_api::Goal`. Ce n'est pas un oubli : **chacune des cinq lignes demande au moins un
fait que l'API n'expose pas**, donc aucun adaptateur ne peut être écrit sans mentir. Le tableau
nomme, ligne par ligne, le comportement qui devrait tourner, les faits qu'il lit, l'identifiant du
SDK qui les donne, et celui qui manque.

| But (`table.rs:220-244`) | Comportement porté | Faits portés | Ce que `GoalContext` donne | Ce qui manque |
| --- | --- | --- | --- | --- |
| `FloatMinecolonies` | `float_tick` (`avoid.rs:392`), le `tick` seul | trois `bool` (`avoid.rs:393-395`) ; `can_use` est celui de `FloatGoal` vanilla | `entity_eye_fluid` (`entities.rs:482`), `fluid_type_properties` (`block_states.rs:186`) pour `canSwim`, `entity_fluid_heights` (`entities.rs:475`), `level_block` (`levels.rs:351`), `move_to_path` (`goals.rs:254`) | `Mob.getFluidJumpThreshold` ; la pause de navigation ; un job à prédicat (`EscapeWater`) |
| `InteractToggleAble` | `toggle_can_use` (`:257`), `toggle_can_continue` (`:287`), `toggle_tick` (`:312`) | `ToggleFacts` (`facts.rs:796-812`) | `entity_is_passenger` (`entities.rs:367`), `entity_vehicle` (`:362`), `entity_on_ground` (`:255`), `level_block_property` (`levels.rs:357`), `random` (`goals.rs:235`) | `Entity.hadHorizontalCollision` (monture et soi) ; la collision verticale ; `getNavigation().getPath()` (nœuds, index) ; le type `ICitizenJobMount` ; `ColonyConstants.rand` |
| `LookPlayerInteract` | `look_can_use` (`:197`), `look_can_continue` (`:213`), `look_tick` (`:220`) | `LookFacts` (`facts.rs:725-746`) | `level_entities_in` (`levels.rs:308`), `entity_kind` (`entities.rs:183`), `entity_block_position` (`:173`), `entity_distance_to_sqr` (`:324`), `entity_is_invisible` (`:544`), `living_has_line_of_sight` (`living.rs:147`), `living_alive` (`:123`) | `ColonyConstants.rand` ; `AbstractJobGuard.isAsleep` ; `LivingEntity.getVisibilityPercent` |
| `LookCitizenInteract` | idem | idem | idem | idem |
| `LookLiving` | idem | idem | idem | idem |

Chemins complets des identifiants du SDK :
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/{entities,levels,mobs,living,block_states}.rs`
et `.../src/entity/goals.rs` ; `random` est `GoalContext::random` (`goals.rs:235`).

`cx.host()` (`goals.rs:230`) rend le `&dyn Host` entier : toutes les lectures des zones `host/*`
sont ouvertes à un but, y compris celles que le corps de ce ticket croyait hors d'atteinte
(`fluid_type_properties`, `block_states.rs:186`). La seule limite est celle du commentaire de
`GoalContext` : un autre mob que celui du but répond depuis l'instantané du tick, donc ses
lectures non portées par l'instantané rendent `None`. Ce qui manque n'est donc pas la portée du
contexte, mais des **identifiants** précis — c'est ce que nomme la colonne de droite.

### 3.1 `FloatMinecolonies` (`EntityAIFloat`)

`can_use` n'est pas dans le fichier : `EntityAIFloat extends FloatGoal` (`:16`) et ne redéfinit que
`tick` (`EntityAIFloat.java:40-76`). Le `canUse` vanilla demande `isInWater()`, `getFluidHeight(WATER) >
getFluidJumpThreshold()` et `isInLava()` : trois sur quatre ont un identifiant
(`entity_is_in_water` `entities.rs:487`, `entity_fluid_heights` `:475`, `entity_is_in_lava` `:491`),
**`getFluidJumpThreshold` n'en a pas**. Le `tick` demande en plus `getEyeInFluidType().canSwim(owner)`
(`:42`) : `entity_eye_fluid` (`:482`) rend l'identifiant du fluide, `fluid_key` (`block_states.rs:14`)
en fait la clé et `fluid_type_properties` (`block_states.rs:186`) en donne `can_swim`
(`block/fluid_states.rs:41`) — le fait est donc lisible, sans hypothèse sur `minecraft:water`. L'évasion elle-même
(`nav.setPathJob(new PathJobEscapeWater(...))`, `setPauseTicks(20 * 15)`) n'a pas de primitive :
`move_to_path` (`goals.rs:254`) prend un chemin déjà calculé, et la recherche du port ne sait pas
répondre à un job à prédicat (`src/pathfinding_api/MANQUANT.md` §2).

### 3.2 `InteractToggleAble` (`EntityAIInteractToggleAble`)

`can_use` (`:118-146`) lit trois faits de collision — `mount.hadHorizontalCollision()` (`:124`),
`entity.hadHorizontalCollission()` et `entity.verticalCollision && !entity.onGround()` (`:132`) —
puis `checkPath` lit `nav.getPath()` (`:163`) et ses nœuds (`:175-230`). Aucun des deux premiers n'a
d'identifiant : la zone `MobsHost`/`EntitiesHost` donne `entity_on_ground` (`entities.rs:255`) mais
pas les drapeaux de collision — `grep collision` sur `host/` ne rend que des lectures de **boîte**
(`level_collision_boxes` `levels.rs:665`, `level_has_collisions` `:698`), une écriture
(`entity_set_collision_exclusions` `entities.rs:828`) et `block_collision` (`client_view.rs:10`).
`mob_is_done`
(`mobs.rs:64`) est `isDone()` : il ne porte ni `getNodeCount`, ni `getNextNodeIndex`, ni `getNode(i)`,
donc la liste `positions` (`facts.rs:806`) reste incalculable. Le type `ICitizenJobMount` n'existe pas
côté port, et `update_roll` (`facts.rs:808`) est un tirage `ColonyConstants.rand` (voir 3.3).

### 3.3 Les trois regards (`LookAtEntityGoal` et son sous-type)

`LookAtEntityInteractGoal` n'ajoute que `MOVE` aux drapeaux (`LookAtEntityInteractGoal.java:12-18`) :
les trois lignes exécutent `look_can_use` (`avoid.rs:197`) avec les constantes de leur appel —
3,0 / 0,2 pour le joueur (`EntityCitizen.java:353`, `Constants.java:65`), 5,0 / 0,02 pour le citoyen
(`:354`, `:66-67`), 6,0 / 0,02 pour le vivant (`:355`, `:64`). Presque tous les faits de `LookFacts`
(`facts.rs:725-746`) ont un identifiant : le plus proche se calcule avec `level_entities_in`
(`levels.rs:308`) filtré par `entity_kind` (`entities.rs:183`) ou `living` (`living.rs:15`), placé par
`entity_block_position` (`:173`), mesuré par `entity_distance_to_sqr` (`:324`), filtré par
`entity_is_invisible` (`:544`) et `living_has_line_of_sight` (`living.rs:147`) ; `alive` et
`distance_sqr` par `living_alive` (`:123`) et `entity_distance_to_sqr` (`:324`). Trois faits manquent :

- **`probability_roll`** — `ColonyConstants.rand.nextFloat()` (`LookAtEntityGoal.java:51`) est un
  `Random` **statique partagé par tout le code de colonie**, pas le flux du mob.
  `GoalContext::random` (`goals.rs:235`) est `mob.getRandom()`, `level_random` (`levels.rs:633`) est
  celui du niveau : tirer dans l'un ou l'autre consommerait un autre flux et décalerait tous les
  tirages suivants. Le port a déjà la doctrine inverse — un tirage `ColonyConstants.rand` **arrive
  comme fait** (`src/data_listeners/recruitment.rs:42`) — et un but n'a personne à qui le demander.
- **`guard_asleep`** — `citizen.getCitizenJobHandler().getColonyJob() instanceof AbstractJobGuard &&
  job.isAsleep()` (`:73-76`). Rien dans l'API ne nomme un métier de colonie ; `living_is_sleeping`
  (`living.rs:65`) est `Entity.isSleeping`, un autre fait. Le citoyen du port n'a pas encore de métier
  (`src/citizen.rs`), donc aucune attache ne pourrait le porter non plus.
- **la visibilité du plus proche** — `WorldUtil.getNearestEntity` (`WorldUtil.java:401-448`) écarte
  sur `canBeSeenByAnyone()` (`:413`) et `getVisibilityPercent(livingEntity)` (`:424`).
  `entity_is_invisible` couvre le premier ; **aucun identifiant ne couvre le second**.

Un écart de port, noté ici et **non corrigé** (`src/entity_ai` est hors périmètre) :
`look_can_use` (`avoid.rs:197-205`) répond vrai sur `facts.target.is_some() || facts.nearest.is_some()`,
alors que Java **écrase** `lookAt` par le plus proche (`:62-72`) : un `target` sans `nearest` ne fait
jamais démarrer le but. L'adaptateur devra lire le fait comme Java, pas comme `LookFacts` le compose.

### 3.4 Pourquoi il n'y a pas d'adaptateur

Aucune des cinq lignes n'a son compte de faits entier — un pour `FloatMinecolonies` (`can_use`), quatre
pour `InteractToggleAble`, trois pour chacun des regards. `part.rs:60-62` garde donc `can_use` à
`false` : ce n'est pas un contournement, c'est la seule réponse vraie tant que les identifiants
ci-dessus manquent. Un adaptateur devra aussi porter les **paramètres de ligne** (3,0 / 0,2 …), que
`table::Registration` (`table.rs:180-189`) ne porte pas encore : ils viennent avec les faits, pas avant.

## 4. Les drapeaux des buts vanilla

`FloatGoal`, `OpenDoorGoal`, `FollowParentGoal`, `BreedGoal`, `LookAtPlayerGoal`,
`RandomLookAroundGoal`, `RandomStandGoal`, `WaterAvoidingRandomStrollGoal`,
`NearestAttackableTargetGoal` ne sont pas dans ce checkout. Leurs drapeaux sont marqués `vanilla` dans
`table::GoalKind::flags_source` et **jamais** présentés comme mesurés.

Ce qu'il faudrait : les sources décompilées de la version visée, ou `javap` sur
`/workspace/horizon/.local/minecraft/26.3/jars/client.jar` (les classes y sont, en bytecode). Ce n'est pas
fait ici : hors du périmètre d'un module de décision, et le résultat ne changerait aucun test.

## 5. `importFrom` qui alias

`CustomGoalSelector.java:118` fait `availableGoals = selector.availableGoals` puis `:78`
`super.availableGoals = this.availableGoals` : deux champs, **une seule instance**. Le port copie
(`Selector::import_from`), parce qu'un `Selector` Rust n'a pas d'alias sans `Rc<RefCell<…>>`, et parce que
l'alias est un piège (retirer un but de l'un le retire de l'autre). La divergence est figée par
`tests::the_import_copies_the_registrations_instead_of_aliasing_them` : elle ne peut pas changer en
silence. Aucune API ne manque ici — c'est un choix, et il est dit.

## 6. Ce que la sélection ne couvre pas, volontairement

- **La cadence de tique d'un but** (`Goal.requiresUpdateEveryTick`, `Goal.isInterruptable` côté API ;
  `horizon-mod-vocab/src/entity/goals.rs:118-132`, et `reduced(ticks)` côté jeu,
  `horizon-client/src/mobs/goals.rs:91-93`) : `interruptable` est porté parce qu'il **décide** une
  préemption (`:186`) ; `requires_update_every_tick` ne décide rien de la sélection, il ne fait que la
  fréquence de `tick()`, et il est hors de ce module.
- **Les lignes conditionnelles** : `CavalryHorseEntity.java:196` (`canPerformRearing()`) et
  `EventHandler.java:140-142` (`mobAttackCitizens` et le test d'instance) sont portées comme un champ
  `when: Option<&'static str>` — la condition est **nommée**, pas évaluée. Aucun fait ne dit si un cheval
  peut se cabrer : c'est une donnée d'espèce, qui appartient à `crate::entity_mobs` ou au contenu.
- **Les lignes de `MobAIRegistry`** (`crate::entity_mobs_behaviour::goals::REGISTRY`, 5 lignes) : elles
  n'ont pas de drapeaux portés. Les brancher ici demande de remplir `MobGoal::flags()`, ce qui suppose le
  point 4 pour `FloatGoal`, `LookAtPlayerGoal` et `NearestAttackableTargetGoal`.
