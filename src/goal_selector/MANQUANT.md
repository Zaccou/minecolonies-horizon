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

## 3. Exécuter les buts déjà portés

Les comportements existent (`crate::entity_ai`, `crate::ai`), mais aucun n'implémente `mod_api::Goal` :

- `Goal` demande `flags()` (`goals.rs:107`)
  et `is_interruptable` (`:130`), que ce module sait fournir
  (`table::GoalKind::flags` → `Flags::to_goal_flags`) ;
- `can_use`/`can_continue`/`start`/`stop`/`tick` demandent un `&mut GoalContext`, et les faits des
  modules portés viennent d'ailleurs : `entity_ai::facts::CitizenFacts`, `WanderFacts::roll`,
  `FoodFacts`, `GuardFacts`… Ces faits portent la colonie, la hutte, l'inventaire, la nourriture — que
  `GoalContext` **n'expose pas** (il expose le mob, le monde, le hasard et cinq écritures de
  déplacement/regard/saut/cible).

Ce que j'aurais voulu écrire : un adaptateur `Goal for EntityAIFloat` qui traduit `GoalContext` en
`facts::CitizenFacts`. Il n'y a rien à inventer côté API : c'est un travail d'adaptation qui n'entre pas
dans ce dossier, et qui suppose le point 1 pour que le sélecteur soit celui de MineColonies.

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
