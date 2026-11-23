# RAPPORT_AUDIT — relecture de fidélité de `src/entity_ai`

Deuxième passe, même fichier. La **passe 1** (17/11, matin) a couvert les buts de
citoyen (`eat`, `sleep`, `sick`, `mourn`, `idle`, `avoid`, `visitor`) et les quatre
formules de combat ; ses 58 lignes sont résumées en annexe, inchangées.

Cette passe attaque ce que la passe 1 n'avait pas touché, c'est-à-dire ce que la
consigne met en priorité :

1. **l'ordre des vérifications de cible** (`TargetAI`, `AttackMoveAI`, `ThreatTable`) ;
2. **les bornes de portée et de cadence** (`getAttackDistance`, `getAttackDelay`,
   `nextAttackTime`, `MAX_DISTANCE`/`MIN_DISTANCE` du portail) ;
3. **ce qui est sauvegardé** (la table de menace, la mémoire de combat) ;
4. **les refus nommés** (le `Refusal` de `threat.rs`) ;
5. **la différence entre l'IA du garde et celle du raider**.

Treize groupes de corrections (§3), cinq prémisses du brief rectifiées (§5), une
affirmation fausse du port (`threat/MANQUANT.md`) retirée. Aucune compilation,
aucun `git`.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. j'ouvre le `fichier.java:ligne` cité dans le commentaire du Rust, **et** le Java
   à cette ligne ;
2. je **re-dérive la règle depuis le Java** avant de relire le Rust : la borne
   (stricte ou non), l'ordre des parcours et des `||`/`&&` (court-circuit),
   le refus nommé, la constante, le cas vide, la valeur de retour ;
3. je compare ; je ne touche au Rust que là où **une ligne Java le contredit** ;
4. si le désaccord est dans le test, c'est le test qui change, avec la ligne Java
   citée dans le commentaire ;
5. quand je ne peux pas trancher, la ligne du tableau porte `a verifier`.

Ce que je **n'ai pas** fait : compiler (interdit, l'orchestrateur le fait), lire le
SDK autrement que par ses signatures, ou conclure quoi que ce soit d'un test vert.
Les trois prémisses du brief que j'ai trouvées fausses sont au §5.

---

## 2. Le tableau de cette passe

`Rust` = fichier et ligne **après** correction. `Java` = `fichier.java:ligne` du
corps de la méthode, pas de son commentaire.

| # | Règle Java | Java | Rust | Rust | Verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | `ThreatTable.addThreat` | `ThreatTable.java:62-92` | `threat::add_threat` | `threat.rs:426` | fidèle |
| 2 | `ThreatTableEntry.addThreat` (zéro ne rafraîchit pas `lastSeen`) | `ThreatTableEntry.java:36-45` | `threat::add_to` | `threat.rs:694` | fidèle |
| 3 | don de distance `max(0, 7 - manhattan/4)` | `ThreatTable.java:86` | `threat::distance_threat` | `threat.rs:707` | fidèle |
| 4 | don de blessure `(int) max(0, 2 - 3*hp/max)` | `ThreatTable.java:87` | `threat::health_threat` | `threat.rs:722` | fidèle |
| 5 | `adaptTableToThreat` (bulle, `>` strict, suivi de l'index) | `ThreatTable.java:122-144` | `ThreatTable::adapt` | `threat.rs:661` | fidèle |
| 6 | marge de bascule 10 % en mêlée / 30 % à distance | `ThreatTable.java:159-181` | `target` + `beats` | `threat.rs:476` / `:745` | fidèle |
| 7 | purge paresseuse de l'entrée courante (2 min, `canBeSeenAsEnemy`) | `ThreatTable.java:183-187` | `target` | `threat.rs:476` | fidèle (refus nommés) |
| 8 | cible qui tient sa propre table → `addThreat(owner, 0)` | `ThreatTable.java:194-197` | `Target::registers_owner` | `threat.rs:264` | fidèle |
| 9 | `markInvalidTarget` (mort retirée, `-1` parqué, `!= -1` seulement) | `ThreatTable.java:235-256` | `mark_invalid_target` | `threat.rs:561` | fidèle |
| 10 | `resetCurrentTargetThreat` (`> 0` seulement) | `ThreatTable.java:220-230` | `reset_current_target_threat` | `threat.rs:582` | fidèle (aucun appelant en Java) |
| 11 | `removeCurrentTarget` | `ThreatTable.java:261-270` | `remove_current_target` | `threat.rs:599` | fidèle |
| 12 | `getThreatFor` répond `-1` si absent | `ThreatTable.java:100-115` | `threat_of` → `Option` | `threat.rs:457` | fidèle (sentinel → `None`) |
| 13 | purge complète | **n'existe pas** | `ThreatTable::purge` | `threat.rs:623` | port-only, signalé |
| 14 | `isEntityValidTarget` (soi, mort, fake, portée, « qui m'a frappé ») | `TargetAI.java:91-104` | `combat::is_entity_valid_target` | `combat.rs:202` | **partiel** (identité par position) |
| 15 | `checkForTarget` : mort = `!target.isAlive()` de l'entité tenue | `TargetAI.java:56` | `combat::check_for_target` | `combat.rs:226` | **divergent → corrigé** (a) |
| 16 | `searchNearbyTarget` : menace pour **tous** les valides, jamais `target` | `TargetAI.java:150-166` | `combat::search_nearby_target` | `combat.rs:340` | **divergent → corrigé** (b) |
| 17 | `getSearchArea` (losange d'une direction sur quatre) | `TargetAI.java:188-201` | `combat::search_box` | `combat.rs:289` | fidèle |
| 18 | `getYSearchRange` (`Y_VISION`, `+25` au poste) | `TargetAI.java:208-211`, `RangeCombatAI.java:420-428` | `combat::y_search_range` | `combat.rs:276` | fidèle |
| 19 | `move` (30 s sans vue, `-1` par échec, `pathAttempts > 5`, re-path) | `AttackMoveAI.java:55-107` | `combat::move_step` | `combat.rs:358` | fidèle |
| 19b | `resetTarget` : `markInvalidTarget()`, mais **pas** si l'IA ne tenait rien | `TargetAI.java:109-128`, `:126`, `:111-114` | `combat::reset_target` + `Scene::marks_invalid` | `combat.rs:261` | **divergent → corrigé** (m) |
| 20 | `tryAttack` : cadence `nextAttackTime >= gameTime` | `AttackMoveAI.java:140` | `combat::try_attack` | `combat.rs:418` | **divergent → corrigé** (c) |
| 21 | `getAttackDistance` ranger, accumulateur **`int`** | `RangeCombatAI.java:230-258` | `combat::range_attack_distance` | `combat.rs:550` | **divergent → corrigé** (d) |
| 22 | `getAttackDistance` druide, même accumulateur | `DruidCombatAI.java:184-200` | `combat::druid_attack_distance` | `combat.rs:607` | **divergent → corrigé** (d) |
| 23 | `getAttackDelay` chevalier `max(32 - A/(2ou3), 16)` | `MeleeCombatAI.java:360-366` | `combat::melee_attack_delay` | `combat.rs:493` | fidèle |
| 24 | `getAttackDamage` chevalier (6 modificateurs, ordre) | `MeleeCombatAI.java:310-352` | `combat::melee_attack_damage` | `combat.rs:507` | fidèle |
| 25 | `getAttackDelay` ranger `60 * (marksman ? 0.67 : 1)` | `RangeCombatAI.java:260-264` | `combat::range_attack_delay` | `combat.rs:573` | fidèle |
| 26 | `notifyGuardsOfTarget` : **deux** effets (hut entier, puis raiders) | `CombatUtils.java:104-126` | `notifies_guards` + `comrade_gets_target` | `combat.rs:684` / `:692` | **partiel → corrigé** (e) |
| 27 | `isAttackableTarget` du garde (liste d'hostiles, joueurs, étrangers) | `AbstractEntityAIGuard.java:811-847` | `combat::guard_attackable_target` | `combat.rs:666` | fidèle |
| 28 | `shouldSleep` (`nextInt(A/2+20) == 1` puis tirage) | `AbstractEntityAIGuard.java:268-290` | `guard::should_sleep` | `guard.rs:203` | fidèle |
| 29 | `sleep` : `\|\|` court-circuitant, puis `removeCurrentTarget()` | `AbstractEntityAIGuard.java:314-332` | `guard::sleep_on_duty` | `guard.rs:230` | **divergent → corrigé** (f) |
| 30 | `shouldFlee` (`(int)maxHealth * 0.2`, `> 20`, RETREAT) | `AbstractEntityAIGuard.java:353-361` | `guard::should_flee` | `guard.rs:268` | fidèle |
| 31 | `regen` (`< (int)maxHealth * 0.75`, menace à moins de 10) | `AbstractEntityAIGuard.java:368-385` | `guard::regen` | `guard.rs:283` | fidèle |
| 32 | `wakeUpGuard` (30 ticks, `2.25` au carré, `walkToUnSafePos` **4**) | `AbstractEntityAIGuard.java:229-261` | `guard::wake_up_guard` | `guard.rs:316` | **divergent → corrigé** (g) |
| 33 | `patrol` manuel (`nextInt(5) <= 1`) et automatique (`walkToSafePos`) | `AbstractEntityAIGuard.java:510-542` | `guard::patrol` | `guard.rs:384` | **partiel → corrigé** (h) |
| 34 | `patrolMine` (le niveau disparu réécrit le réglage en `PATROL`) | `AbstractEntityAIGuard.java:549-584` | `guard::patrol_mine` | `guard.rs:419` | partiel (assumé) |
| 35 | `decide` (timer post-incrémenté, `> 10`, armure 5 %, glow) | `AbstractEntityAIGuard.java:664-720` | `guard::decide` | `guard.rs:430` | fidèle |
| 36 | `getPersecutionDistance` (80/30/10, +20 chevalier) | `AbstractEntityAIGuard.java:757-773` | `guard::persecution_distance` | `guard.rs:480` | fidèle |
| 37 | `isWithinPersecutionDistance` (somme **élevée au carré**) | `AbstractEntityAIGuard.java:728-731` | `guard::within_persecution_distance` | `guard.rs:499` | fidèle |
| 38 | `canBeInterrupted` / `canHelp` / `startHelpCitizen` (+20) | `AbstractEntityAIGuard.java:776-784`, `:643-657`, `:628-635` | `can_be_interrupted` / `can_help` / `help_threat` | `guard.rs:505` / `:517` / `combat.rs:697` | fidèle |
| 39 | table de priorité du garde (11 + 3 `addTransition`) | `AbstractEntityAIGuard.java:168-181`, `AbstractEntityAIFight.java:73-77` | `GUARD_TABLE` + `guard::machine` | `goals.rs` / `guard.rs:546` | fidèle (14 règles, cadences vérifiées) |
| 40 | `getThreatTable()` du citoyen et du monstre | `EntityCitizen.java:224`, `AbstractEntityMinecoloniesMonster.java:76` | `ThreatTable::new(owner)` | `threat.rs:378` | fidèle |
| 41 | ce que `hurt` ajoute (dégâts **après** réduction) | `EntityCitizen.java:1413-1416`, `AbstractEntityMinecoloniesMonster.java:295-305` | `Hit::threat` | `threat.rs:150` | fidèle (doc corrigée, i) |
| 42 | `MAX_DISTANCE`/`MIN_DISTANCE` du portail, comparés **au carré** | `EntityAIInteractToggleAble.java:49`, `:54`, `:427` | `avoid::TOGGLE_MAX_DISTANCE` / `_MIN_` | `avoid.rs:56` / `:59` | **divergent → corrigé** (j) |
| 43 | `EntityAIFloat.tick` (3 branches, 78 lignes en tout) | `EntityAIFloat.java:40-76` | `avoid::float_tick` | `avoid.rs:392` | logique fidèle, **citations corrigées** (k) |
| 44 | IA du raider : les trois crochets qui diffèrent du garde | `RaiderMeleeAI.java:80-96`, `RaiderRangedAI.java:150-208` | *absent* | — | absent (hors périmètre, documenté) |
| 45 | partage de menace entre raiders à ±10 blocs | `AbstractEntityMinecoloniesMonster.java:295-305` | *absent* | — | absent (hors périmètre) |

Les 156 constantes typées (`Tuned`/`TunedF`) du dossier ont en plus été
confrontées **par script** à la ligne Java qu'elles nomment : voir §6.

---

## 3. Divergences corrigées

Dix corrections de comportement — plus les citations et une constante morte qui
allaient avec. Dans chaque cas : ce que le Rust faisait, ce que le Java dit, ce qui
a changé.

**Après la compilation de l'orchestrateur : un seul test rouge dans ce dossier,
`combat::tests::a_dead_target_is_dropped_and_a_new_one_is_looked_for`. C'était le
décor du test, pas l'implémentation** — il posait une cible tenue morte
(`target_alive = false`) en laissant la table répondre la **même entité vivante**,
un état que Java ne peut pas produire (`ThreatTable.java:183-187` retire l'entrée
dont `canBeSeenAsEnemy()` est faux) ; le `true` rendu était donc le `return true` de
`TargetAI.java:76`. Décor corrigé (`threat_target = None`), second cas ajouté pour la
relève sur une cible vivante, voir §7. **En re-dérivant `resetTarget` à cette
occasion, une dixième divergence est sortie : l'entrée refusée n'était jamais parquée
(item (m)), corrigée dans la même passe.**

### (a) `checkForTarget` tuait des cibles vivantes — `TargetAI.java:56`

Java :

```java
if (target != null && !target.isAlive()) { onTargetDied(target); target = null; }
```

Le Rust lisait la vivacité sur **l'entrée courante de la table** :

```rust
let still_alive = scene.facts.threat_target
    .map(|threat| threat.alive && threat.pos == held).unwrap_or(false);
```

Une entrée qui devenait périmée (`ThreatTable.java:183`) ou qu'on parquait
(`:249`) sortait de `threat_target`, donc `still_alive` valait `false`, donc
`onTargetDied` se déclenchait — et `onTargetDied` donne l'expérience et incrémente
la statistique de kills (`MeleeCombatAI.java:435-441`). **Un garde gagnait de
l'expérience pour une cible qui avait fui.**

Corrigé : nouveau fait `CombatFacts::target_alive` (la réponse du porteur à
`target.isAlive()`, `facts.rs:851-857`), et `check_for_target` ne conclut à la mort
que sur celui-là. Deux tests : `a_dead_target_is_dropped_and_a_new_one_is_looked_for`
et `a_target_that_only_left_the_table_is_not_a_corpse`.

### (b) `searchNearbyTarget` choisissait une cible que Java ne choisit pas — `TargetAI.java:150-166`

Java parcourt le résultat de `getEntitiesOfClass` et, pour **chaque** entité qui
passe `isEntityValidTarget` **et** `hasLineOfSight`, fait `addThreat(entity, 0)`
(`:162-165`) ; il ne retient pas « la plus proche », il ne s'arrête pas à la
première, et **il n'affecte jamais `target`** : la cible est choisie au tick suivant
par `checkForTarget` → `getTarget()`.

Le Rust gardait un seul candidat (`nearest_valid: Option<Pos>`) et écrivait
`memory.target = Some(pos)` — ce qui court-circuitait la table *et* sautait
`onTargetChange`, donc la notification des autres gardes
(`MeleeCombatAI.java:419-424`).

Corrigé : `CombatFacts::valid_seen: Vec<Pos>` (tous les candidats, dans l'ordre du
balayage), `Scene::notify` (ce que l'appelant doit passer à `addThreat(x, 0)`), et
`search_nearby_target` n'écrit plus `memory.target`.

### (c) la cadence de frappe était d'un tick trop courte — `AttackMoveAI.java:140`

```java
if (nextAttackTime >= user.level.getGameTime() || !isInDistanceForAttack(target)) return null;
```

Le Rust testait `next_attack_time > game_time` : à l'égalité il frappait, Java non.
Le test `a_swing_happens_only_when_the_timer_is_up_and_the_target_is_in_reach`
attendait explicitement le comportement faux (`next_attack_time = 100`,
`game_time = 100` → coup) — **c'est le test qui était faux**, il est corrigé avec la
ligne Java en commentaire, et il vérifie maintenant les trois cas (avant, pile,
après).

### (d) la portée du ranger gardait les décimales — `RangeCombatAI.java:233-249`

```java
int attackDist = BASE_DISTANCE_FOR_RANGED_ATTACK;
if (...) attackDist += getBuildingLevelEquivalent();          // int
if (...) attackDist += (level / 50.0f) * 15;                  // float, tronqué ici
attackDist = Math.min(attackDist, MAX_DISTANCE_FOR_RANGED_ATTACK);
if (target != null) attackDist += user.getY() - target.getY(); // double, tronqué ici
if (GUARD) attackDist += GUARD_BONUS_RANGE;
```

`attackDist` est un **`int`** et chaque `+=` rétrécit : la compétence et la
dénivellation sont tronquées **à l'étape où elles sont ajoutées**. Le port
accumulait en `f64`. Adaptabilité 33 : Java donne `10 + 9 = 19` blocs, le port
donnait 19,9 — et 19,9 > 19 change le résultat de `isInAttackDistance`.
Même chose pour le druide (`DruidCombatAI.java:187-196`). Corrigé aux deux endroits,
test `the_ranger_truncates_the_skill_and_the_height_where_java_does`.

### (e) `notifyGuardsOfTarget` n'avait qu'une de ses deux branches — `CombatUtils.java:104-126`

La méthode Java fait deux choses indépendantes :

1. `:108-111` — **chaque** citoyen assigné au hut, si son `getLastHurtByMob()` est
   nul, reçoit `addThreat(target, 0)` ; **aucun test de distance** ;
2. `:114-125` — **et seulement si** la cible est un raider, chaque hut de gardes à
   moins de `callRange` (au carré) voit son prochain point de patrouille déplacé sur
   la cible.

Le port n'avait que la 2, et son commentaire présentait `notifies_guards` comme *la*
règle. Corrigé : `notifies_guards` documenté comme la branche 2, et
`comrade_gets_target(!last_hurt_by_mob)` ajouté pour la branche 1 (test
`the_whole_hut_is_told_and_only_the_free_citizens_listen`).

### (f) le réveil d'un garde endormi brûlait un tick de sieste — `AbstractEntityAIGuard.java:316`

```java
if (worker.getLastHurtByMob() != null || (sleepTimer -= getTickRate()) < 0) { ... }
```

`||` court-circuite : un garde frappé sort **sans** décrémenter. Le port décrémentait
d'abord. Corrigé, et la sortie expose maintenant `Scene::cleared_threat_target` pour
le `getThreatTable().removeCurrentTarget()` de la ligne `:319`, qui manquait
totalement.

### (g) `wakeUpGuard` marchait à un bloc du dormeur — `AbstractEntityAIGuard.java:250`

`walkToUnSafePos(sleepingCitizen.blockPosition())` est la surcharge à **un**
argument, et `AbstractEntityAIBasic.java:840-843` en fixe la distance d'arrêt à **4**.
Le port enregistrait `(sleeper, 1)`. Corrigé (test mis à jour).

### (h) `patrol` ne demandait pas la marche — `AbstractEntityAIGuard.java:535`

`walkToSafePos(currentPatrolPoint)` = `walkToPos(worker, pos, 4, true)`
(`AbstractEntityAIBasic.java:830-833`). Le port ne produisait rien quand le point
était chargé : le garde mémorisait le point sans jamais y aller. Corrigé :
`walked_to = (point, 4)` quand le chunk est chargé et le point non atteint, et rien
du tout quand il ne l'est pas — le `||` java étant court-circuitant, `walkToSafePos`
n'est même pas appelée dans ce cas.

### (i) `Hit::threat` annonçait `-5` pour un chemin raté — `AttackMoveAI.java:89`

```java
user.getThreatTable().addThreat(target, -1);
```

La doc de `Hit` (et un commentaire de test) disaient `-5`. Le `-5` n'existe nulle
part ; le `5` du voisinage est le **seuil** `nextTarget.getThreat() < 5` (`:90`) et
la **récompense** `addThreat(user, 5)` d'un chevalier qui taunt
(`MeleeCombatAI.java:239`). Corrigé en `-1`, avec la ligne.

### (j) les deux distances du portail étaient mises au carré deux fois — `EntityAIInteractToggleAble.java:49`, `:54`

```java
private static final double MIN_DISTANCE = 4D;
private static final double MAX_DISTANCE = 5D;
...
if (this.entity.distanceToSqr(x, y, z) > MAX_DISTANCE)   // :427
```

Java compare une distance **déjà au carré** à `5` et à `4` : le rayon réel est
`sqrt(5)` ≈ 2,24 blocs. Le port stockait `25` et `16` et les comparait à la même
distance au carré — soit 5 blocs. **Un citoyen ouvrait donc les portes jusqu'à
5 blocs au lieu de 2,24.** Corrigé en `5` et `4`, doc et test à jour.

### (k) les citations d'`EntityAIFloat` étaient hors du fichier

`EntityAIFloat.java` fait **78 lignes** et n'a qu'un `tick()`. Le dossier citait
`:81-117`, `:85-88`, `:89-104`, `:99`, `:102`, `:106-116` : aucun n'existe. Les
valeurs, elles, étaient bonnes (300 = `20 * 15`, 5 = `FOLLOW_RANGE * 5`). Corrigé en
`:40-76`, `:44-47`, `:48-63`, `:58`, `:61`, `:65-75`. C'est la seule famille de
citations fausses que le script du §6 a pu détecter automatiquement.

### (l) divers

- `CombatFacts::entities` documentait « la première entité qui passe tout » pour
  `nearest_valid` : faux aussi longtemps que la valeur existait, remplacé au (b).
- `DEFAULT_SPEED` valait `60` pour un Java de `0.6D` (`Constants.java:63`). Constante
  lue nulle part (`idle.rs` ne fait que la mentionner), donc aucun effet — passée en
  `TunedF` à `0.6`.
- `threat/MANQUANT.md` affirmait qu'un garde qui traverse un chunk déchargé
  « oublie qui l'a frappé — Java, non ». **Faux** : la table n'est jamais
  sérialisée (voir §6 bis).

### (m) `resetTarget` ne parquait pas l'entrée refusée — `TargetAI.java:126`

```java
public void resetTarget() {
    if (target == null) { return; }               // :111-114
    ...
    user.getThreatTable().markInvalidTarget();    // :126
    target = null;
}
```

`checkForTarget` appelle `resetTarget()` quand l'entrée de la table n'est pas une
cible acceptable (`:78-82`), et `move` l'appelle en abandonnant une poursuite
(`AttackMoveAI.java:75`, `:92`). `markInvalidTarget` met l'entrée à `-1` et
l'envoie en queue de table (`ThreatTable.java:249-255`), donc la cible suivante est
considérée. Le port ne produisait rien : l'entrée refusée restait en tête avec sa
menace intacte et était re-choisie tous les cinq ticks — **un garde figé sur un
raider qu'il ne peut pas atteindre**, sans jamais passer à un autre.

Corrigé : `Scene::marks_invalid` (l'appelant possède la table et appelle
`threat::mark_invalid_target`), posé par `reset_target` **seulement si l'IA tenait
une cible** — Java sort avant la ligne `:126` quand `target == null`, et une entrée
jamais adoptée doit donc simplement être relue. Test
`an_unusable_target_is_parked_in_the_table_but_only_if_it_was_held`.

Trouvé en re-dérivant `resetTarget` après le test rouge du §7, pas par le test : il
n'y avait aucun test sur ce chemin.

---

## 4. Divergences gardées, et pourquoi

| Divergence | Où | Pourquoi elle reste |
| --- | --- | --- |
| `add_to` sature au lieu de déborder en `i32` | `threat.rs:694` | Java laisse `Math.max(0, threat + amount)` déborder ; un dépassement enterrerait un raider pour de bon. Signalé dans le code et dans `MANQUANT.md`. |
| `ThreatTable::purge` n'existe pas en Java | `threat.rs:623` | Java ne retire que l'entrée **courante** et seulement quand on la lit (`:183`) : un cadavre en deuxième position y reste à vie. La purge est demandée par le brief, elle est donc présente **et** étiquetée port-only. |
| Refus nommés là où Java renvoie `null`, ne fait rien ou lève | `threat.rs:284-355` | `getTarget` → `null` (`:154`), `resetCurrentTargetThreat` → `IndexOutOfBoundsException` sur table vide (`:222`), `markInvalidTarget` → retour silencieux. Un `Result<_, Refusal>` est plus strict, jamais plus permissif. **Conséquence pour l'appelant** : `NotPositive` et `AlreadyInvalid` sont des non-événements, pas des erreurs. |
| `target == user` répond « même bloc » | `combat.rs:187-195` | Il n'y a pas d'identité d'entité dans `CombatFacts`. Exact pour tout mob qui ne partage pas le bloc du garde ; faux dans ce seul cas. Le corriger demande un `EntityId` dans tout le chemin de faits. |
| L'inaccuracy du druide est plafonnée à 99 | `combat.rs` `druid_inaccuracy` | Java fait `99f / level` : à `level = 0` cela donne `+Infinity` et la potion part n'importe où. Reproduire `Infinity` n'a pas de sens. |
| `move` garde `lastSeen` dans sa mémoire au lieu de l'écrire dans l'entrée | `combat.rs:338-352` | Java fait `nextTarget.setLastSeen(gameTime)` sur l'entrée de la table (`:71`), qui est partagée. Le port ne peut pas écrire dans la table depuis `combat` : **l'appelant doit recopier `Memory::last_seen` dans l'entrée**, sinon la péremption de 2 min court pendant que le garde regarde sa cible. |
| `patrolMine` ne réécrit pas le réglage du hut | `guard.rs:419` | Java bascule la *setting* du bâtiment sur `PATROL` quand la mine n'a plus de niveau (`:575`, `:580`). Un fait de scène ne peut pas décider d'une écriture de configuration : c'est à l'appelant, et c'est dit. |
| `patrol` manuel ne modélise pas l'échec de `walkToRandomPos` | `guard.rs:386-400` | Java sort de la méthode si la marche aléatoire n'a pas démarré (`:517-520`). Le port n'a pas ce fait ; la conséquence est qu'il peut tirer un point de patrouille là où Java s'abstient — un tick de retard, sans effet durable. |

---

## 5. Prémisses du brief qui sont fausses

Vérifiées fichier par fichier dans `minecolonies-src/src/main/java/com/minecolonies/` :

1. **`core/entity/ai/guard/` n'existe pas.** Les gardes sont dans
   `core/entity/ai/workers/guard/` (`AbstractEntityAIGuard`, `AbstractEntityAIFight`,
   `MeleeCombatAI`, `RangeCombatAI`, `DruidCombatAI`, `CavalryCombatAI`,
   `EntityAIMelee`, `EntityAIRange`, `EntityAIDruid`, `EntityAICavalry`,
   `training/…`).
2. **`core/entity/ai/threat/` n'existe pas.** La table est dans
   `api/entity/ai/combat/threat/` (`ThreatTable`, `ThreatTableEntry`,
   `IThreatTableEntity`).
3. **`EntityAICombat`, `EntityAIArcher`, `EntityAIKnight`, `EntityAIMelee` ne sont
   pas dans `core/entity/ai/combat/`.** Ce dossier ne contient que trois fichiers :
   `AttackMoveAI.java`, `CombatAIStates` (qui est dans `api/`), `CombatUtils.java`,
   `TargetAI.java`. Les classes nommées sont `MeleeCombatAI` / `RangeCombatAI` /
   `DruidCombatAI` / `CavalryCombatAI` et vivent sous `workers/guard/`.
4. **`ArcherGuardEntity…` n'existe pas** sous ce nom : l'archer est `RangeCombatAI`
   + `EntityAIRange` + `JobRanger`/`JobMarksman`.
5. **Il n'y a pas d'`EntityAI` de raid dans `core/entity/ai/`.** Le raider est dans
   `core/entity/mobs/aitasks/` (`RaiderMeleeAI`, `RaiderRangedAI`, `RaiderWalkAI`,
   `CampWalkAI`, `EntityAIBreakDoor`) et hérite des **mêmes** `TargetAI` /
   `AttackMoveAI` que le garde. La « différence entre l'IA du garde et celle du
   raider » n'est donc pas deux IA : c'est **trois crochets** sur la même IA (§2,
   ligne 44, et le tableau dans l'en-tête de `combat.rs`).
6. Rien de tout cela n'est dans `entity_ai` : `src/entity_mobs` ne porte aujourd'hui
   que `constants.rs`, `stats.rs` et `GAP_RAIDS.md`. Je ne l'ai pas écrit (hors
   périmètre, un autre agent le tient) ; j'ai documenté les trois crochets pour que
   ce travail n'ait pas à être re-dérivé.

---

## 6. Vérification scriptée des citations

Deux scripts, sur `src/entity_ai` (13 000 lignes). Ils vivaient dans
`/tmp/audit-ai/` — **hors dépôt, rien à livrer** : chacun fait une quarantaine de
lignes et se ré-écrit avec les deux motifs `Fichier.java:ligne` et `Tuned::new(`.

**`check_refs.py`** — toute occurrence de `Fichier.java:ligne` ou `:a-b`, dans le
dossier **tel qu'il est livré, ce rapport inclus** :

| Mesure | Avant cette passe | Après |
| --- | --- | --- |
| références trouvées | 642 | 760 |
| fichier Java introuvable | 2 | 4 |
| ligne au-delà de la fin du fichier | **5** | **0** |
| ligne vide / accolade seule | 0 | 0 |
| nom de fichier ambigu (homonyme) | 6 | 7 |
| valides (fichier existe **et** ligne existe) | 635 | 756 |

Les 642 → 760 viennent de trois choses : mes corrections ajoutent leurs preuves
(`AbstractEntityAIBasic.java:830-843`, `RaiderMeleeAI.java:80-96`…), ce rapport cite
ses sources, et les citations fausses ont été remplacées, pas retirées. Sur les 670 références du
**code seul** (`*.rs` et les deux `MANQUANT.md`), mesurées après la dernière
correction : 668 valides et 2 placeholders.

- Les **4 « introuvables »** ne sont pas des citations : c'est deux fois le même
  couple `fichier.java:148` / `fichier.java:48-80`, écrit dans la doc du helper de
  test `goals.rs:1633` pour expliquer le **format** accepté, et recopié ici. Le
  compteur les compte, le jugement les écarte.
- Les **7 ambigus** sont tous `Constants.java` : deux fichiers portent ce nom
  (`api/util/constant/` et `core/client/gui/questlog/`). Vérifiés à la main, les sept
  visent bien `api/util/constant/Constants.java` (`HALF_ROTATION:57`,
  `DEFAULT_SPEED:63`, `GLOW_EFFECT_DURATION:168`, `TICKS_SECOND:21`).
- Les **5 fausses** de l'état initial étaient toutes `EntityAIFloat.java`
  (fichier de 78 lignes, cité jusqu'à `:116`) → corrigées (k).

**`constants.py`** — les **156** constantes typées (`Tuned::new(v, "f:l")` /
`TunedF::new`), valeur confrontée au texte de la ligne Java :

- 156/156 nomment un fichier et une ligne qui existent ;
- **153** portent la valeur du Java (aux conversions près, explicites : `40*40` →
  1600, `20*15` → 300, `30*20` → 600, `90000` littéral, `2.25` littéral) ;
- **3 étaient fausses** et sont corrigées : `TOGGLE_MAX_DISTANCE` 25 → 5,
  `TOGGLE_MIN_DISTANCE` 16 → 4, `DEFAULT_SPEED` 60 → 0.6.

Ce que le script ne sait **pas** faire, et que la lecture a rattrapé : une ligne qui
existe mais qui dit autre chose. Le cas type est `AttackMoveAI.java:89` cité pour
`-5` alors que la ligne écrit `-1` (corrigé, (i)). Ces erreurs-là sont comptées à la
main : **2** dans cette passe (`-5`, et le `nearest_valid` « première entité »).

### 6 bis. Ce qui est sauvegardé : rien

La consigne demande de vérifier ce qui survit à une sauvegarde. Réponse, mesurée :

- `ThreatTable` (280 lignes) et `ThreatTableEntry` (96) **n'ont aucune méthode de
  sérialisation** — ni `serializeNBT`, ni `deserializeNBT`, ni `save`/`load` ;
- `grep threatTable` sur les 2 106 fichiers Java ne rend que 19 occurrences, toutes
  dans `hurt`, `getThreatTable()`, `callForHelp` et les IA de combat : **aucune dans
  `readAdditionalSaveData`/`addAdditionalSaveData`** ;
- `TargetAI.target`, `AttackMoveAI.targetPath`, `nextAttackTime` et `pathAttempts`
  sont des champs d'objet, non sauvegardés non plus ;
- seul le porteur est sauvegardé (`EntityCitizen`), pas sa table.

Donc : une entité rechargée repart avec une table vide, **en Java comme dans le
port**. La phrase de `threat/MANQUANT.md` qui promettait l'inverse est corrigée. Le
seul écart restant est le *moment* de la perte (déchargement de chunk côté Java,
changement de propriétaire côté port), pas le fait qu'elle ait lieu.

---

## 7. Tests touchés

Aucun test n'a été réécrit pour faire passer une implémentation ; quatre l'ont été
parce que leur attente contredisait le Java, et la ligne est citée dans chacun :

| Test | Ce qui était faux | Ligne Java |
| --- | --- | --- |
| `a_swing_happens_only_when_the_timer_is_up_and_the_target_is_in_reach` | attendait un coup à `nextAttackTime == gameTime` | `AttackMoveAI.java:140` |
| `a_dead_target_is_dropped_and_a_new_one_is_looked_for` | décor impossible : cible tenue morte **et** entrée de table vivante sur la même position ; l'implémentation rendait `true` à juste titre | `TargetAI.java:56-77`, `ThreatTable.java:183-187` |
| `one_sleeping_comrade_aborts_the_whole_search` | utilisait `nearest_valid` (un seul candidat) | `TargetAI.java:150-166` |
| `an_automatic_patrol_reaches_its_point_and_delays_ten_ticks` | n'exigeait pas l'absence de marche sur chunk déchargé | `:535` |
| `a_guard_wakes_a_comrade_…` (`wake_up_guard`) | attendait une distance d'arrêt de 1 | `AbstractEntityAIBasic.java:840-843` |
| `the_avoid_constants_keep_their_lines` | verrouillait `TOGGLE_MAX_DISTANCE == 25`, la valeur fausse | `EntityAIInteractToggleAble.java:54` |

Tests ajoutés, tous dérivés du Java :

- `a_target_that_only_left_the_table_is_not_a_corpse` (`:56`) ;
- `an_unusable_target_is_parked_in_the_table_but_only_if_it_was_held` (`:78-82`, `:111-114`, `:126`) ;
- `the_search_reports_every_valid_entity_and_picks_none`, `the_search_finds_nothing_when_nothing_passed_the_tests` (`:150-169`) ;
- `the_ranger_truncates_the_skill_and_the_height_where_java_does` (`RangeCombatAI.java:233-249`, `DruidCombatAI.java:187-196`) ;
- `the_whole_hut_is_told_and_only_the_free_citizens_listen` (`CombatUtils.java:108-111`) ;
- `a_loaded_patrol_point_is_walked_to_with_the_default_four_block_stop` (`:535`).

---

## 8. Ce que je n'ai pas pu vérifier

1. **Rien n'est compilé.** Les 13 corrections tiennent sur la lecture ; la preuve
   d'existence est à la charge de l'orchestrateur. Les endroits les plus exposés :
   le passage de `nearest_valid` (`Option<Pos>`) à `valid_seen` (`Vec<Pos>`), deux
   champs ajoutés aux `Scene` (`notify`, `cleared_threat_target`, `target_alive`), et
   `TOGGLE_MAX_DISTANCE` resté `Tuned` (donc l'`i32` de `tests.rs` compile toujours).
2. **Le type exact de `BlockPos.distManhattan`.** Les classes Minecraft ne sont pas
   dans l'arbre des sources. Je déduis qu'il rentre dans `addThreat(int)`
   (`ThreatTable.java:86`) — donc `int`, division entière — mais je ne peux pas lire
   la déclaration.
3. **`canBeSeenAsEnemy()`.** Java compose `!isInvulnerable() && !isSpectator() &&
   isAlive()`. Le port reçoit `Seen::seen_as_enemy` déjà composé ; j'ai vérifié les
   signatures SDK (`living_alive`, `entity_spectator`,
   `entity_permanently_invulnerable`) mais pas leur sémantique en jeu.
4. **L'ordre de `getEntitiesOfClass`.** `valid_seen` suppose que l'appelant rend les
   entités dans l'ordre du serveur. Java utilise cet ordre pour décider *qui* reçoit
   la menace en premier et *quand* `skipSearch` coupe la boucle (`:157`). Je n'ai
   aucun moyen de garantir que l'appelant observe le même ordre.
5. **`walkToUnSafePos` / `walkToSafePos`** : j'ai lu les surcharges
   (`AbstractEntityAIBasic.java:830-853`) et la distance par défaut 4, mais la
   sémantique du booléen « safe » et le comportement en cas d'échec ne sont pas
   modélisés par le port — je ne les ai donc pas audités.
6. **L'IA du raider n'est pas portée** (§2 ligne 44) : je n'ai rien pu comparer au
   Rust, seulement documenter les trois crochets et le partage de menace à ±10
   blocs (`AbstractEntityMinecoloniesMonster.java:295-305`).
7. **`distManhattan` versus distance d'entité.** Le don de distance utilise la
   position **de bloc** du porteur (`:86`), la marge de bascule utilise
   `distanceToSqr(owner)` donc l'origine de l'entité (`:163`). Le port demande les
   deux à l'appelant dans des champs différents ; si l'appelant se trompe et réutilise
   la même position, tout reste cohérent en apparence et faux au seuil. Signalé dans
   la doc de `Seen::distance_sqr`.
8. **`Minecolonies.getConfig().getServer().guardDamageMultiplier`** et les effets de
   recherche (`MELEE_DAMAGE`, `GUARD_CRIT`, `RETREAT`, `SLEEP_LESS`, `KNIGHT_TAUNT`)
   sont des **paramètres** dans le port (`Research`), pas des lectures : je n'ai pas
   vérifié que l'appelant les remplit avec les bonnes valeurs de recherche.

---

## Annexe — la passe 1, inchangée

58 lignes, `eat` (9), `sleep` (4), `sick` (6), `mourn` (3), `idle` (7), `avoid` (5),
`combat` (8), `guard` (9), `training` (3), `cavalry` (1), `visitor` (2), plus les
formules. Les corrections (a) → (m) de cette passe couvrent des règles **différentes** :
aucune ligne de l'annexe n'a été rouverte, sauf `guard` (lignes 44-51 de la passe 1)
dont j'ai re-dérivé `shouldSleep`, `sleep`, `shouldFlee`, `regen`, `decide`, `patrol`,
`wakeUpGuard` et `getPersecutionDistance` ici (§2, lignes 28-37) — les verdicts de la
passe 1 tiennent, sauf sur `sleep` et `wakeUpGuard` qui étaient marqués fidèles et ne
l'étaient pas (corrections (f) et (g)).

Les avertissements de la passe 1 restent valables : la majorité des « divergences »
qu'elle a corrigées étaient des **inversions de condition** (`findBed`,
`canUse`, la porte du tick du portail), un type de faute qui revient — le
`nextAttackTime >= gameTime` du (c) en est un de plus.
