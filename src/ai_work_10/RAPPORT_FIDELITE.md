# Relecture de fidélité de `src/ai_work_10` contre le Java

Périmètre : `rabbit.rs`, `shepherd.rs`, `stablemaster.rs`, `facts.rs`, `state.rs`, `mod.rs`,
`tests.rs`. Aucun autre dossier n'a été modifié ; `lib.rs` déclare déjà `pub mod ai_work_10`.

## 0. Prémisse fausse de la mission, et deux changements de structure

1. **Le chemin des sources Java est faux.** `core/entity/ai/workers/crafting/` ne contient
   que la chaîne des métiers d'artisanat (`EntityAIWorkSmelter`, `EntityAIWorkBaker`, …).
   Les trois éleveurs sont sous **`core/entity/ai/workers/production/herders/`**, trouvés
   par `ls` : `EntityAIWorkRabbitHerder.java` (69 l.), `EntityAIWorkShepherd.java` (188 l.),
   `EntityAIWorkStablemaster.java` (757 l.), et le parent `AbstractEntityAIHerder.java`
   (874 l.). C'est ce chemin que le Rust cite déjà, et il est juste.
2. **Aucune énumération partagée n'a été modifiée** — pas de variant ajouté à
   `HerdState`, `HerdChoice`, `Hand`, `HerdAct` ou `TradeRefusal` : aucun `match` exhaustif
   d'un autre module n'est cassé.
3. **Deux changements de structure, tous deux internes à `ai_work_10`** :
   `PenFacts` gagne un champ `nearby_horses` (correction **C2**), `StableFacts` perd le
   champ `holds_leash` (correction **C5**). Aucun autre module ne construit ces deux types
   (`grep` sur `src/` : `PenFacts` et `StableFacts` n'apparaissent que dans ce dossier), et
   tous les littéraux des tests passent par `..Default::default()`.

## 1. Méthode

Pour chaque règle : j'ai ouvert la ligne `fichier.java:ligne` citée dans le Rust, puis le
Java **à cette ligne**, re-dérivé la règle (borne, ordre, constante, cas vide) sans regarder
le Rust, puis comparé. Aucune référence n'a été recopiée d'un commentaire sans ouverture du
fichier ; les citations fausses trouvées sont corrigées et listées (§4, C6-C8).

Les fichiers Java ouverts en entier : `EntityAIWorkRabbitHerder.java`,
`EntityAIWorkShepherd.java`, `EntityAIWorkStablemaster.java`, `AbstractEntityAIHerder.java`,
`BuildingRabbitHutch.java`, `BuildingStable.java`, extraits lus et vérifiés de
`AIWorkerState.java`, `AITarget.java`, `AbstractAISkeleton.java`, `BasicStateMachine.java`,
`TickRateStateMachine.java`, `EntityNavigationUtils.java`, `EntityUtils.java`,
`BlockPosUtil.java`, `AbstractEntityAIBasic.java`, `AbstractEntityAIInteract.java`,
`CavalryHorseEntity.java`.

Comparaisons inter-lots : `crate::ai_work_09::herder` (le parent, déjà porté) et
`ai_work_06` / `ai_work_07` (qui avaient déjà tranché la portée de `walkToBuilding` —
c'est leur lecture qui a fait tomber C1).

**Je n'ai lancé aucune compilation**, conformément à la consigne : le travail est prêt à
compiler, mais il n'a pas été compilé.

## 2. Tableau de fidélité

### 2.1 Constantes

| # | Rust (fichier:ligne) | Java (fichier:ligne) | Verdict |
|---|---|---|---|
| 1 | `facts.rs:32` `WALK_TO_ANIMAL_RANGE = 2` | `AbstractEntityAIHerder.java:626` `walkToPos(…, 2, true)` | fidèle |
| 2 | `facts.rs:37` `SAFE_POS_RANGE = 4` | `AbstractEntityAIBasic.java:830-833` `walkToPos(worker, pos, 4, true)` | fidèle |
| 3 | `facts.rs:40` `WALK_TO_ITEM_RANGE = 1` | `AbstractEntityAIHerder.java:579` `walkWithProxy(pos, 1)` | fidèle (constante jamais consommée : `pickupItems` est chez `ai_work_09`) |
| 4 | `facts.rs:63-73` `at_hut` → `WOKR_IN_BUILDING_DIST` (7), test strict | `AbstractEntityAIBasic.java:757-766` → `EntityNavigationUtils.java:115-124` → `BUILDING_REACH_DIST` = 4 (`:20`), test `<=` (`:168`) | **divergent-corrigé (C1)** |
| 5 | `rabbit.rs` `SKILL_TO_CHANCE_DIVISOR = 5` | `EntityAIWorkRabbitHerder.java:61` `/ 5` | fidèle |
| 6 | `rabbit.rs:57-60` `hit_bound` | `:61` `nextInt(1 + (100 - primary) / 5)` | fidèle |
| 7 | `shepherd.rs:56` `HUNDRED_PERCENT_CHANCE = 100` | `EntityAIWorkShepherd.java:39` | fidèle |
| 8 | `shepherd.rs:200` `DYE_COLOURS = 16` | `:182` `DyeColor.values().length` | fidèle |
| 9 | `stablemaster.rs:77-94` les 7 constantes (`.25`, `.40`, `.15`, `4.0f`, `100`, `50`, `20`, `.20`, `3`) | `:66`, `:67`, `:68`, `:70`, `:72`, `:75`, `:82`, `:523`, `:524` | fidèle |
| 10 | `stablemaster.rs:97-100` `mount_limit` | `:199`, `:270` `Math.max(0, level * 2)` | fidèle **par valeur**, source indirecte (voir §3.3) |
| 11 | `stablemaster.rs:104` `COMBAT_READINESS_THRESHOLD = .66` | `CavalryHorseEntity.java:107`, `:974` | fidèle |
| 12 | `stablemaster.rs:108` `LEASH_RESTRICT_RANGE = 3` | `:594`, `:691` `restrictTo(pos, 3)` | fidèle (constante jamais consommée, l'effet est un `HerdAct`) |
| 13 | `stablemaster.rs:112-114` `STACKLIST_REQUEST_COUNT/MIN = 8/4` | `:508` `new StackList(…, 8, 4, 0)` | fidèle (jamais consommées) |
| 14 | `stablemaster.rs:117` `ROUNDUP_RADIUS = 30.0` | `:737` `radius = 30.0D` | fidèle (la javadoc `:726` dit 20 : le code gagne) |
| 15 | `stablemaster.rs:121-128` `*_cooldown_ticks` = 4 000 / 8 000 | `:75`/`:72` × `AbstractEntityAIHerder.java:143` (`DECIDING_DELAY = 80`, `:82`) | fidèle |
| 16 | `stablemaster.rs:136-138` `combat_recovery` | `:486` `BASE * (primary / RECOVERY_SKILL_PAR)` | fidèle |
| 17 | `herder::DECIDING_DELAY` (importé) = 80, `XP_PER_ACTION` = .5, `BUTCHERING_ATTACK_DAMAGE` = 5, `ANIMAL_MULTIPLIER` = 2, `ONE_HUNDRED_PERCENT` = 100 | `AbstractEntityAIHerder.java:82`, `:103`, `:71`, `:56` ; `Constants.java:50` | fidèle |

### 2.2 Lapinier

| # | Rust | Java | Verdict |
|---|---|---|---|
| 18 | `mod.rs:439` aucune cible enregistrée | `EntityAIWorkRabbitHerder.java:32-35` `super(job)` seul | fidèle |
| 19 | `rabbit.rs:100-108` `decide_what_to_do` = réponse du parent | `:20-69` ne surcharge pas | fidèle |
| 20 | `rabbit.rs:67-69` `hit_lands(draw) = draw < bound && draw <= 1` | `:61` `nextInt(bound) <= 1` | fidèle |
| 21 | `rabbit.rs` ordre : main vide testée **avant** l'arrivée | `:57` `!walkingToAnimal(animal) && !isEmpty(mainHand)` | **divergent-corrigé (C3)** |
| 22 | `rabbit.rs` écrivait `memory.hand = Axe` sur un coup réussi | `:59-66` : `swing`, `hurt`, `damageItemInHand` — **aucune** écriture de main | **divergent-corrigé (C4)** |
| 23 | `rabbit.rs:80-92` `render_meta` | `:37-46` | fidèle (carotte ajoutée même au repos : `:41-44` est après le ternaire) |
| 24 | `rabbit.rs:73-75` `attack_damage = 5.0` | `AbstractEntityAIHerder.java:71`, `:848-851`, pas de surcharge | fidèle |
| 25 | `rabbit.rs:152-158` `after_hit` | `:379-389` | fidèle |
| 26 | `rabbit.rs:163` `EXPECTED_BUILDING` = `BuildingRabbitHutch.java:16` | `:16`, `canEat` `:47-55`, `keepX` `:37` | fidèle |

### 2.3 Berger

| # | Rust | Java | Verdict |
|---|---|---|---|
| 27 | `mod.rs:440-445` une cible à `TICKS_SECOND` (20) | `:49-52` `new AITarget(SHEPHERD_SHEAR, this::shearSheep, TICKS_SECOND)` ; `Constants.java:21` = 20 | fidèle |
| 28 | `shepherd.rs:87-105` ordre : base → brebis → test → vidage | `:73-87` | fidèle |
| 29 | `shepherd.rs:98-100` ne vide pas la main en partant tondre | `:81` est un `return`, `:84` après | fidèle |
| 30 | `shepherd.rs:113-118` pas de brebis → `DECIDE` | `:115-118` | fidèle |
| 31 | `shepherd.rs:120-125` pas de cisaille → `PREPARING` | `:120-123` | fidèle |
| 32 | `shepherd.rs:131-133` pas arrivé → reste | `:127-130` | fidèle |
| 33 | `shepherd.rs:171-175` `fortune_scaled` (troncature) | `:132-133` `int *= double` | fidèle |
| 34 | `shepherd.rs:161-163` `wool_qty = 1 + min(draw, fortune)` | `:141` `1 + nextInt(enchantmentLevel + 1)` | fidèle |
| 35 | `shepherd.rs:187-198` teinture : `draw <= niveau` | `:178-180` `rand <= chanceToDye`, `chanceToDye = getBuildingLevel()` `:177` | fidèle |
| 36 | `shepherd.rs:76-79` dégâts `max(1.0, secondary / 10.0)` | `:90-93` | fidèle |
| 37 | `shepherd.rs:70-72` `needs_shears` | `:56-64` | fidèle |
| 38 | absence de `chanceToButcher` propre au berger | `EntityAIWorkShepherd` ne surcharge pas → `AbstractEntityAIHerder.java:673-696` (chez `ai_work_09`) | fidele (délégation assumée) |
| 39 | `HerdAct::Sheared` ne porte pas la couleur de la laine | `:145` `ITEM_BY_DYE.get(sheep.getColor())`, lu **avant** la teinture `:151` | partiel, documenté (C9, pas de changement d'enum) |

### 2.4 Palefrenier

| # | Rust | Java | Verdict |
|---|---|---|---|
| 40 | `mod.rs:446-465` trois cibles à 10 ticks | `:101-105` | fidèle |
| 41 | `stablemaster.rs:185-220` ordre : base → 2 décréments → 3 tirages | `:232-262` | fidèle |
| 42 | `facts.rs` `HerdMemory::default` 50 / 100 | `:73`, `:76` | fidèle |
| 43 | `stablemaster.rs:257-315` ordre : marche → conversion → limite → candidat | `:268-339` | fidèle |
| 44 | `stablemaster.rs:322-335` premier candidat | `:306-335` | fidèle |
| 45 | `stablemaster.rs:338-411` ordre : marche → cavalier → bonus santé → entretien → module → choix | `:346-422` | fidèle |
| 46 | `stablemaster.rs:418-430` `mount_to_ready` (3 conditions) | `:406-418` | fidèle |
| 47 | `stablemaster.rs:437-500` `ready_mount` : inventaire → hutte → requête | `:429-514` | fidèle (dont l'absence de vérification d'arrivée, `:442`) |
| 48 | `stablemaster.rs:503-511` `readied` (armure ↔ récupération) | `:480-498`, `CavalryHorseEntity.java:957-961`, `:970-975` | fidèle |
| 49 | `stablemaster.rs:519-526` `feed_horse` / `heal_amount` | `:519-546` | fidèle |
| 50 | `stablemaster.rs:529-624` `gather_mounts` (6 sorties) | `:563-643` | fidèle |
| 51 | `stablemaster.rs:628-646` `attach_horse` | `:670-694` | fidèle (le `dropLeash(true, true)` de `:680-683` n'est pas modélisé, sans effet sur l'état) |
| 52 | `stablemaster.rs:650-667` `detach_horse` | `:703-723` | fidèle |
| 53 | `stablemaster.rs` `find_nearby_unstabled_horses` lisait `PenFacts::animals` | `:746-747` `getEntitiesOfClass(AbstractHorse.class, searchBox, …)` — 30 blocs autour de la hutte, hors `searchForAnimals` | **divergent-corrigé (C2)** |
| 54 | idem, distance | `:754` `distanceToSqr(cx, cy, cz) <= r2` | fidèle après clarification des demi-blocs (C10) |
| 55 | `stablemaster.rs:168-182` `can_breed_children` | `:189-209` | fidèle |
| 56 | `stablemaster.rs:168-170` `chance_to_butcher = 0` | `:220-225` | fidèle |
| 57 | `stablemaster.rs:147-164` `leathers_to_ready` | dérivée de `:486` + `CavalryHorseEntity.java:107`, `:752`, `:970-975` | fidèle (helper de port, pas une règle Java) |
| 58 | — | `:120-136` `tick()` : rend la laisse hors de `HERDER_GATHER_MOUNTS` | **absent**, documenté (C5) |
| 59 | `facts.rs` `StableFacts::holds_leash` annonçait cette règle | `:129-134` lit `horseToRetrieve.getLeashHolder()` | **divergent-corrigé (C5)** : le champ ne servait à rien |

### 2.5 Machine à états, table et couture

| # | Rust | Java | Verdict |
|---|---|---|---|
| 60 | `mod.rs:396-403` `DECIDE` à `DECIDING_DELAY` | `AbstractEntityAIHerder.java:143` + dispatch virtuel vers `:73-87` / `:232-262` | fidèle |
| 61 | `state.rs:202-257` `HerdChoice` = 5 sorties | `AbstractEntityAIHerder.java:232`, `:236`, `:240`, `:244`, `:248` | fidèle |
| 62 | `state.rs:143-159` `okay_to_eat` des 8 états | `AIWorkerState.java:357/362/367/372/381/386/391/414` | fidèle |
| 63 | `state.rs:104-135` `java_declaration` | `AIWorkerState.java:15…63`, `:310`, `:141`, `:423`, `:428`, `:433` | fidèle |
| 64 | `mod.rs:477-490` `TRAVERSED` (7 états) | `:248`, `:122`/`:585`, `:483`, `:232`-`:244` | fidèle ; citations du commentaire corrigées (C6) |
| 65 | `mod.rs:494-511` `resume_rule` (7 noms) | `:140-147` : ces états appartiennent au parent, aucune règle ici | fidèle comme **fil de reprise**, pas comme règle Java (§3.1) |
| 66 | `mod.rs:372-378` forme `AITarget(state, action, tickRate)` | `AITarget.java:67-70` | citation corrigée (C7) |
| 67 | `mod.rs:327-329` `reset` | `AbstractAISkeleton.java:134-138` → `BasicStateMachine.java:274-278` | citation corrigée (C7) |
| 68 | `mod.rs:341` `machine.tick` | `TickRateStateMachine.java:72-106` | citation corrigée (C7) |
| 69 | `mod.rs:255` `faulted` | `BasicStateMachine.java:220-230` (état piège → `reset()`) | fidèle |
| 70 | `state.rs:322-386` `TradeRefusal` (26) | chaque variante cite sa branche | fidèle pour 23 ; 3 jamais produites (§3.4) |
| 71 | `facts.rs` `arrived` (`<=`) | `EntityNavigationUtils.java:168-171` | fidèle ; citation resserrée (C8) |

## 3. Corrections appliquées (avant / après)

### C1 — `at_hut` : la portée de `walkToBuilding` est 4, pas 7, et le test est inclusif

Java : `AbstractEntityAIBasic.java:757-766` appelle
`EntityNavigationUtils.walkToBuilding` (`:115-124`), qui passe **`BUILDING_REACH_DIST`**
(`:20`, valeur 4) à `walkToPosInBuilding` (`:123`) ; l'arrivée y est
`BlockPosUtil.dist(pos, cible) <= reach` (`:168`). Les **sept** de
`WOKR_IN_BUILDING_DIST` (`:25`) sont la portée d'un *poste de travail*
(`walkToWorkPos`, `AbstractEntityAIBasic.java:791`, `:807`) — une autre règle.

```rust
// avant
pub fn at_hut(scene: &HerdScene) -> bool {
    scene.facts.worker.at.is_living_at_site(
        scene.facts.building.position,
        crate::ai::worker::WOKR_IN_BUILDING_DIST,   // 7, et strict (<)
    )
}
// après
pub const BUILDING_REACH_DIST: i32 = 4;
pub fn at_hut(scene: &HerdScene) -> bool {
    let reach = i64::from(BUILDING_REACH_DIST);
    scene.facts.worker.at.dist_sqr(scene.facts.building.position) <= reach * reach
}
```

Double défaut corrigé : la mauvaise constante **et** la stricte inégalité de
`isLivingAtSite` (`EntityUtils.java:301-305`, `<`), que le module signalait déjà pour
`arrived` mais laissait passer ici. `crate::ai_work_07` a fait la même correction
(`BUILDING_REACH_DIST = 4`) ; `crate::ai::worker` n'expose toujours que les sept.

Test corrigé (l'attente était fausse au regard de `:20` / `:168`) :
`the_hut_is_reached_within_the_building_range` attendait « vrai à 6 blocs » ; il attend
maintenant vrai à 4 (inclusif), faux à 5 et faux à 7.

### C2 — le ramassage lit la requête de trente blocs, pas l'enclos

Java (`:733-755`) : `worker.level().getEntitiesOfClass(AbstractHorse.class, searchBox, pred)`
— une **requête de niveau**, cube de 30 blocs autour de `building.getPosition()`, typée sur
`AbstractHorse`, sans filtre `module::isCompatible`. Le Rust lisait `PenFacts::animals`,
c'est-à-dire `searchForAnimals(module::isCompatible)`
(`AbstractEntityAIHerder.java:596-599` = `getEntitiesWithinBuilding`). Deux conséquences
mesurables :

* une brebis de l'enclos était un candidat au ramassage (Java ne peut pas : le type est
  dans la requête) ;
* une bête sortie du rayon du bâtiment n'était **jamais** candidate, alors que c'est
  exactement ce que `findNearbyUnstabledHorses` cherche (une bête qui erre dehors).

```rust
// avant : PenFacts { base_answer, animals, ground_items }
// après : PenFacts { base_answer, animals, nearby_horses, ground_items }
//         by_id() chaîne les deux listes (Java garde une référence d'entité, :78-80)
// stablemaster::find_nearby_unstabled_horses lit scene.pen.nearby_horses
```

Tests mis à jour (`nearby_horses` au lieu de `animals`) : `the_roundup_needs_its_cooldown_and_a_horse`,
`a_reserved_mount_outside_the_stable_is_still_rounded_up`,
`the_roundup_skips_riders_stabled_and_dead_horses_and_the_far_ones`,
`the_stablemaster_sequence_rounds_up_a_wandering_horse`. Test **ajouté** :
`the_roundup_reads_the_nearby_query_and_not_the_pen` (une brebis et une monture dans
l'enclos ne donnent aucun candidat ; la même monture dans `nearby_horses` en donne un, et
reste suivable par `by_id`).

### C3 — lapinier : l'ordre du `if` de `:57`

```java
if (animal != null && !walkingToAnimal(animal) && !ItemStackUtils.isEmpty(worker.getMainHandItem()))
```

`walkingToAnimal` **arme la marche** (`EntityNavigationUtils.walkToPos` → `nav.walkTo`) :
ce n'est pas un test pur. Le port testait la main d'abord, donc un lapinier sans outil et
pas encore arrivé refusait sur `NoWeaponInHand` au lieu de `NotAtAnimal`, et ne « marchait »
pas. Ordre remis à celui de Java (arrivée, puis main).

### C4 — lapinier : la main n'est pas écrite par `butcherAnimal`

`EntityAIWorkRabbitHerder.java:59-66` fait `swing`, `hurt`, `damageItemInHand` — **aucune**
de ces lignes ne change l'objet tenu ; la hache est en main depuis
`AbstractEntityAIHerder.java:344`. Le port écrivait `memory.hand = Hand::Axe` sur un coup
réussi **seulement**, ce qui rendait la main dépendante du tirage. Ligne supprimée, et
l'attente du test (`Hand::Axe` après un coup, `Hand::Empty` après un échec) corrigée : la
main ne bouge dans aucun des deux cas.

### C5 — `holds_leash` : un champ qui annonçait une règle non portée

`StableFacts::holds_leash` était documenté « `worker` porte un cavalier : `horseToRetrieve`
doit être relâché hors de `HERDER_GATHER_MOUNTS` (`:120-136`) » et n'était **lu nulle part**.
La règle existe bien (`EntityAIWorkStablemaster.tick()`, `:120-136`) mais ce n'est pas un
fait de hutte : elle lit `horseToRetrieve.getLeashHolder()` et compare au citoyen
(`:129-131`), ce que `PenAnimal::leash_holder` porte déjà. Le champ est supprimé et la
règle est déclarée **absente** (MANQUANT §7.11) : la mission interdit de porter du neuf, et
`HerdAi` n'a pas de point d'accroche `tick()`.

### C6 — `mod.rs` : le bloc de citations de `TRAVERSED` mélangeait deux classes

Il annonçait « `EntityAIWorkShepherd.java:122`, `:346` et `EntityAIWorkStablemaster.java:585`
rendent `PREPARING` ». `EntityAIWorkShepherd.java` fait **188 lignes** : `:346` n'existe pas,
et dans le Stablemaster `:346` est la signature de `readyMountForCombat`, pas un `PREPARING`.
Réécrit avec un préfixe par citation, et chaque ligne revérifiée : `:122` (berger) et `:585`
(écurie) rendent `PREPARING` ; `:276`, `:357`, `:595`, `:622`, `:627` rendent l'état courant ;
`:294`, `:394`, `:421`, `:575`, `:617`, `:637` rendent `DECIDE` ; `:483` rend `IDLE` ;
`:248` rend `START_WORKING`.

### C7 — trois citations de `crate::ai` qui ne pointaient pas sur la bonne ligne

| Rust | Avant | Après (vérifié) |
|---|---|---|
| `mod.rs` `add_target` | `AITarget.java:24-53` | `AITarget.java:67-70` (le constructeur `(state, action, tickRate)` ; `:24-53` sont les formes à prédicat) |
| `mod.rs` `reset` | `AbstractAISkeleton.resetAI (:145-152)` | `(:134-138)` → `BasicStateMachine.reset (:274-278)` |
| `mod.rs` `tick` | `TickRateStateMachine.java:95-150` | `TickRateStateMachine.java:72-106` |
| `tests.rs` `a_reset_…` | `AbstractAISkeleton (:145-152)`, `BasicStateMachine.reset (:373-380)` | `(:134-138)`, `(:274-278)` |

### C8 — `arrived` : citation resserrée

`EntityNavigationUtils.java:169-176` → `:168-171` : le test `dist(...) <= distToDesired`
est à la ligne **168**, `:169-171` est son corps. La règle elle-même était juste
(`<=`, comparée au carré).

### C9 — la couleur de la laine n'est pas portée par l'acte

Java construit les `qty` laines avec `ITEM_BY_DYE.get(sheep.getColor())` (`:145`) **avant**
de teindre (`:151`). `HerdAct::Sheared { id, wool, dyed }` ne porte pas cette couleur, et
`PenAnimal::dye` (documenté `:145`, `:150`) n'était lu nulle part. Je n'ajoute pas de champ à
`HerdAct` (ce serait porter du neuf) : le champ `dye` est désormais documenté pour ce qu'il
est, et l'appelant sait qu'il doit appliquer la laine **avant** la teinture, ou relire la
couleur sur la brebis.

### C10 — `find_nearby_unstabled_horses` : les demi-blocs s'annulent

La formule était `at + 0.5 - (centre + 0.5)`, commentée comme si le demi-bloc comptait :
il s'annule. Simplifiée en `at - centre`, et le commentaire dit maintenant l'écart réel avec
`distanceToSqr` (Java mesure depuis la position flottante de la bête, d'où moins d'un bloc
d'écart sur la borne des trente).

## 4. Ce que j'ai gardé, et pourquoi

* **L'ordre `shearSheep` : brebis → cisailles → main → marche → tuerie.** `:113-133`, dans
  cet ordre exact, y compris `equipTool` **avant** la marche (`:120`), parce que
  `equipTool` a l'effet de bord `checkForToolOrWeapon` (`AbstractEntityAIHerder.java:726-729`)
  qui pose la requête d'outil.
* **Le court-circuit de `decideWhatToDo` du palefrenier.** Les tirages `:238` et `:250` ne
  sont pas consommés quand le compte à rebours est positif, celui de `:244` l'est toujours ;
  `Draws` nomme les tirages par usage et chaque règle garde son `&&`. Fidèle au comportement,
  et c'est la seule façon de le tester.
* **`chanceToButcher` du palefrenier = 0** (`:220-225`) : les montures ne sont jamais
  abattues, quel que soit le troupeau. ⚠️ **Corrigé le 18/11 par `RAPPORT_AUDIT.md` (A2)** :
  la valeur était juste, mais aucune règle ne l'appelait — `decide_what_to_do` suivait la
  réponse de la table de base, qui peut valoir `Butcher`.
* **`readyMount` prend l'objet dans la hutte sans vérifier l'arrivée** (`:442` :
  `walkToBuilding()` rend une valeur que personne ne lit). Comportement de Java, pas un bug
  de portage ; il est verrouillé par un test.
* **`return DECIDE` sans remise à `null` de `horseToGetReady`** quand un cavalier monte
  pendant la marche (`:352-355`) : la bête choisie survit à ce chemin, contrairement aux
  deux autres sorties (`:372`, `:391`). C'est asymétrique et c'est Java.
* **`findNearbyUnstabledHorses` teste `horseToRetrieve` au lieu de `horse`** (`:753`) : le
  filtre de réservation ne mord jamais sur un *candidat*, et le port le reproduit plutôt que
  de « corriger » Java. ⚠️ **Corrigé le 18/11 par `RAPPORT_AUDIT.md` (A1)** : ce terme n'est
  pas un filtre par candidat mais une **porte constante** sur toute la requête — quand la
  bête suivie est une monture réservée, le prédicat est faux pour *toutes* les candidates et
  la liste revient vide. Le port ne l'avait pas reproduit du tout.
* **Le `!h.isBaby() && h.getPassengers().isEmpty()` du dressage** (`:324`) et son
  `instanceof AbstractHorse` (`:322`) : les trois conditions ensemble.
* **La borne du lapinier à l'habileté 100** (`nextInt(1)` rend toujours 0, donc la frappe
  touche toujours) et le `saturating_sub` au-dessus de 100 : Java lèverait
  `IllegalArgumentException`, le port garde la plus petite borne que `nextInt` accepte. Le
  commentaire le dit.
* **La couture avec `ai_work_09`** (`base_answer`) : je ne l'ai pas touchée. Elle est
  documentée et `ai_work_09` est le propriétaire unique de `AbstractEntityAIHerder`.

## 5. Points de méthode signalés, non corrigés (hors de ma portée)

### 5.1 La reprise des états traversés n'est pas une règle Java

`mod.rs` enregistre 7 transitions `état traversé → DECIDE` à cadence 1 (`:417-428`). Java
n'a rien de tel : `START_WORKING` (`AbstractEntityAIHerder.java:141`) marche vers la hutte
et rend `PREPARING` ou `getState()` ; `PREPARING` (`:142`) fait les requêtes et rend
`DECIDE` ; `IDLE` (`:140`) rend `START_WORKING` — **pas** `DECIDE`. Le fil de reprise n'est
donc fidèle qu'en tant que dispositif de couture à deux tables, et `handIdle` en particulier
ne correspond à aucune ligne. Ce n'est pas corrigeable ici : la seule correction fidèle
serait de faire tourner une seule machine (élargir `WorkState`/`WorkScene` d'`ai_work_09`),
ce qui est un travail d'orchestrateur, pas de relecture.

### 5.2 `crate::ai::worker` n'expose pas `BUILDING_REACH_DIST`

Trois modules (`ai_work_06`, `ai_work_07`, maintenant `ai_work_10`) définissent localement
`BUILDING_REACH_DIST = 4`, alors que `crate::ai::worker` n'expose que
`WOKR_IN_BUILDING_DIST = 7` et que la plupart des autres lots utilisent cette dernière pour
`walkToBuilding`. **Un seul endroit à corriger, hors de mon dossier** :
`src/ai/worker.rs:101-103` devrait porter
`pub const BUILDING_REACH_DIST: i32 = 4; // EntityNavigationUtils.java:20`, et les appelants
de `walkToBuilding` devraient la préférer aux sept. Je signale, je ne touche pas.

### 5.3 `mount_limit` emprunte la constante du parent

`stablemaster.rs:97-100` calcule `niveau * ANIMAL_MULTIPLIER` (importé d'`ai_work_09`),
alors que Java écrit `* 2` en dur deux fois (`:199`, `:270`) et n'appelle **pas**
`getMaxAnimalMultiplier()` (`AbstractEntityAIHerder.java:601-604`, qui n'est utilisé qu'à
`:675`). La valeur est la bonne, la source est indirecte : une sous-classe qui surchargerait
`getMaxAnimalMultiplier()` ne changerait pas la limite du dressage en Java, mais changerait
la nôtre. Laissé tel quel (même valeur, même sens « animaux par niveau »), signalé.

### 5.4 Trois refus nommés que rien ne produit

`TradeRefusal::NoAnimals` (`AbstractEntityAIHerder.java:349-352`), `::NotAtItem`
(`:579`) et `::ShearingOff` (`EntityAIWorkShepherd.java:79`) ne sont produits par aucune
règle : les deux premiers appartiennent à la table du parent (`ai_work_09`), le troisième
n'existe pas en Java (le réglage ferme une condition, il ne refuse rien). Ce ne sont pas des
divergences de comportement, mais ils gonflent une énumération partagée et
`every_refusal_carries_a_line_and_a_unique_key` les compte (`ALL: [TradeRefusal; 26]`).
À retirer dans une passe de nettoyage, avec le test.

### 5.5 Surface morte interne

`facts::arrived_at`, `PenAnimal::age`, `PenAnimal::in_love`, `PenFacts::ground_items`,
`Hand::BreedingItem`, `LEASH_RESTRICT_RANGE`, `STACKLIST_REQUEST_COUNT/MIN`, `TEMPER`,
`WALK_TO_ITEM_RANGE` ne sont lus par aucune règle de ce dossier (les deux premiers
appartiennent à la table du parent). Aucun ne contredit Java ; je n'ai rien supprimé
d'autre que `holds_leash`, qui portait une documentation fausse.

## 6. Ce que je n'ai pas pu vérifier

1. **Je n'ai pas compilé** (consigne explicite) : aucune garantie mécanique que les
   modifications passent `cargo check`. Les points sensibles sont listés ici :
   `PenFacts` gagne un champ (les seules constructions sont `PenFacts::default()`),
   `StableFacts` perd un champ (tous les littéraux passent par `..Default::default()`),
   `rabbit.rs` n'importe plus `Hand`, et `facts.rs` appelle `Pos::dist_sqr` et
   `WorldFacts.building.position` exactement comme le faisait `arrived` juste au-dessus.
2. **`AIWorkerState` complet** : je n'ai vérifié que les 18 valeurs de `WorkerState` que ce
   module nomme plus les 8 états de métier. Le fichier en déclare 127 ; les autres ne sont
   pas atteignables depuis ces trois tables (`grep` des `return` des trois classes).
3. **Le comportement de `WorldUtil.getEntitiesWithinBuilding`** (rayon exact autour du
   bâtiment, ordre de restitution) n'a pas été lu : le port en dépend pour `PenFacts::animals`
   et pour l'ordre de `first_training_candidate` / `mount_to_ready` (Java prend le premier du
   flux, le port le premier de la liste de l'appelant). Je n'ai pas ouvert `WorldUtil`.
4. **`AnimalHerdingModule::isCompatible`** (quelles espèces, quels modules pour l'écurie)
   n'a pas été lu : c'est la frontière que `MANQUANT` §5 assume, et `nearby_horses` en
   dépend aussi puisqu'elle ne filtre pas par module — comme Java.
5. **`CavalryHorseEntity.isInStable()`, `hasReservation()`, `hasCavalryRider()`** : j'ai
   vérifié qu'elles existent et leur ligne (`:1119`, `:1089`, `:339`) mais pas leur corps ;
   le port les traite comme des booléens fournis, ce qui est le contrat de `facts.rs`.
6. **Les valeurs de `DyeColor.values().length`** : 16 est le compte de 1.20.1, vérifié par
   la connaissance de la version et non par lecture du jar Minecraft (absent de l'arbre).
7. **`AbstractEntityAIInteract.RENDER_META_WORKING`** : la constante est bien à `:44` et
   vaut `"working"` ; je n'ai pas vérifié que le rendu du lapinier est bien appelé par la
   chaîne de rendu du citoyen (`AbstractEntityAIBasic.updateRenderMetaData`), ce qui est du
   ressort de `crate::ai`.

## 7. Arbitrage des tests signalés rouges sur un HEAD intermédiaire

Mesure reçue : `a_reserved_mount_outside_the_stable_is_still_rounded_up` (`[3]` attendu,
`[]` reçu), `the_roundup_skips_riders_stabled_and_dead_horses_and_the_far_ones` (`[1, 7]`
attendu, `[]` reçu) et `the_stablemaster_sequence_rounds_up_a_wandering_horse`
(`HerderGatherMounts` attendu, `Base(StartWorking)` reçu).

**Diagnostic : changement à moitié appliqué, pas attente fausse.** Ces trois symptômes sont
exactement ceux d'une arborescence où `tests.rs` remplit déjà `PenFacts::nearby_horses`
alors que `find_nearby_unstabled_horses` lit encore `PenFacts::animals` : la liste interrogée
est vide, donc `[]` pour les deux premiers, et pour le troisième `:255`
(`!wanderingHorses.isEmpty()`) est faux, donc `:261` rend `result`, c'est-à-dire le
`START_WORKING` de `:248`. Sur l'arbre actuel, `stablemaster.rs:245` lit
`scene.pen.nearby_horses` et les trois tests remplissent cette liste ; je n'ai rien changé
d'autre aux attentes.

**Arbitrage Java, fait avant de toucher au test.** La liste du ramassage n'est pas
`searchForAnimals` :

```java
// EntityAIWorkStablemaster.java:736-754
final BlockPos center = building.getPosition();
final double radius = 30.0D;
...
return worker.level().getEntitiesOfClass(AbstractHorse.class, searchBox, horse -> …);
```

```java
// AbstractEntityAIHerder.java:596-599 — une AUTRE requête
public List<? extends Animal> searchForAnimals(final Predicate<Animal> predicate) {
    return WorldUtil.getEntitiesWithinBuilding(world, Animal.class, building, predicate);
}
```

Trois différences décisives : le **type** est dans la requête (`AbstractHorse`, donc une
brebis de l'enclos n'est jamais candidate), le **rayon** est de trente blocs autour de la
hutte et non la zone du bâtiment (une bête qui erre dehors est justement la cible), et il
n'y a **pas** de filtre `module::isCompatible`. Alimenter le ramassage depuis
`PenFacts::animals` contredisait les trois ; c'est la correction C2, et les attentes `[3]` /
`[1, 7]` / `HerderGatherMounts` sont celles de Java.

Vérification de l'arithmétique des trois tests sur l'arbre actuel (`WorldFacts::default()`
place la hutte en `(0, 64, 0)`, `src/ai/facts.rs:423`) :

* `[3]` : monture de cavalerie à 4 blocs, `has_reservation` vrai → le filtre de réservation
  de `:753` porte sur `horseToRetrieve`, pas sur la bête du flux, donc elle passe ;
* `[1, 7]` : cavalier (`:751`) et `isInStable` (`:752`) écartent 2 et 3, `removed`/`alive`
  écartent 4 et 5, la distance écarte 6 (31 blocs, `31² = 961 > 900`), 1 (2 blocs) et 7
  (29 blocs, `841 ≤ 900`) restent ;
* `HerderGatherMounts` : `roundupCooldown` à 1, `:250` vrai, tirage `0.0 < 0.15`, la liste
  contient la bête → `:257`.

Aucun test n'a été réécrit pour faire passer une implémentation : les cinq tests du
ramassage nourrissent la requête que le Java interroge, et les six autres tests de
`gather_mounts` continuent de poser la bête dans `pen.animals` avec un `to_retrieve` déjà
choisi, ce que `PenFacts::by_id` accepte toujours (les deux listes sont chaînées, comme la
référence d'entité de Java).
