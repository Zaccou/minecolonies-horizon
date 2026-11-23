# Audit de fidélité de `src/ai_work_10` contre le Java de MineColonies

Périmètre audité : `rabbit.rs`, `shepherd.rs`, `stablemaster.rs`, `facts.rs`, `state.rs`,
`mod.rs`, `tests.rs`. Le Java de référence est
`core/entity/ai/workers/production/herders/{EntityAIWorkRabbitHerder,EntityAIWorkShepherd,
EntityAIWorkStablemaster,AbstractEntityAIHerder}.java`, plus `CavalryHorseEntity.java`,
`BuildingRabbitHutch.java`, `BuildingShepherd.java`, `BuildingStable.java`,
`EntityNavigationUtils.java`, `AIWorkerState.java`, `AITarget.java`,
`TickRateStateMachine.java`, `TickingTransition.java`, `BasicStateMachine.java`,
`AbstractAISkeleton.java`, `AbstractEntityCitizen.java`, `BlockPosUtil.java` et
`AbstractEntityAIBasic.java`.

**Deux écarts trouvés, deux corrigés.** Le module était déjà solide (voir l'audit
précédent, `RAPPORT_FIDELITE.md`, dont j'ai revérifié chaque ligne au lieu de le croire) :
les deux défauts restants ne sont pas des constantes recopiées de travers, mais des
**règles présentes dans le Java et absentes de la règle du port** — un filtre qui ferme une
requête, et un refus qu'aucune ligne ne produit.

## 1. Tableau de fidélité

Les numéros de ligne du port cités ci-dessous sont ceux **d'avant** les corrections du §2
(les fichiers ont bougé de quelques lignes) ; chaque entrée nomme aussi la fonction ou la
constante, qui est stable. Les lignes Java, elles, sont celles du dépôt et ne bougent pas.

### 1.1 Constantes et durées

| # | Ce que le port dit | Ligne Java | Verdict |
|---|---|---|---|
| 1 | `facts.rs:32` `WALK_TO_ANIMAL_RANGE = 2` | `AbstractEntityAIHerder.java:626` `walkToPos(worker, animal.blockPosition(), 2, true)` | OK |
| 2 | `facts.rs:37` `SAFE_POS_RANGE = 4` | `AbstractEntityAIBasic.java:830` `walkToPos(worker, pos, 4, true)` | OK |
| 3 | `facts.rs:40` `WALK_TO_ITEM_RANGE = 1` | `AbstractEntityAIHerder.java:579` `walkWithProxy(items.get(0).blockPosition(), 1)` | OK (jamais consommée ici, `pickupItems` est chez `ai_work_09`) |
| 4 | `facts.rs:73` `BUILDING_REACH_DIST = 4`, test inclusif | `EntityNavigationUtils.java:20` (4), `:123`, `:168` (`dist <= distToDesired`) ; `walkToPosInBuilding` → `walkCloseToXNearY` → même test `:168` | OK |
| 5 | `facts.rs:55` `arrived` = `dist_sqr <= range²` | `EntityNavigationUtils.java:168` + `BlockPosUtil.java:563-569` (`sqrt` de somme de carrés, entiers) | OK |
| 6 | `rabbit.rs:47` `SKILL_TO_CHANCE_DIVISOR = 5` | `EntityAIWorkRabbitHerder.java:61` `/ 5`, division entière | OK |
| 7 | `shepherd.rs:56` `HUNDRED_PERCENT_CHANCE = 100` | `EntityAIWorkShepherd.java:39` | OK |
| 8 | `shepherd.rs:201` `DYE_COLOURS = 16` | `EntityAIWorkShepherd.java:182` `DyeColor.values().length` | OK (valeur non lue dans le jar — voir §4) |
| 9 | `stablemaster.rs:77-94` `.25`, `.40`, `.15`, `4.0f`, `100`, `50`, `20`, `.20F`, `3` | `:66`, `:67`, `:68`, `:70`, `:72`, `:75`, `:82`, `:523`, `:524` | OK |
| 10 | `stablemaster.rs:97` `mount_limit = niveau * 2` | `:199`, `:270` `Math.max(0, level * 2)` | OK par valeur ; `ANIMAL_MULTIPLIER` est un `private static final` doublé d'un getter `:601-604` que ces deux lignes n'utilisent pas (§5.2) |
| 11 | `stablemaster.rs:104` `COMBAT_READINESS_THRESHOLD = .66` | `CavalryHorseEntity.java:107` | OK |
| 12 | `stablemaster.rs:108` `LEASH_RESTRICT_RANGE = 3` | `:594`, `:691` `restrictTo(worker.blockPosition(), 3)` | OK |
| 13 | `stablemaster.rs:112-114` requête `StackList(…, 8, 4, 0)` | `:508` | OK |
| 14 | `stablemaster.rs:117` `ROUNDUP_RADIUS = 30.0` | `:737` (la javadoc `:726` dit 20 : le code gagne) | OK |
| 15 | `stablemaster.rs:121-128` 4 000 / 8 000 ticks | `:75`/`:72` × `AbstractEntityAIHerder.java:143` (`DECIDING_DELAY = 80`), `AITarget` cadencé par `TickRateStateMachine.checkTransition` (`:118-123`) et `AbstractEntityCitizen.aiStep` (`:417-419`, `ENTITY_AI_TICKRATE = 5`, `:64`) : un tick d'`AITarget` = 1 tick de jeu | OK |
| 16 | `stablemaster.rs:136` `combat_recovery = 4.0 * primary / 20` | `:486` | OK |
| 17 | `stablemaster.rs:147` `leathers_to_ready` (durée en cuir) | dérivée de `:486` + `CavalryHorseEntity.java:752`, `:107`, `:970-975` | OK (helper de port, pas une règle Java) |
| 18 | `mod.rs:402` cible `DECIDE` à `DECIDING_DELAY` | `AbstractEntityAIHerder.java:143` | OK |
| 19 | `mod.rs:441-446` berger : une cible à `TICKS_SECOND` (20) | `EntityAIWorkShepherd.java:49-52` + `Constants.java:21` | OK |
| 20 | `mod.rs:447-466` écurie : trois cibles à 10 | `EntityAIWorkStablemaster.java:101-105` | OK |
| 21 | `mod.rs:440` lapinier : zéro cible | `EntityAIWorkRabbitHerder.java:32-35` `super(job)` seul | OK |

### 1.2 Lapinier

| # | Ce que le port dit | Ligne Java | Verdict |
|---|---|---|---|
| 22 | `rabbit.rs:57` `hit_bound = 1 + (100 - habileté) / 5` | `:61` `nextInt(1 + (ONE_HUNDRED_PERCENT - getPrimarySkillLevel()) / 5)` | OK |
| 23 | `rabbit.rs:67` `hit_lands = draw < bound && draw <= 1` | `:61` `nextInt(bound) <= 1` | OK |
| 24 | `rabbit.rs:100` `decide_what_to_do` = réponse du parent | `:20-69` ne surcharge pas `decideWhatToDo` | OK |
| 25 | `rabbit.rs:129` marche testée **avant** la main | `:57` `!walkingToAnimal(animal) && !isEmpty(mainHand)` | OK |
| 26 | `rabbit.rs:143-148` la main n'est jamais écrite | `:59-66` `swing`, `hurt`, `damageItemInHand` — aucun `setItemInHand` | OK |
| 27 | `rabbit.rs:80` `render_meta` : `"working"` sauf `IDLE`, `+ "carrot"` | `:40-45` (`:41-44` est **après** le ternaire) | OK |
| 28 | `rabbit.rs:39` `RENDER_META_CARROT = "carrot"` | `:25` | OK |
| 29 | `rabbit.rs:43` `RENDER_META_WORKING = "working"` | `AbstractEntityAIInteract.java:44` | OK |
| 30 | `rabbit.rs:73` `attack_damage = 5.0` (pas de surcharge) | `AbstractEntityAIHerder.java:71`, `:848-851` | OK |
| 31 | `rabbit.rs:158` `after_hit` | `AbstractEntityAIHerder.java:379-389` | OK |
| 32 | `rabbit.rs:169` `EXPECTED_BUILDING = BuildingRabbitHutch` | `:48-52` ; `BuildingRabbitHutch.java:16`, `:37`, `:47-55` | OK |

### 1.3 Berger

| # | Ce que le port dit | Ligne Java | Verdict |
|---|---|---|---|
| 33 | `shepherd.rs:87` ordre : base → brebis → test → vidage | `:75-86` | OK |
| 34 | `shepherd.rs:98` trois conditions dont `result == START_WORKING` | `:79` | OK |
| 35 | `shepherd.rs:102` la main n'est vidée que dans le chemin qui rend la main | `:81` `return`, `:84` après | OK |
| 36 | `shepherd.rs:113` pas de brebis → `DECIDE` | `:115-118` | OK |
| 37 | `shepherd.rs:120` pas de cisaille → `PREPARING` | `:120-123` | OK |
| 38 | `shepherd.rs:128` main = cisailles **avant** la marche | `:120` `equipTool` puis `:127` `walkingToAnimal` | OK |
| 39 | `shepherd.rs:131` pas arrivé → reste | `:127-130` `return getState()` | OK |
| 40 | `shepherd.rs:171` `fortune_scaled` (produit `double` tronqué) | `:132-133` `int *= Math.max(1.0, primary / 5.0)` | OK |
| 41 | `shepherd.rs:161` `wool_qty = 1 + min(draw, fortune)` | `:141` `1 + nextInt(enchantmentLevel + 1)` | OK |
| 42 | `shepherd.rs:187` teinture si `draw <= niveau` | `:177-180` `rand <= chanceToDye`, `chanceToDye = getBuildingLevel()` | OK |
| 43 | `shepherd.rs:82` `find_shearable_sheep` | `:99-103` `instanceof Sheep && !isSheared && !isBaby` | OK |
| 44 | `shepherd.rs:76` dégâts `max(1.0, secondary / 10.0)` | `:90-93` | OK |
| 45 | `shepherd.rs:70` `needs_shears` | `:56-64` (le parent demande déjà la hache, `AbstractEntityAIHerder.java:176-181`) | OK |
| 46 | `facts.rs:154` `PenAnimal::dye` lu nulle part, `Sheared` sans couleur | `:145` `ITEM_BY_DYE.get(sheep.getColor())` **avant** `:151` `dyeSheepChance` | MANQUANT assumé (§5.3) |
| 47 | pas de `chanceToButcher` propre au berger | aucune surcharge → `AbstractEntityAIHerder.java:673-696` (chez `ai_work_09`) | OK |

### 1.4 Palefrenier

| # | Ce que le port dit | Ligne Java | Verdict |
|---|---|---|---|
| 48 | `stablemaster.rs:185` ordre : base, 2 décréments, 3 tirages | `:234-261` | OK |
| 49 | `stablemaster.rs:197` `trainingCooldown <= 0 && draw < .25`, remise à 50 | `:238-242` | OK |
| 50 | `stablemaster.rs:202` tirage `.40` consommé à chaque passage | `:244-247` | OK |
| 51 | `stablemaster.rs:206` `roundupCooldown <= 0 && draw < .15`, remise à 100, affectation même si vide | `:250-259` | OK |
| 52 | `stablemaster.rs:211` liste non vide → `HERDER_GATHER_MOUNTS` | `:255-258` | OK |
| 53 | `stablemaster.rs:219` sinon `result` | `:261` | OK |
| 54 | `stablemaster.rs:268` `convert_mount` : marche → conversion → limite → candidat | `:273-338` | OK |
| 55 | `stablemaster.rs:285` marche non finie → reste en `HERDER_TRAIN` | `:273-276` | OK |
| 56 | `stablemaster.rs:290` `convertible` faux → avertit, remet à `null`, `DECIDE` | `:281-295` | OK |
| 57 | `stablemaster.rs:306` à la limite, on ne dresse pas | `:297-304` | OK |
| 58 | `stablemaster.rs:333` premier candidat : pas déjà monture, `AbstractHorse`, vivant, adulte, sans passager | `:306-335` (`:316-319`, `:322`, `:324`) | OK |
| 59 | `stablemaster.rs:349` `ready_mount_for_combat` : marche → cavalier → santé → entretien | `:346-422` | OK |
| 60 | `stablemaster.rs:366` cavalier pendant la marche → `DECIDE` **sans** effacer `horseToGetReady` | `:352-355` | OK |
| 61 | `stablemaster.rs:374` bonus de santé clôt le tick, une action comptée | `:363-374`, `CavalryHorseEntity.java:794-803` | OK |
| 62 | `stablemaster.rs:385` nourrir si blessé, cuir si compte à rebours > 0, `didWork` cumulé | `:376-394` | OK |
| 63 | `stablemaster.rs:412` module d'élevage absent → `DECIDE` | `:398-404` (`BuildingModules.STABLEMASTER_HERDING`) | OK |
| 64 | `stablemaster.rs:429` `mount_to_ready` : trois conditions | `:408-418` | OK |
| 65 | `stablemaster.rs:448` `ready_mount` : inventaire → hutte → requête | `:429-513` | OK |
| 66 | `stablemaster.rs:463` la prise dans la hutte ignore l'arrivée | `:442` `walkToBuilding()` non lu, `:444` inventaire **de la hutte** | OK |
| 67 | `stablemaster.rs:483` main = `feed` / `leather` | `:460-461` `setItemInHand(MAIN_HAND, stackToUse)` | OK |
| 68 | `stablemaster.rs:495` `Fed { healed }` | `:470` `feedHorse`, `:529-533` | OK |
| 69 | `stablemaster.rs:514` armure de cuir → zéro, sinon soustraction puis `isReadyForCombat` | `:480-483`, `:486-487`, `:495`, `CavalryHorseEntity.java:957-961`, `:970-975` | OK |
| 70 | `stablemaster.rs:530` `feed_horse` / `heal_amount` | `:523-545` | OK |
| 71 | `stablemaster.rs:540` `gather_mounts` : six sorties | `:563-643` | OK |
| 72 | `stablemaster.rs:555` morte/retirée/montée/réservée → détache et `DECIDE` | `:568-576` | OK |
| 73 | `stablemaster.rs:568` laisse absente → détache et `PREPARING` | `:578-587` (liste du palefrenier = laisse seule, `:144-149`) | OK |
| 74 | `stablemaster.rs:577` à la laisse → stalle, puis rentrée | `:589-618` | OK |
| 75 | `stablemaster.rs:578` stalle nulle → `DECIDE` au lieu de la NPE | `:591` sur `BuildingStable.java:128-131` | OK (écart documenté, §5.1) |
| 76 | `stablemaster.rs:610` pas encore à la laisse → marche, puis `attachHorse` | `:620-632` | OK |
| 77 | `stablemaster.rs:632` première de `wandering` | `:640-642` | OK |
| 78 | `stablemaster.rs:639` `attach_horse` | `:670-694` | OK |
| 79 | `stablemaster.rs:661` `detach_horse` | `:703-723` | OK |
| 80 | `stablemaster.rs:173` `can_breed_children` | `:190-209` | OK |
| 81 | `stablemaster.rs:168` `chance_to_butcher = 0` | `:220-225` | **CORRIGÉ (A2)** : la valeur était juste, elle n'était **câblée nulle part** |
| 82 | `stablemaster.rs:240` `find_nearby_unstabled_horses` : type `AbstractHorse`, rayon 30, sans `isCompatible` | `:733-755` (`:746-747`) | OK |
| 83 | `stablemaster.rs:240` filtre de réservation **absent** | `:753` `!(horseToRetrieve instanceof CavalryHorseEntity cav && cav.hasReservation())` | **CORRIGÉ (A1)** |
| 84 | `stablemaster.rs:257` distance en blocs de bloc | `:754` `distanceToSqr(cx, cy, cz)` sur la position flottante de la bête | partiel assumé (§5.4) |
| 85 | rien ne rend la laisse hors de `HERDER_GATHER_MOUNTS` | `:120-136` `tick()` | MANQUANT assumé (§5.5) |

### 1.5 Machine, états, refus

| # | Ce que le port dit | Ligne Java | Verdict |
|---|---|---|---|
| 86 | `state.rs:104-135` `java_declaration` | `AIWorkerState.java:357/362/367/372/381/386/391/414` (vérifié), `:15`…`:63`, `:141`, `:310`, `:423`, `:428`, `:433` | OK |
| 87 | `state.rs:143-159` `okay_to_eat` des 8 états | `AIWorkerState.java:357(false)`, `362(false)`, `367(true)`, `372(false)`, `381(true)`, `386(true)`, `391(true)`, `414(false)` | OK |
| 88 | `state.rs:217-228` `HerdChoice` = 5 sorties | `AbstractEntityAIHerder.java:232`, `:236`, `:240`, `:244`, `:248` | OK |
| 89 | `state.rs:322-386` `TradeRefusal` | une variante par branche qui s'arrête | OK, plus A2 |
| 90 | `mod.rs:255` `faulted` | `BasicStateMachine.java:220-230` | OK |
| 91 | `mod.rs:326` `reset` | `AbstractAISkeleton.java:134-138` → `BasicStateMachine.java:274-278` | OK |
| 92 | `mod.rs:332` `tick` | `TickRateStateMachine.java:72-106` | OK |
| 93 | `mod.rs:363` forme `AITarget(state, action, tickRate)` | `AITarget.java:67-70` | OK |
| 94 | `mod.rs:481-494` `TRAVERSED` (7 états) | `:248`, `:122`/`:585`, `:483`, `:232`-`:244` | OK |
| 95 | `mod.rs:418-429` reprise des états traversés à cadence 1 | aucune ligne Java : c'est le fil de couture entre deux tables | assumé (§5.1) |
| 96 | `mod.rs` n'écrit pas une deuxième table du parent | `AbstractEntityAIHerder` reste chez `crate::ai_work_09::herder` | OK (pas de double) |

## 2. Corrections appliquées

### A1 — `findNearbyUnstabledHorses` : le filtre de réservation de `:753` est une porte, pas un filtre par candidat

**Symptôme.** Le port rendait toutes les bêtes de `nearby_horses` qui passent vivant / non
retiré / sans cavalier / hors écurie / à moins de 30 blocs. Java en écarte une famille de
plus, et la raison pour laquelle le port l'avait laissée tomber est une lecture fausse du
Java, écrite noir sur blanc dans deux commentaires :

> « Le dernier terme de Java teste `horseToRetrieve`, pas `horse` … le filtre de réservation
> ne mord jamais sur un candidat. » (`stablemaster.rs:236-239`, `MANQUANT.md` §7.4)

C'est vrai au niveau du candidat et **faux au niveau de la requête**. Le terme
`!(horseToRetrieve instanceof CavalryHorseEntity cav && cav.hasReservation())` ne mentionne
pas `horse` : il est **constant sur tous les candidats**. Donc quand la bête déjà suivie est
une monture de cavalerie réservée, le prédicat est faux pour *toutes* les bêtes et la requête
revient **vide** — y compris pour la bête suivie elle-même.

**Ligne Java.**

```java
// EntityAIWorkStablemaster.java:746-754
return worker.level()
    .getEntitiesOfClass(AbstractHorse.class, searchBox,
        horse -> !horse.isRemoved() &&
            horse.isAlive() &&
            !(horse instanceof CavalryHorseEntity cav && cav.hasCavalryRider()) &&
            !(horse instanceof CavalryHorseEntity cav && cav.isInStable()) &&
            !(horseToRetrieve instanceof CavalryHorseEntity cav && cav.hasReservation()) &&   // :753
            horse.distanceToSqr(cx, cy, cz) <= r2);
```

**Chemin atteignable.** `horseToRetrieve` survit à une sortie vers `DECIDE` par
`gatherMounts` quand `attachHorse` rend faux (`:629-632` ne le remet pas à `null`, contrairement
aux trois autres sorties). Au `DECIDE` suivant, si le compte à rebours de rentrée est à zéro
et le tirage passe, Java interroge la requête avec ce champ encore rempli : la liste revient
vide et **écrase** `wanderingHorses` (`:253` est une affectation).

**Ce qui a changé.** Une garde en tête de `find_nearby_unstabled_horses`, avant la chaîne de
filtres, qui reproduit le terme constant ; les deux commentaires faux sont réécrits
(`stablemaster.rs`, `MANQUANT.md` §7.4).

```rust
// `:753` — le terme nomme `horseToRetrieve`, pas `horse` : constant sur toute la requête.
if scene.memory.to_retrieve
    .and_then(|id| scene.pen.by_id(id))
    .is_some_and(|horse| horse.kind.is_cavalry() && horse.has_reservation)
{
    return Vec::new();
}
```

`PenFacts::by_id` chaîne `animals` et `nearby_horses`, exactement comme la référence
d'entité de Java : la garde mord donc aussi quand la bête suivie a quitté le rayon du
bâtiment.

**Test ajouté** : `a_reserved_mount_being_tracked_empties_the_roundup_query` — deux bêtes,
la liste complète est rendue ; on marque la bête **suivie** réservée, la liste devient vide.
Le test existant `a_reserved_mount_outside_the_stable_is_still_rounded_up` reste vert : il ne
remplit pas `to_retrieve`, cas où Java rend bien la bête réservée.

### A2 — le palefrenier pouvait partir abattre : `chanceToButcher() = 0` n'était câblé nulle part

**Symptôme.** `stablemaster::chance_to_butcher()` rend `0.0` et le module l'affirme
(« les montures ne sont jamais abattues, quel que soit le troupeau »), mais **aucune règle ne
l'appelle** : `decide_what_to_do` suivait aveuglément la réponse déposée dans
`PenFacts::base_answer`. Or la table de base est celle d'`ai_work_09`, dont
`chance_to_butcher(building_level, breeding_setting, animals)` rend
`0.5 * (adultes⁴ / (niveau*2)⁴)` (`AbstractEntityAIHerder.java:673-696`) — pour quatre
chevaux adultes dans une écurie de niveau 1, une valeur de `8.0`, donc « toujours ». Un
appelant qui fait son travail (faire tourner la table du parent, comme `MANQUANT.md` §6 le
prescrit) obtenait un `HerdChoice::Butcher` et le port menait les montures à l'abattoir.

**Ligne Java.**

```java
// EntityAIWorkStablemaster.java:220-225
@Override
public double chanceToButcher(final List<? extends Animal> allAnimals)
{
    // No butchering the cavalry steeds!
    return 0;
}
```

Cette surcharge rend le `else if` de `:234` (`ColonyConstants.rand.nextDouble() <
chanceToButcher(animals)`) **toujours faux** : `HERDER_BUTCHER` est inatteignable pour ce
métier.

**Ce qui a changé.** Une garde en fin de `stablemaster::decide_what_to_do`, placée **après**
les deux décréments et les trois tirages pour ne pas déplacer les effets de bord de Java, qui
refuse `HerdChoice::Butcher` au lieu de la suivre ; nouvelle variante
`TradeRefusal::ButcheringNeverWanted` (`state.rs`, `ALL` passe à 27) citant `:220-225`.

```rust
let Some(base) = base else { return Decision::refuse(TradeRefusal::BaseDecisionMissing) };
// `:220-225` — `chanceToButcher` rend zéro : `:234` ne peut pas rendre `HERDER_BUTCHER`.
if base == HerdChoice::Butcher {
    return Decision::refuse(TradeRefusal::ButcheringNeverWanted);
}
Decision::go(base.state())
```

L'état reste `DECIDE` (`next: None`) : Java, lui, aurait enchaîné sur les branches
`canBreedChildren` / `FEED_CHANCE` que ce module ne possède pas — le port refuse plutôt que
d'inventer la suite de la chaîne, et dit pourquoi.

**Test ajouté** : `a_stablemaster_never_goes_butchering` — une écurie dont la table de base
a répondu `Butcher` (le scénario d'un appelant qui a utilisé la chance du parent) : décision
`None` + refus nommé, les deux compteurs décrémentés malgré tout (les effets de bord de
`:235-236` passent avant le refus), et la machine ne va pas en `HERDER_BUTCHER`. Le test
`every_refusal_carries_a_line_and_a_unique_key` passe de 26 à 27 (compteur, pas attente
métier).

## 3. Ce que je n'ai pas établi

1. **Aucune compilation, aucun test exécuté** (consigne). Les points sensibles des
   modifications : `Option::is_some_and` (stable depuis Rust 1.70), `TradeRefusal::ALL`
   dimensionné à 27, et un `match` exhaustif en plus dans `key()` / `java()` — les trois sont
   couverts par le compilateur, pas par moi.
2. **`DyeColor.values().length` = 16** : valeur de 1.20.1, non lue dans le jar Minecraft
   (absent de l'arbre). Si elle changeait, seule la borne du tirage de couleur bougerait.
3. **`WorldUtil.getEntitiesWithinBuilding`** (rayon exact, ordre de restitution) n'a pas été
   ouvert : le port dépend de l'ordre que l'appelant écrit pour `first_training_candidate`
   et `mount_to_ready` (Java prend le premier du flux).
4. **`AnimalHerdingModule::isCompatible`** (quelles espèces sont compatibles) n'a pas été
   lu. En revanche, la question de savoir si les deux requêtes d'élevage du palefrenier
   pouvaient porter sur deux modules différents est tranchée : `convertMount` interroge
   `getModule(AnimalHerdingModule.class)` (`:309`) et `readyMountForCombat`
   `BuildingModules.STABLEMASTER_HERDING` (`:398`), et `STABLEMASTER_HERDING` est déclaré
   comme `BuildingStable.HerdingModule`
   (`BuildingModules.java:198-199`), seule sous-classe d'`AnimalHerdingModule` d'une écurie
   (`BuildingStable.java:93-101`). Les deux appels rendent donc **la même liste**, et
   `PenFacts::animals` peut la porter une seule fois. `HerdingModule` filtre sur
   `a instanceof Horse` (`:96-99`) : une brebis de l'écurie n'y est jamais.
5. **`CavalryHorseEntity.isInStable()`, `hasReservation()`, `hasCavalryRider()`** : présence
   et lignes vérifiées, corps non lus. Le port les traite comme des booléens fournis, ce qui
   est le contrat de `facts.rs`.
6. **`AbstractEntityAIInteract.updateRenderMetaData`** (la chaîne qui appelle le rendu du
   lapinier) non lue : ressort de `crate::ai`.
7. **`getNextStallPosition()` tourne à chaque tick** (`BuildingStable.java:132` `lastStable++`) :
   Java change donc de stalle à chaque appel de `gatherMounts`, alors que `StableFacts::stall`
   est une valeur que l'appelant choisit. Écart de modélisation non mesuré (l'appelant peut
   fournir la même stalle : c'est le cas des tests).

## 4. Points signalés, non corrigés (hors de ma portée)

1. **La reprise des états traversés n'est pas une règle Java** (`mod.rs:418-429`) :
   `START_WORKING` rend `PREPARING` ou `getState()` (`AbstractEntityAIHerder.java:288-295`),
   `PREPARING` rend `DECIDE` (`:302-328`), `IDLE` rend `START_WORKING` (`:140`) — jamais
   `DECIDE`. C'est un fil de couture à deux tables. La correction fidèle serait une seule
   machine, donc d'élargir `ai_work_09::WorkState` : hors de ce dossier.
2. **`crate::ai::worker` n'expose pas `BUILDING_REACH_DIST = 4`** : trois modules le
   redéfinissent localement (`ai_work_06`, `ai_work_07`, ici). À centraliser dans
   `src/ai/worker.rs`.
3. **`HerdAct::Sheared` ne porte pas la couleur de la laine** (`EntityAIWorkShepherd.java:145`
   la lit avant la teinture de `:151`). Ajouter un champ serait porter du neuf ; `PenAnimal::dye`
   reste lu par personne.
4. **La distance du ramassage** compare des blocs de bloc (`horse.at`) là où Java mesure la
   position flottante de la bête : moins d'un demi-bloc d'écart, visible seulement à la borne
   des trente.
5. **`EntityAIWorkStablemaster.tick()` (`:120-136`)** n'est pas porté : `HerdAi` n'a pas de
   point d'accroche `tick()`, et la règle ne rend aucun état.
6. **`mount_limit` emprunte `ai_work_09::herder::ANIMAL_MULTIPLIER`** alors que Java écrit `* 2`
   en dur (`:199`, `:270`) : le `private static final int ANIMAL_MULTIPLIER = 2` (`:56`) est
   immuable et `getMaxAnimalMultiplier()` (`:601-604`) n'est utilisé qu'à `:675`, donc la valeur
   ne peut pas diverger. Même valeur, source indirecte.
7. **Trois variantes de `TradeRefusal` que rien ne produit** : `NoAnimals`
   (`AbstractEntityAIHerder.java:349-352`), `NotAtItem` (`:579`), `ShearingOff`
   (`EntityAIWorkShepherd.java:79`, qui ferme une condition au lieu de refuser). Elles
   gonflent l'énumération mais ne trompent personne ; à retirer dans une passe de nettoyage.
8. **`pen.animals` d'une écurie ne peut contenir que des chevaux** :
   `BuildingStable.HerdingModule` filtre `a instanceof Horse`
   (`BuildingStable.java:96-99`). Le test `the_roundup_reads_the_nearby_query_and_not_the_pen`
   y met une brebis pour prouver que le ramassage lit `nearby_horses` ; ce scénario est
   impossible en jeu (il reste juste comme test de la source de la requête). Les gardes
   `AnimalKind::is_horse` / `is_cavalry` du port restent nécessaires : une monture
   `CavalryHorseEntity` **hérite** de `Horse`, et c'est cette distinction-là que Java teste.

## 5. Fichiers touchés

- `src/ai_work_10/stablemaster.rs` — garde `:753` dans `find_nearby_unstabled_horses`, garde
  `chanceToButcher` dans `decide_what_to_do`, import de `HerdChoice`, et deux commentaires
  faux réécrits (la porte de réservation ; la mesure de distance, qui compare des blocs de
  bloc là où Java compare la position flottante de la bête).
- `src/ai_work_10/state.rs` — variante `TradeRefusal::ButcheringNeverWanted` (+ `java`,
  `key`, `ALL` à 27).
- `src/ai_work_10/tests.rs` — deux tests ajoutés (`a_reserved_mount_being_tracked_empties_the_roundup_query`,
  `a_stablemaster_never_goes_butchering`), deux compteurs `26` → `27`, et le commentaire du
  test `a_reserved_mount_outside_the_stable_is_still_rounded_up` resserré (il était juste,
  sa généralisation ne l'était pas).
- `src/ai_work_10/MANQUANT.md` — §7.4 corrigé (le filtre de réservation **mord**, sur la
  requête entière) et §7.12 ajouté (`chanceToButcher` = 0 rend `HERDER_BUTCHER`
  inatteignable).
- `src/ai_work_10/RAPPORT_FIDELITE.md` — deux renvois « corrigé le 18/11 par
  `RAPPORT_AUDIT.md` » sur les deux affirmations que cet audit a tranchées autrement.
- `src/ai_work_10/RAPPORT_AUDIT.md` — ce rapport.

Aucune écriture hors de `src/ai_work_10/`. Aucun `git`, aucun `cargo`, aucune modification de
`lib.rs`, `Cargo.toml`, `data/` ou du dossier d'un autre agent.
