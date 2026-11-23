# RAPPORT — T1 du poste 1 : les constantes du lot raider et la courbe de statistiques

Livré dans `src/entity_mobs/` : `constants.rs` (400 L), `stats.rs` (645 L), `tests.rs` (906 L).
**61 tests, tous verts.** Aucune entité, aucun hook, aucun appel au host : T1 est de l'arithmétique.

---

## 1. Prémisses du brief : une fausse, deux approximatives, une vraie

### 1.1 Fausse — le fichier n'est pas dans `api/entity/mobs/`

Le brief dit de lire `api/entity/mobs/RaiderConstants.java`. **Il n'existe pas** :

```sh
$ find /workspace/minecolonies-src -name 'RaiderConstants.java'
src/main/java/com/minecolonies/core/colony/events/raid/RaiderConstants.java
```

C'est le chemin que `GAP_RAIDS.md:302` donne déjà, et que `RaiderMobUtils.java:33` confirme
(`import static com.minecolonies.core.colony.events.raid.RaiderConstants.*`). Les citations de
`constants.rs` portent donc `core/colony/events/raid/RaiderConstants.java:NN`.

### 1.2 Le compte de 38 est **vrai** — vérifié, pas supposé

```sh
$ grep -c 'public static final' .../raid/RaiderConstants.java
38
```

Les 38 sont dans `constants.rs` §1, dans l'ordre du fichier, et `RAIDER_CONSTANT_TABLE`
`[(&str, u32); 38]` en fait un index vérifiable : nom unique, lignes strictement croissantes entre
`:13` et `:104`, et `tests::the_raider_constants_are_all_there` tombe si un 39e champ apparaît côté
Java.

### 1.3 Approximative — « les sept variantes », et pourquoi T1 en porte dix

`GAP_RAIDS.md` §2.5 compte **sept règles** (V1…V7). Ce compte fusionne deux paires que le Java
distingue, et chaque fusion mettrait un chiffre faux dans une ligne :

| Fusion de §2.5 | Ce que les fichiers disent | Mesure |
|---|---|---|
| V1 « chef » inclut le **chef amazone** | `EntityAmazonChiefRaider.java:33` : `difficulty * CHIEF_BONUS_ARMOR * 2` — soit `difficulty * 4`, quand `EntityChiefBarbarianRaider.java:33` écrit `difficulty * 2` | `grep -n 'chiefArmor' raider/amazons/EntityAmazonChiefRaider.java` |
| V7 « shieldmaiden / archer norse » | `EntityShieldmaidenRaider.java:31-32` : PV `/1.25` **et** armure `15` ; `EntityNorsemenArcherRaider.java:30` : PV `/1.25` seulement | les deux fichiers, l'un a deux lignes, l'autre une |

`stats.rs` porte donc `Variant::{None, Chief, AmazonChief, Pharao, NorsemenChief, PirateCaptain,
DrownedCaptain, Drowned, Shieldmaiden, NorsemenArcher}` — **dix valeurs = la règle de base + neuf
`initStatsFor`**, une table de dix lignes `VARIANT_RULES`, chacune avec son `fichier.java:lignes`.
`tests::the_amazon_chief_doubles_the_chief_armour` et `tests::the_two_norsemen_variants_are_not_the_same_rule`
sont les deux tests qui empêchent de refusionner en silence.

### 1.4 Approximative — « dans l'ordre Java (armure, dégâts, PV) »

L'ordre de l'**override** est bien armure → dégâts → PV (`EntityChiefBarbarianRaider.java:33-37`),
mais la règle de base, appelée juste avant en `super`, écrit **dégâts** (`Monster:245`), puis
**armure** (`:247`), puis PV (`:250`) et `setHealth(getMaxHealth())` (`:251`). Les deux ordres sont
reproduits et commentés dans `stats::apply_variant` ; l'observation qui tranche est la dernière
écriture : **la vie courante d'un raider est toujours son `max_health` final**, jamais celui de la
règle de base. C'est pour ça que `InitStats` n'a pas de champ « vie courante ».

### 1.5 Ce que le brief teste sans le dire : la division entière

« les dégâts plafonnent à `2.0 + 3*difficulty` au-delà de 1200 niveaux » n'est vrai que parce que
`raidLevel / DAMAGE_PER_X_RAID_LEVEL` (`RaiderMobUtils.java:79`) a **deux opérandes `int`** :
399 niveaux donnent une prime de **0**, pas de 0,9975. `raid_damage_step` garde la troncature
(Java et Rust tronquent tous deux vers zéro), et
`tests::the_damage_step_truncates_because_java_divides_two_ints` la vérifie sur 399/400/799/800/1199/1200
plus les négatifs.

---

## 2. Les 38 constantes de `RaiderConstants.java:13-104`

Toutes portées, aucune devinée. `Tuned` = `int`, `TunedF` = `double`/`float` (le motif de
`src/entity_ai/combat.rs:37-115`, réutilisé et non recopié : `use crate::entity_ai::{Tuned, TunedF}`).

| # | Constante | Valeur | Citation |
|---:|---|---|---|
| 1 | `BARBARIAN_EXP_DROP` | 5 | `:13` |
| 2 | `BARBARIAN_HORDE_DIFFICULTY_FIVE` | 5 | `:15` |
| 3 | `OUT_OF_ONE_HUNDRED` | 100 | `:20` |
| 4 | `ONE` | 1 | `:22` |
| 5 | `CHIEF_SWORD_SPEED_DIFFICULTY` | 2.0 | `:27` |
| 6 | `TIME_TO_COUNTDOWN` | 120 | `:28` |
| 7 | `SPEED_EFFECT_DISTANCE` | 7 | `:29` |
| 8 | `SPEED_EFFECT_DURATION` | 60 | `:30` |
| 9 | `SPEED_EFFECT_MULTIPLIER` | 1 | `:31` |
| 10 | `TICKS_TO_DESPAWN` | 36000 = `20*60*30` | `:36` (+ `Constants.java:21-22`) |
| 11 | `EVERY_X_TICKS` | 20 | `:41` |
| 12 | `ATTACK_DAMAGE` | 2.0 | `:46` |
| 13 | `BASE_ENV_DAMAGE_RESIST` | 2 | `:51` |
| 14 | `WHOLE_CIRCLE` | 360.0 | `:56` |
| 15 | `PRIORITY_ZERO` | 0 | `:61` |
| 16 | `PRIORITY_ONE` | 1 | `:62` |
| 17 | `PRIORITY_TWO` | 2 | `:63` |
| 18 | `PRIORITY_THREE` | 3 | `:64` |
| 19 | `PRIORITY_FOUR` | 4 | `:65` |
| 20 | `PRIORITY_FIVE` | 5 | `:66` |
| 21 | `PRIORITY_SIX` | 6 | `:67` |
| 22 | `AI_MOVE_SPEED` | 2.0 | `:72` |
| 23 | `MAX_WATCH_DISTANCE` | 8.0 (`8.0F`) | `:73` |
| 24 | `MAX_MELEE_RAIDER_PERSECUTION_DISTANCE` | 64.0 | `:74` |
| 25 | `MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE` | 80.0 = `MAX_MELEE + 16` | `:75` |
| 26 | `FOLLOW_RANGE` | 35.0 | `:80` |
| 27 | `MOVEMENT_SPEED` | 0.25 | `:81` |
| 28 | `ARMOR` | 1.0 | `:82` |
| 29 | `CHIEF_BONUS_ARMOR` | 2.0 | `:83` |
| 30 | `BARBARIAN_BASE_HEALTH` | 10.0 | `:84` |
| 31 | `BARBARIAN_HEALTH_MULTIPLIER` | 0.025 | `:85` |
| 32 | `EXTENDED_REACH_DIFFICULTY` | 1.9 | `:90` |
| 33 | `EXTENDED_REACH` | 0.4 | `:91` |
| 34 | `MIN_DISTANCE_FOR_ATTACK` | 2.5 | `:92` |
| 35 | `MELEE_ATTACK_DELAY` | 30 | `:97` |
| 36 | `ADD_SPEED_DIFFICULTY` | 2.3 | `:102` |
| 37 | `BONUS_SPEED` | 1.2 | `:103` |
| 38 | `BASE_COMBAT_SPEED` | 1.2 | `:104` |

**Deux valeurs dérivées**, gardées comme les produits que Java écrit et re-multipliées par un test :
`TICKS_TO_DESPAWN` (`20 * 60 * 30`) et `MAX_ARCHER_RAIDER_PERSECUTION_DISTANCE` (`64 + 16`).
Le `16` de `:75` **n'est pas** une constante du fichier : il n'est donc pas exporté séparément.

**Huit constantes lues hors `RaiderConstants`** (§2 de `constants.rs`), parce que T1 en a besoin et
qu'elles ne vivent pas dans ce fichier : `TICKS_SECOND` (`Constants.java:21`), `SECONDS_A_MINUTE`
(`:22`), les trois bornes de `MOB_ATTACK_DAMAGE` (`RaiderMobUtils.java:45`), `DAMAGE_PER_X_RAID_LEVEL`
(`:50`), `MAX_RAID_LEVEL_DAMAGE` (`:55`), `HP_PERCENT_PER_DMG` (`AbstractEntityMinecoloniesRaider.java:49`),
`MAX_SCALED_DAMAGE` (`:54`), `BASE_NORSE_ARMOR` et `NORSE_HEALTH_REDUCTION_FACTOR`
(`EntityNorsemenChiefRaider.java:20-21`), plus les quatre littéraux de `RaiderMobUtils.java:71-72` et
`AbstractEntityMinecoloniesRaider.java:489` qui ne portent pas de nom côté Java
(`SPEED_DIFFICULTY_THRESHOLD = 2.4`, `SPEED_MULTIPLIER_OVER_2_4 = 1.2`, `ENV_DAMAGE_MIN_HEALTH_BASE = 0.2`,
`ENV_DAMAGE_MIN_HEALTH_CAP = 0.6`, `ENV_DAMAGE_DIFFICULTY_DIVISOR = 10`, `FOLLOW_RANGE_MULTIPLIER = 2`).

**`BONUS_SPEED` (1.2, `:103`) et le 1.2 de `RaiderMobUtils.java:72` ne sont pas la même règle**, même
s'ils valent pareil : l'un accélère la marche de combat au-delà de 2,3 de difficulté, l'autre
l'attribut de vitesse au-delà de 2,4. Deux constantes, et un test qui vérifie que leurs deux `source`
diffèrent (`tests::the_speed_multiplier_is_not_the_melee_bonus_speed`).

## 3. Valeurs marquées `a verifier`

**Aucune.** C'est une mesure, pas une promesse : les 38 champs de `RaiderConstants.java:13-104` sont
des littéraux, et les deux qui sont des expressions (`:36`, `:75`) se recomposent exactement à partir
de constantes citées (`Constants.java:21-22`, `:74`). Il n'y a donc rien à deviner, et rien n'est
deviné : aucun `0.0` de remplissage, aucun `todo!()`.

---

## 4. La bibliothèque `stats.rs`

Une seule porte d'entrée pour T3, et les fonctions que T4 et T5 lisent :

| Fonction | Formule | Source |
|---|---|---|
| `spawn_stats(raid_level: i32, difficulty: f64, variant) -> SpawnStats` | `setMobAttributes` puis `initStatsFor` | `RaiderMobUtils.java:68-85` + `Monster:243-252` |
| `health_for_raid_level(level) -> f64` | `max(10, 10 + level*0.025)` | `RaiderMobUtils.java:93-96` |
| `base_health_for_raid_level(level, difficulty)` | `health * difficulty` | `RaiderMobUtils.java:82` |
| `raid_damage_step(level) -> i32` | `min(level / 400, 3)`, division **entière** | `RaiderMobUtils.java:79` |
| `attack_damage(difficulty, level) -> f64` | `2.0 + difficulty * step` | `RaiderMobUtils.java:76-79` |
| `clamp_to_mob_damage_bounds(value)` | `clamp(value, 1.0, 20.0)` | `RaiderMobUtils.java:45` (`RangedAttribute`) |
| `movement_speed(difficulty)` | `0.25`, ou `0.25 * 1.2` dès `>= 2.4` | `RaiderMobUtils.java:72` |
| `follow_range()` | `35 * 2` = 70 | `RaiderMobUtils.java:71` |
| `armor(difficulty) -> f64` | `difficulty * 1` | `Monster:247` |
| `init_stats(base_health, difficulty, base_damage) -> InitStats` | la règle de base, sans variante | `Monster:243-252` |
| `min_health_pct_for_env_damage(difficulty)` | `min(difficulty/10 + 0.2, 0.6)` | `Raider:486-490` |
| `health_left_pct(health, damage, max)` | `(health - damage) / max` | `Raider:443` |
| `env_damage_refused(difficulty, health, damage, max)` | `floor > left` (strict) | `Raider:444-447` |
| `enchant_factor(level)` | `1 + level/5`, **lu dans `items::enchant`** | `Raider:472`, `src/items/enchant.rs:254` |
| `scaled_damage(damage, max_health, level)` | `max(damage, (d - min(d,7)) + min(d,7)*0.03*max*1+n/5)` | `Raider:467-473` |
| `apply_variant(variant, base_health, difficulty, base_damage)` | les trois facteurs de l'override | les neuf fichiers de §2.5 |

Rien de tout cela n'est dupliqué d'ailleurs : `Tuned`/`TunedF` viennent de `src/entity_ai/facts.rs`,
le facteur d'enchantement de `src/items/enchant.rs`. `stats.rs` n'importe **que** `super::constants`,
`crate::entity_ai::{Tuned, TunedF}` et `crate::items::enchant`.

### 4.1 Les dix lignes de variantes

| `Variant` | Armure | Dégâts | PV | Fichier |
|---|---|---|---|---|
| `None` | `difficulty * 1` | `+0` | inchangés | `Monster.java:243-252` |
| `Chief` | `difficulty * 2` | `+1` | `* 1.5` | `raider/barbarians/EntityChiefBarbarianRaider.java:33-37` |
| `AmazonChief` | `difficulty * 4` | `+1` | `* 1.5` | `raider/amazons/EntityAmazonChiefRaider.java:33-37` |
| `Pharao` | `difficulty * 2` | `+1` | `* 4.5` | `raider/egyptians/EntityPharaoRaider.java:33-37` |
| `NorsemenChief` | `difficulty * 2 + 15` | `+1` | inchangés | `raider/norsemen/EntityNorsemenChiefRaider.java:38-42` |
| `PirateCaptain` | `-1` | `+2` | `* 1.3` | `raider/pirates/EntityCaptainPirateRaider.java:32-35` |
| `DrownedCaptain` | `-1` | `+0` | `* 2.0` | `raider/drownedpirates/EntityDrownedCaptainPirateRaider.java:33-36` |
| `Drowned` | `0.25` | `+0` | `* 1.5` | `raider/drownedpirates/EntityDrownedPirateRaider.java:32-34` (et `EntityDrownedArcherPirateRaider.java:35-37`, identique) |
| `Shieldmaiden` | `15` **posé** | `+0` | `/ 1.25` | `raider/norsemen/EntityShieldmaidenRaider.java:31-32` |
| `NorsemenArcher` | `difficulty * 1` | `+0` | `/ 1.25` | `raider/norsemen/EntityNorsemenArcherRaider.java:30` |

Trois détails que la table rend explicites et qu'un `if` en chaîne aurait laissés passer :
l'armure du capitaine pirate et du capitaine noyé est **négative** (`setBaseValue(-1)`), celle du noyé
est **0,25 quelle que soit la difficulté** (elle remplace `difficulty * 1`, elle ne s'y ajoute pas), et
celle de la shieldmaiden est **posée à 15** alors que le chef norse, lui, **ajoute** 15.

### 4.2 L'asymétrie raid / camp, mesurée et non lissée

`camp/norsemen/EntityShieldmaiden.java` et `camp/norsemen/EntityNorsemenArcher.java` **n'ont pas
d'`initStatsFor`** : ces deux raiders de camp tournent la règle de base, donc ils gardent leurs PV
entiers et leur armure de difficulté, là où leurs équivalents de raid coupent les PV. Mesure :
`grep -rl initStatsFor` rend 10 fichiers sous `raider/` et 8 sous `camp/`, et ces deux-là n'y figurent
pas (les huit overrides de camp restants sont les mêmes règles que côté raid).
`tests::the_camp_side_has_neither_the_health_cut_nor_the_fifteen_armour`
le vérifie ; c'est à T2 de porter la colonne `stat_variant` des 36 types, avec `Variant::None` pour ces
deux lignes de camp.

---

## 5. Les tests : 61

`grep -c '^#\[test\]' tests.rs` = **61**, tous verts, sans partie en cours (aucun `FakeHost`, aucun
`mod_api`, aucun niveau).

| Groupe | Nb | Ce qui est vérifié |
|---|---:|---|
| Les 38 constantes | 12 | compte, unicité, ordre du fichier, `source` de chacune, les deux produits, les valeurs du brief, l'échelle de priorités, les deux 1.2 distincts |
| PV | 4 | plancher 10 (0, -1, -1000, `i32::MIN`), +0,025 par niveau, monotonie sur 2000 niveaux, `* difficulty` sans plancher |
| Dégâts | 7 | base 2,0, troncature de la division entière, plateau à 3 pas dès 1200, plateau = `2 + 3d` à trois difficultés, saut d'un cran, difficulté 0, borne de l'attribut à 20 |
| Vitesse et portée | 3 | changement **exact** à 2,4 (2,399 / 2,4 / le f64 juste en dessous), ratio 1,2, portée 70 |
| Armure | 1 | `difficulty * 1` |
| Plancher d'environnement | 6 | 0,2 à difficulté 0, 0,6 dès 4, aucun plancher bas, refus strict à la frontière, deux cas par difficulté, raider blessé immunisé |
| Dégâts mis à l'échelle | 6 | facteur d'enchantement délégué, 3 % des PV max par point, jamais de baisse, seuls 7 points montent, niveau 1 → ×1,2 et niveau 2 → ×1,4 |
| Les dix variantes | 17 | une ligne par variante, `source` valide, règle de base, les neuf overrides un par un, l'asymétrie camp, l'ordre des trois écritures, composition sur la règle de base |
| `spawn_stats` | 5 | les deux passes dans l'ordre, le cas 10/1/2, le seuil de vitesse, un noyé à difficulté 4, la shieldmaiden à −20 % |

Les trois exigences nommées du brief sont couvertes mot pour mot :
`the_health_never_falls_below_ten` + `the_health_grows_by_a_quarter_point_per_raid_level`,
`the_damage_plateau_is_two_plus_three_times_the_difficulty`, `the_speed_changes_exactly_at_two_point_four`
(2,399 **et** 2,4, plus le voisin immédiat), `the_norsemen_chief_adds_fifteen_armour` (23 à difficulté 4),
`the_enchant_factor_is_the_one_the_enchant_module_carries` (1,2 et 1,4),
`the_environmental_floor_starts_at_zero_point_two` / `..._caps_at_zero_point_six`.

### 5.1 Deux tolérances, et pourquoi

- `1e-9` pour les produits de deux décimaux (`0.025`, `0.03`, `2.4`) : aucun n'est exact en binaire,
  et les derniers bits ne sont pas une règle.
- `1e-6` **uniquement** pour ce qui traverse le facteur d'enchantement : le vrai
  `Definition::damage_multiplier` rend un `f32`, donc le niveau 1 vaut `1.2000000476837158`, soit
  4,8e-8 au-dessus de 1,2. C'est la tolérance que `src/items/enchant.rs:541` s'applique à lui-même.

Partout ailleurs les comparaisons sont **exactes** : passer `0.25` à `0.2500001` doit casser un test.

---

## 6. Vérification

Aucun build lancé à l'aveugle. `src/lib.rs` ne déclare pas encore `entity_mobs` (et
`src/entity_mobs/mod.rs` est le stub du répartiteur), donc `port-check` ne peut pas voir ces fichiers
tant que l'orchestrateur n'a pas posé les deux déclarations. J'ai donc compilé les **fichiers réels**,
tels quels, dans un crate jetable qui ne fournit que ce que le vrai crate fournit ailleurs :

```sh
# crate /tmp/t1-check : Tuned/TunedF (copie de src/entity_ai/facts.rs:40-90) et
# RAIDER_DAMAGE.damage_multiplier (même formule que src/items/enchant.rs:254-256),
# puis #[path = ".../src/entity_mobs/{constants,stats,tests}.rs"]
flock -w 1800 /home/zaccou/.port-build.lock -c \
  'cd /tmp/t1-check && cargo test -j 2 && cargo clippy --all-targets'
```

Résultat : `61 passed; 0 failed`, **clippy 0 avertissement**, `cargo fmt -- --check` propre, puis le
crate jetable et sa copie ont été supprimés (`/tmp/t1-check` et `workspace/.t1-check`).

**Ce que l'orchestrateur doit ajouter** pour que T1 entre dans le build du port :

```rust
// src/lib.rs, à côté de `pub mod entity;`
pub mod entity_mobs;

// src/entity_mobs/mod.rs, qui remplace le stub d'une ligne `pub mod ;`
pub mod constants;
pub mod stats;

#[cfg(test)]
mod tests;
```

`port-check entity_mobs` au moment du dépôt rend **ROUGE**, pour des raisons **hors de ce dossier**, et
l'erreur a changé entre deux appels — symptôme de plusieurs agents qui écrivent en même temps :

| Appel | Erreur rendue |
|---|---|
| 1er | `error[E0061]: this method takes 2 arguments but 0 arguments were supplied` → `src/citizens/state.rs:643` |
| 2e et 3e | `error[E0432]: unresolved import \`horizon_mod_api\`` → `src/jobs/nbt.rs:41` |

Mes trois fichiers ne sont pas encore atteignables depuis `src/lib.rs` (le module n'y est pas déclaré),
donc **aucune de ces deux erreurs ne les concerne** et `port-check` ne peut pas les exercer avant la
pose des déclarations. Ils sont vérifiés par le crate jetable ci-dessus : 61/61 verts, clippy 0,
`fmt --check` propre. Après la pose des deux déclarations, `port-check entity_mobs` exécutera les 61
tests, et il faudra qu'il soit vert **hors** rouge d'un autre dossier.

---

## 7. Ce que T1 n'écrit pas, et qui appartient à T4

Ces champs de `AbstractEntityMinecoloniesRaider` sont sur le chemin des dégâts mais **dans T4**, qui
les déclarera : je ne les ai pas écrits, pour ne pas lui en poser une copie à côté.

| Champ | Valeur | Source |
|---|---|---|
| `invulTime` (Monster et Raider) | `2 * 20` | `Monster:56`, `Raider:114` |
| `collisionCounter` / `COLL_THRESHOLD` | `50`, `+3` par poussée | `Monster:66-71`, `:122-151` |
| `MIN_THORNS_DAMAGE` | `30` | `Raider:59` |
| `THORNS_CHANCE` | `5` (1 sur 5) | `Raider:64` |
| `ENV_DAMAGE_COOLDOWN` | `30` ticks | `Raider:74` |
| `COLONY_SET_RAIDED_CHANCE` | `20` (1 sur 20) | `Raider:69` |
| l'immunité temporaire au spawn | `true` puis coupée en `PROGRESSING` | `Raider:124`, `RaiderWalkAI.java:74` |

Idem pour `MOB_ATTACK_DAMAGE` lui-même : T1 en porte la **valeur** (2,0 / 1,0 / 20) mais pas la
déclaration d'attribut, qui est un acte d'enregistrement (`Registrar::declare_attribute` +
`widen_attribute_bounds`, `GAP_RAIDS.md` §4.0) et non une constante.

## 8. Rien dans `MANQUANT.md`

T1 n'a **aucun** manque d'API : il n'appelle pas le SDK du tout. `GAP_RAIDS.md` §4.2 l'annonçait
(« Manquantes : aucune ») et c'est confirmé par la mesure — `stats.rs` importe deux modules du port
et rien d'autre. Le `MANQUANT.md` du dossier `entity_mobs` reste donc à écrire par une tranche qui
touchera le host (T3, M-1/M-2).
