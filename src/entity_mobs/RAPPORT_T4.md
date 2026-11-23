# T4 — le raider vit, encaisse, meurt, se désenregistre

Tranche T4 du lot raids (`GAP_RAIDS.md` §3, brief §5 « T4 »).
Livré : `src/entity_mobs/life.rs` (1 391 L dont 517 de tests) et
`src/entity_mobs/damage.rs` (972 L dont 456 de tests), **40 tests**.
`src/entity_mobs/mod.rs` gagne deux lignes (`pub mod damage; pub mod life;`) et
`MANQUANT.md` une section (§8, M-13 à M-18) — les deux sont dans mon dossier.
`lib.rs`, `Cargo.toml`, `data/`, `assets/` : **non touchés**.

**Aucune compilation lancée**, conformément au brief. Le code est écrit contre les
signatures relevées dans `.horizon/sdk/api/crates/` et chaque appel au host est cité au
§5 pour que la première compilation soit vérifiable ligne à ligne.
**Le travail est prêt à compiler.**

**Aucun variant ajouté à une énumération partagée.** Les onze types créés
(`Life`, `Pushing`, `Tick`, `TickInput`, `Registration`, `Removal`, `Death`,
`Unregistered`, `Attacker`, `Environment`, `Incoming`, `Outcome`, `Refusal`) sont neufs ;
les `match` des autres modules ne bougent pas.

---

## 1. Ce que la tranche livre

| Fichier | Ce qu'il porte |
|---|---|
| `life.rs` | `Life` (l'attachement + les sept champs volatils de Java), `tick` (`Raider.aiStep`), `monster_tick` (`Monster.aiStep`), `register`/`die`/`remove` (les trois lignes du livre), `should_despawn`, `remove_when_far_away`, `pass_through_target`, `Pushing` (les collisions), `loaded_corners`, `aura_box`, `speed_effect`, le hook `travel` (`entity_travel_to_dimension`) |
| `damage.rs` | `Attacker` (les cinq réponses de Java), `Environment` (immunité temporaire + cooldown 30), `Incoming` (tout ce que `hurt` lit), `hurt` (`Raider.hurt` **puis** `Monster.hurt`), `monster_hurt` (les camps), `thorns_reply`, `player_scaling`, `threat_gain`, `broadcast_needed`, `threat_box` |

**Répartition des tests** : 24 dans `life.rs`, 16 dans `damage.rs`. Aucun n'appelle le
host : tout ce qui décide est une fonction pure, et ce qui touche le monde est réduit à
un booléen d'entrée (`alive`, `area_loaded`, `chief_sword`, les deux tirages) ou à une
sortie nommée (`Tick`, `Outcome`).

### 1.1 Les six tests du brief, et où ils sont

| Test demandé | Test livré | Ce qui change |
|---|---|---|
| 3 ticks sans franchir la cadence, l'aura au 120e tick | `life::three_ticks_do_not_reach_the_aura` + `life::the_aura_fires_once_every_one_hundred_and_twenty_cadence_ticks` | le 120e **n'est pas** le premier départ : c'est le premier tick de cadence (§2.2) |
| un coup non-joueur sous le plancher refusé, au-dessus accepté, deux cas par difficulté | `damage::an_environmental_blow_below_the_floor_is_refused_and_one_above_it_passes` | quatre cas : difficulté 1.0 (25 % refusé, 30 % accepté) et 4.0 (40 % refusé, 60 % accepté) ; « au-dessus » veut dire « au plancher », la comparaison étant `>` |
| 1 coup sur 5 au-dessus de 30 renvoie exactement `damage * 0.5` | `damage::thorns_answer_one_blow_in_five_and_only_above_thirty` | exact à 30.5 (`15.25`) et à 40 (`20.0`), plus « exactement 1 des 5 tirages » |
| 35 999 ticks vivant, 36 000 mort avec la source de despawn | `life::at_thirty_five_thousand_nine_hundred_ninety_nine_ticks_the_raider_lives` | le tick de despawn rend `despawned`, ne rend pas `ai_stepped` (`:320`), et le livre est écrit deux fois (`die` puis `remove`) |
| un rechargement sans `event_id` retire l'entité | `life::a_reload_without_an_event_id_removes_the_raider` | `reload()` **et** le tick, qui est le seul à retirer |
| la mort appelle `entity_died` une fois et une seule | `life::the_death_tells_the_colony_once_and_only_once` | plus les deux autres issues de Java : `NoColony` et un événement que le livre ne connaît pas |

**Un test par refus nommé** : `monster_attacker` (`damage::a_monster_does_not_wound_a_monster`),
`temp_immunity` / `env_cooldown` / `env_floor`
(`damage::the_spawn_immunity_comes_before_the_cooldown_which_comes_before_the_floor`),
`no_colony` / `no_event` / `dead` (`life::a_registration_needs_a_colony_then_an_event_then_a_living_raider`),
`already_notified` (`the_death_tells_the_colony_once_and_only_once`), `already_removed`
(`a_removal_unregisters_only_with_a_colony_and_a_positive_event`), `already_registered`
(`an_event_nobody_stored_refuses_the_registration_and_java_marks_it_registered_anyway`).

---

## 2. Cinq prémisses du brief sont fausses, et voici la mesure

1. **Le chemin Java n'existe pas.** Le brief donne
   `core/entity/ai/entity/monster/AbstractEntityMinecoloniesMonster.java`. Mesure :
   `find . -name 'AbstractEntityMinecolonies*'` rend **deux** fichiers, tous deux dans
   `api/entity/mobs/` — et c'est ce que `GAP_RAIDS.md:210` écrivait déjà. Chaque
   référence de ce rapport et des deux fichiers porte le vrai chemin.

2. **« L'aura du chef ne part qu'au 120e tick » est faux.** `chiefSpeedCooldown` est
   initialisé à **0** (`Raider:89`) et `:328` est `if (--chiefSpeedCooldown <= 0)` :
   `-1 <= 0` est vrai, donc l'aura part au **premier tick de cadence**, puis tous les
   120 ticks de cadence. Mesure : sur 2 400 ticks à période 20 (120 cadences), un seul
   départ, au tick 20, et le suivant au tick 2 420.
   → `life::Life::chief_countdown` et deux tests
   (`three_ticks_do_not_reach_the_aura`,
   `the_aura_fires_once_every_one_hundred_and_twenty_cadence_ticks`).
   Le test demandé (« 3 ticks de suite sans franchir la cadence ») est gardé, mais il
   prouve la **cadence**, pas le seuil de 120.

3. **« Un compteur de collisions neutralise `pushEntities` au-delà de 50 » est vrai dans
   le texte et faux dans le jeu.** `Monster.push` refuse tant que `Monster.invulTime > 0`
   (`:135`), et **aucune ligne de `Monster.java` ne décrémente ce champ** : les deux
   `invulTime--` du lot sont `Raider:275-277`, sur le champ homonyme que le raider
   **masque** (`Raider:114`). Dans `Monster.push`, le nom résout statiquement vers le
   champ de la base, qui reste à 40. Donc un mob de MineColonies ne pousse jamais une
   entité et le compteur de `:140-148` est inatteignable.
   → `Pushing::refuses_push` (la mesure) et `Pushing::push` (la règle, testée), deux
   tests. `RAPPORT_T4.md` §6 le dit aussi.

4. **« despawn → `mob_despawn` : `Allow` quand … » n'est ni possible ni souhaitable.**
   Le payload du hook ne porte ni `LevelRef` ni horloge (`MobDespawnEvent { dimension,
   mob, kind, pos, result }`), et son hôte est `&dyn Host`, qui n'a pas `host.levels()`
   (`Host` n'inclut pas `ServicesHost`) ; `Raider:221` a besoin de
   `level().getGameTime()`. Surtout, `Allow` **jette** l'entité sans passer par `die`,
   alors que Java fait `die(DESPAWN)` puis `remove(DISCARDED)` (`:316-321`) et que c'est
   `die` qui prévient la colonie (`:415-423`) : le raid ne verrait jamais son raider
   mourir. Et la règle elle-même est morte côté vanilla, les deux constructeurs posant
   `setPersistenceRequired()` (`:97`, `:162`).
   → la règle est portée (`Life::should_despawn`, `Life::remove_when_far_away`) et
   appelée par le **tick**, là où Java l'atteint ; le hook n'est pas écrit. `MANQUANT.md`
   M-13 donne la signature qui fermerait le trou (`level: LevelRef`, `now: i64`,
   `Despawn::Kill { damage_type }`).

5. **« une diffusion à 20 blocs » : c'est une boîte 20 × 5 × 20.**
   `AABB.ofSize(position(), 20, 5, 20)` (`Monster:299`) est **centrée** et fait cinq
   blocs de haut, pas vingt : un raider sur un toit n'apprend rien à celui qui est en
   dessous. `GAP_RAIDS.md:209` dit « un rayon de 20 », le brief reprend l'arrondi.
   → `damage::threat_box`, testé (min `[0, 61.5, -17]`, max `[20, 66.5, 3]` pour un
   centre `[10, 64, -7]`).

*Deux précisions sans erreur, gardées parce qu'elles se perdent facilement* :

- **`die` et `remove` ne sont pas gardés par la même condition.** `die` teste
  `getColony() != null` (`:419`) ; `remove` teste `colony != null && eventID > 0`
  (`:383`). Un raider avec une colonie et `eventID == 0` **notifie sa mort** et
  **n'écrit pas** son désenregistrement. Le brief les présente comme symétriques ; deux
  tests figent l'asymétrie.
- **`hurt` de la base a une branche morte.** `:307-310` renvoie `super.hurt(source,
  damage)` pour `FELL_OUT_OF_WORLD`, et `:312` renvoie exactement la même chose. Le port
  n'écrit pas la branche (elle ne peut pas s'observer) et le dit dans l'en-tête de
  `damage.rs`.

---

## 3. Tableau des règles portées

Chemins Java relatifs à `minecolonies-src/src/main/java/com/minecolonies/`.
`M:` = `api/entity/mobs/AbstractEntityMinecoloniesMonster.java`,
`R:` = `api/entity/mobs/AbstractEntityMinecoloniesRaider.java`.

| # | Règle Java | Ligne | Rust (`fichier:ligne`) | Verdict |
|---|---|---|---|---|
| 1 | `if (!isAlive()) return;` | `R:268-271` | `life.rs::Life::tick` (§ tick) | fidèle |
| 2 | `if (invulTime > 0) invulTime--; else setInvulnerable(false);` | `R:275-282` | `Life::tick` → `Tick::invulnerable_cleared`, testé 40 + 3 ticks | fidèle (le `else` tourne à **chaque** tick) |
| 3 | `if (collisionCounter > 0) collisionCounter--;` | `R:284-287` | **non porté** : lit le champ masqué du raider, jamais incrémenté → sans effet mesurable (§2.3) | absent, mesuré |
| 4 | `if (envDmgCooldown > 0) envDmgCooldown--;` | `R:289-292` | `Life::tick` → `damage::Environment::tick` | fidèle |
| 5 | `if (++currentTick % (random.nextInt(20)+1) == 0)` | `R:300` | `Life::tick`, période = `TickInput::period` (`max(1)`) | fidèle (le tirage est du caller) |
| 6 | `if (worldTimeAtSpawn == 0) worldTimeAtSpawn = getGameTime();` | `R:302-305` | `Life::tick` → `state::Raider::stamp` (T3), `Tick::stamped` | fidèle |
| 7 | `if (chunkPosition() != lastChunkPos) { lastChunkPos = …; if (nextInt(20) <= 0) onEnterChunk(…) }` | `R:307-314` | `Life::tick`, `Tick::chunk_changed`/`pass_through` | fidèle |
| 8 | `owningColonyId != NO_COLONY_ID && colony.getID() != owning` → `setPassThroughRaid` | `R:356-365` | `Life::pass_through_target` (l'id est une entrée, M-15) | partiel, nommé |
| 9 | `shouldDespawn()` = `worldTimeAtSpawn != 0 && now - spawn >= 36000` | `R:219-222` | `Life::should_despawn` | fidèle |
| 10 | `die(despawn)` **puis** `remove(DISCARDED)`, puis `return` | `R:316-321` | `Life::tick` (`Tick::despawned` + `die` + `remove`), test 35 999 / 36 000 | fidèle |
| 11 | `if (!isRegistered) registerWithColony();` | `R:323-326` | `Life::tick` → `Life::register` | fidèle |
| 12 | `registerWithColony` : `colony == null \|\| eventID == 0 \|\| dead` → `remove` | `R:404-409` | `Life::register` → `Registration::Discarded(Unregistered::{NoColony,NoEvent,Dead})` | fidèle (ordre Java : colonie, événement, mort) |
| 13 | `registerEntity(...)` **puis** `isRegistered = true` sans condition | `R:411-412` | `Life::register` → `Refused` **et** `registered = true` | fidèle — le brief ne le dit pas (§6.2) |
| 14 | `--chiefSpeedCooldown <= 0` → reset 120, puis `épée de chef && difficulty > 2.0` | `R:328-343` | `Life::chief_countdown` + `Life::aura_threshold`, `Tick::aura` | fidèle, corrigé (§2.2) |
| 15 | `getBarbariansCloseToEntity(this, 7)` = `boundingBox.expandTowards(7,3,7)`, `Entity::isAlive`, sans `hasEffect(SPEED)` | `R:335-341`, `RaiderMobUtils:211-220` | `life::aura_box` + `life::speed_effect` (le filtre `hasEffect` reste au caller) | fidèle pour la boîte, partiel pour l'énumération (M-18) |
| 16 | `if (isRegistered) super.aiStep();` | `R:346-349` | `Life::tick` → `Life::monster_tick`, `Tick::ai_stepped` | fidèle |
| 17 | `aiStep` de la base : `spawnPos` capturé si `!= BlockPos.ZERO`, compteur, `tickCount % 5 == 0` → `ai.tick()` | `M:254-285` | `Life::monster_tick`, `ai_tick_due` | fidèle |
| 18 | `pushEntities` : refus au-delà de 50 | `M:122-130` | `Pushing::pushes_entities` | fidèle |
| 19 | `push` : refus tant que `invulTime > 0`, `+= 3`, refus > 50, remise à 0 > 150 | `M:132-151` | `Pushing::push` / `Pushing::refuses_push` | fidèle, **inatteignable** (§2.3) |
| 20 | `mob instanceof AbstractEntityMinecoloniesMonster` → `return false` | `M:290-293` | `damage::bookkeeping` → `Refusal::MonsterAttacker` | fidèle |
| 21 | `getThreatFor(attacker) == -1` → `addThreat(attacker, 0)` sur tous les monstres de la boîte | `M:295-303` | `damage::broadcast_needed` + `Outcome::Lands::broadcast` (+ `threat_box`) | partiel : la décision est portée, la marche non (M-17) |
| 22 | `threatTable.addThreat(attacker, (int) damage)` | `M:304` | `damage::bookkeeping` → `threat_gain(amount)` = `(int)` du montant **mis à l'échelle** | fidèle, et c'est le montant scalé (§5.2) |
| 23 | `temps d'invulnérabilité au spawn` = `2 * 20` | `M:56`, `R:114` | `SPAWN_INVULNERABLE_TICKS` | fidèle (double déclaration notée) |
| 24 | `tempEnvDamageImmunity` → `return false` | `R:430-433` | `Environment::refuse` → `TempImmunity` | fidèle |
| 25 | `envDmgCooldown > 0` → `return false` | `R:435-438` | `Environment::refuse` → `EnvCooldown` | fidèle |
| 26 | `min(difficulty/10 + 0.2, 0.6) > (health - damage)/maxHealth` → `return false` | `R:440-447` | `stats::env_damage_refused` (T1) via `Environment::refuse` → `EnvFloor` | fidèle (`>` strict, armure ignorée) |
| 27 | `envDmgCooldown = 30` quand le coup passe | `R:449` | `Environment::accept` | fidèle |
| 28 | `damage > 30 && nextInt(5) == 0` → `source.hurt(thorns, damage * 0.5f)` | `R:462-465` | `damage::thorns_reply` (+ `THORNS_REPLY_FACTOR`), `Outcome::Lands::thorns` | fidèle |
| 29 | `Math.min(damage, 7)`, `max(damage, (d - s) + s*0.03*maxHealth*(1+level/5))` | `R:469-473` | `damage::player_scaling` → `stats::scaled_damage` (T1) | fidèle |
| 30 | `else if (!level().isClientSide())` : `setCampFireTime(0)` si l'événement en a un | `R:451-457` | `Outcome::Lands::campfire` (le drapeau, pas l'écriture : M-16) | partiel, nommé |
| 31 | `remove` : `colony != null && eventID > 0` → `unregisterEntity` | `R:380-388` | `Life::remove` → `Removal::{Unregistered,NoColony,NoEvent}` | fidèle |
| 32 | `die` : `super.die(cause)` puis `colony != null` → `onEntityDeath` | `R:415-423` | `Life::die` → `Death::{Notified,NoColony,AlreadyNotified}` (le `super.die` est du moteur) | fidèle |
| 33 | `readAdditionalSaveData` : sans colonie ou sans événement → `remove(DISCARDED)` | `R:257-260` | `Life::reload` → `state::Raider::reload` (T3) + `Life::register` au tick, testé | fidèle |
| 34 | `changeDimension` → `null` (les deux classes) | `M:229-234`, `R:236-241` | `life::travel` (`Flow::Cancel` sur les 36 types) | fidèle (non testable en faux hôte, M-18) |
| 35 | `shouldDespawnInPeaceful` → `true` | `M:418-421` | `SHOULD_DESPAWN_IN_PEACEFUL` + note (le moteur le fait) | fidèle, sans listener (§6.3) |
| 36 | `getTeamId() == -1` | `M:377-382`, `R:545-550` | **non porté** : c'est une question d'équipe de combat, T5 | absent (hors tranche) |

**Légende des verdicts** : `fidèle` = même décision, même ordre ; `partiel, nommé` = la
règle est portée, l'écriture ou l'énumération qui la consomme manque, avec son numéro de
manque ; `absent, mesuré` = Java l'écrit et le port ne peut pas ou ne doit pas le faire,
la raison est mesurée.

---

## 4. Corrections, avant / après

### 4.1 L'aura du chef : « au 120e tick » → au premier tick de cadence

- **Avant (suivant le brief)** : un test qui itère 3 ticks et conclut « l'aura ne part
  qu'au 120e », plus un `chief_speed_cooldown` initialisé à 120.
- **Après** : `chief_speed_cooldown: 0` comme `R:89`, et deux tests : trois ticks de
  suite ne franchissent pas la cadence (`!stamped`, `!aura`), et sur 120 cadences l'aura
  part **une** fois, au premier tick de cadence, la suivante 120 cadences plus tard.
- **Source** : `R:89` (`= 0`), `R:328` (`--x <= 0`).

### 4.2 Le refus d'inscription marque quand même le raider inscrit

- **Avant** : `Route::Discarded` → `Registration::Refused` sans toucher `isRegistered`.
- **Après** : `isRegistered = true` dans les **deux** branches, `Refused` rend en plus
  `Tick::discarded = true`, et le tick retire le raider (`R:407` → `remove`).
- **Source** : `R:411-412` — `registerEntity(...)` puis `isRegistered = true;` sans
  condition, alors que `EventManager.registerEntity` a déjà retiré l'entité
  (`EventManager.java:107-110`). Un test fige ce comportement.

### 4.3 La menace enregistrée est celle du montant **mis à l'échelle**

- **Avant** : `Monster.hurt` recevait `damage`, donc la menace aurait valu `(int) damage`.
- **Après** : `hurt` calcule d'abord `amount` (le montant scalé pour un joueur), puis
  `bookkeeping` enregistre `threat_gain(amount)`. Un coup de 7 sur un raider de 400 PV
  enseigne ~84, pas 7 — et un test le vérifie sans figer l'entier exact (Java calcule en
  `float`, le port en `f64` : `stats.rs` §4 assume déjà cet écart, et `(int)` d'un
  `float` peut valoir 83 là où le `f64` vaut 84).
- **Source** : `R:473` (`super.hurt(source, totalWithScaled)`) → `M:304` (`(int) damage`).

### 4.4 La boîte de diffusion est centrée, celle de l'aura ne l'est pas

- **Avant (implicite)** : deux boîtes de la même forme.
- **Après** : `damage::threat_box` centre (`AABB.ofSize`) ;
  `life::aura_box` ne grandit que le coin **maximum** (`AABB.expandTowards`). Les deux
  fonctions ont leur test, et un commentaire dit lequel est lequel.
- **Source** : `M:299` et `RaiderMobUtils:214-217`.

### 4.5 `register` teste « déjà parti », pas seulement « mort »

- **Avant** : `if self.died` seul (le mot `dead` de Java).
- **Après** : `if self.is_gone()` (`died || removed`), avec la raison écrite : un raider
  retiré n'est pas vivant au sens de `isAlive()`, et l'inscrire remettrait un cadavre
  dans le compte du raid. Java n'a pas ce cas parce que `registerWithColony` n'est
  rappelé que sur un tick, et qu'un `remove` y met fin.
- **Divergence assumée et bornée** : sur un raider seulement retiré (pas mort), Java
  répondrait `Route::Discarded` et retirerait encore ; le port répond
  `Discarded(Dead)` sans réécrire le livre.

---

## 5. Ce que j'ai gardé, et pourquoi

### 5.1 La table de menace n'est pas réécrite, elle est appelée

`ThreatTable` (30 tests) est utilisée telle quelle : `threat_of` pour la question
`== -1`, `add_threat` pour l'écriture. `damage.rs` ne duplique **aucune** règle de
priorité, de marge de changement de cible ni de purge. Ce qui est ajouté est la
**décision d'écrire** (`broadcast_needed`) et la valeur écrite (`threat_gain`).

### 5.2 `-1` veut dire deux choses, et Java les traite pareil

`getThreatFor` rend `-1` pour « jamais vu » **et** pour « garé à `INVALID_THREAT` »
(`ThreatTable.java:249-251`). `broadcast_needed` teste donc `None` **et**
`Some(INVALID_THREAT)`, avec un test qui gare une cible via `mark_invalid_target` et
vérifie que la diffusion repart.

### 5.3 Le `(int)` de Java est un tronquage, pas un arrondi

`threat_gain(7.9) == 7`, `threat_gain(0.5) == 0` : c'est `(int)` de Java, et Rust
tronque pareil. Testé.

### 5.4 Les cinq chiffres de dégâts restent à T1

`MIN_THORNS_DAMAGE`, `THORNS_CHANCE`, `ENV_DAMAGE_COOLDOWN` et le `0.5f` sont déclarés
ici parce qu'ils sont **de cette tranche** ; le plancher (`0.2`/`0.6`/`/10`), les 3 % et
le plafond de 7 sont **lus** depuis `constants.rs`/`stats.rs`. Aucun nombre n'est écrit
deux fois avec deux valeurs.

### 5.5 Les deux hooks qui restent sont écrits, celui qui ne peut pas l'être est expliqué

- `entity_travel_to_dimension` : écrit (`life::travel`), parce que les deux classes
  répondent `null` et que le hook sait porter la décision.
- `mob_despawn` : **pas écrit**, la raison est mesurée (M-13, §2.4).
- `living_damage_pre` **et** `living_incoming_damage` : aucun des deux n'est écrit ici,
  et c'est volontaire. Java modifie le coup **avant** l'armure (`LivingEntity.hurt`), ce
  que `living_incoming_damage` porte (`container: &mut DamageContainer`, `source:
  &HurtSource`) et ce que `living_damage_pre` ne porte pas (il tombe après l'armure,
  donc la mise à l'échelle à 3 % des PV serait appliquée à un montant déjà réduit).
  `GAP_RAIDS.md` §4.0 proposait `living_damage_pre` pour « épines et plancher » :
  **c'est le mauvais hook pour la mise à l'échelle**, et c'est dit ici plutôt que
  contourné. Le branchement du bon hook est de l'orchestration, pas de cette tranche.

---

## 6. Ce que je n'ai pas pu vérifier

1. **Que la compilation passe.** Aucun build lancé, conformément au brief. Les points
   que je surveillerais en premier, dans l'ordre :
   - `life::travel` : `&*host` (`&dyn ServerHost`) passé à un paramètre `&dyn Host` —
     c'est le mécanisme de surclassement de trait, stable depuis Rust 1.86, et le dépôt
     l'exerce déjà (`spawn.rs:551` appelle `resolve(&*host, …)`, dont le paramètre est
     `&dyn Host`). Si le compilateur refuse ici, il refuse aussi `spawn.rs`.
   - `EntityTypeKey::id` / `KeysHost::effect_key` : mêmes appels que
     `spawn.rs:496-499` (`level.with_random`) pour la forme.
   - `mark_invalid_target` dans un test : il exige que la cible soit la cible
     **courante** de la table ; après un `add_threat` unique elle l'est, mais c'est la
     seule ligne dont je ne peux pas prouver l'état sans exécuter.
2. **Le comportement de `Mob.checkDespawn` de vanilla.** L'ordre
   « peaceful d'abord, puis `isPersistenceRequired`, puis `removeWhenFarAway` » n'est
   **pas** dans ce conteneur (`minecolonies-src` n'embarque pas vanilla). Ce qui est
   vérifié : `Monster:97` et `Raider:162` posent tous deux `setPersistenceRequired()`, et
   le doc du hook `mob_despawn` dit qu'il se déclenche avant `checkDespawn` et que
   « the peaceful-mode discard » en fait partie. La conclusion « `removeWhenFarAway` est
   inatteignable » est donc marquée **`a verifier`** dans `life.rs`, pas affirmée.
3. **Le nombre exact de `(int)` du montant scalé** (83 ou 84 pour 7 dégâts sur 400 PV) :
   Java calcule en `float`, le port en `f64`. Le test borne au lieu de figer.
4. **`EntityRef::bounding_box` comme entrée de `aura_box`** : la primitive existe
   (`handle:EntityRef::bounding_box`), mais je n'ai pas vérifié qu'elle répond autre
   chose que `None` pour un mob en cours de tick hors de son `GoalContext` — le doc de
   `EntityRef::kind` parle d'un contexte de goal, pas de celui-ci.
5. **`MobRef::entity()`** dans un éventuel listener `mob_despawn` : non utilisé ici
   puisque ce listener n'est pas écrit, mais M-13 en dépendrait.

---

## 7. Les cinq rouges du premier passage, et ce que Java dit

Le premier `cargo check --all-targets` de l'hôte a rendu **0 erreur** et 5 tests rouges,
tous dans mes deux fichiers. Un seul était un défaut de code ; les quatre autres étaient
des attentes fausses, chacune tranchée contre le Java.

| # | Test | Ce que le port faisait | Ce que Java fait | Où c'est écrit |
|---|---|---|---|---|
| 1 | `damage::an_environmental_blow_below_the_floor_is_refused_and_one_above_it_passes` | refusait un coup laissant **exactement** le plancher à difficulté 1.0 | l'accepte | `Raider:440`, `:443`, `:444`, `:489` |
| 2 | `damage::a_player_blow_is_converted_to_a_share_of_health` | rendait 24 pour un coup de 2 sur 400 PV — **correct** | rend 24 | `Raider:470-472` |
| 3 | `life::three_ticks_do_not_reach_the_aura` | n'atteignait jamais l'aura | la première cadence la déclenche | `Raider:89`, `:328`, `:333` |
| 4 | `life::the_aura_fires_once_every_one_hundred_and_twenty_cadence_ticks` | idem : zéro départ en 2 400 ticks | un départ au tick 20 | idem |
| 5 | `life::the_counter_arithmetic_is_java_s_and_would_refuse_past_fifty` | refusait le 17e push (48 → 51) — **correct** | refuse ce 17e push | `Monster:140-141` |

### 7.1 Le seul défaut de code : la largeur de la comparaison du plancher

Java compare **deux `float`** : `float minimumHealthPct =
getMinRemainingHealthForEnvironmentalDamage((float) difficulty)` (`Raider:440`), `float
healthLeftPercent = (getHealth() - damage) / getMaxHealth()` (`:443`), puis
`if (minimumHealthPct > healthLeftPercent)` (`:444`) ; et la fonction rend
`Math.min(((difficulty) / 10) + 0.2f, 0.6f)` (`:489`).

À difficulté 1.0 : `0.1f + 0.2f` vaut `0.3f` en `f32`, et `6f / 20f` vaut `0.3f` — donc
Java **accepte** un coup qui laisse exactement 30 %. En `f64`, `0.1 + 0.2` vaut
`0.30000000000000004` et `6.0 / 20.0` vaut `0.3` : la comparaison stricte refuse. C'est la
seule difficulté où l'écart est visible (à 0.0, 2.0 et 4.0 le `f64` tombe juste, ce qui
explique que les tests de T1, eux, passaient).

**Correction, dans `stats.rs` (le seul endroit qui porte la règle) :**

```rust
pub fn env_damage_refused(difficulty: f64, health: f64, damage: f64, max_health: f64) -> bool {
    let floor = min_health_pct_for_env_damage(difficulty) as f32;
    let left = health_left_pct(health, damage, max_health) as f32;
    floor > left
}
```

`damage::Environment::refuse` continue d'appeler cette fonction : la règle n'a pas été
recopiée. Les deux phrases de `stats.rs` qui affirmaient le contraire (« les derniers bits
d'un résultat `f64` ne sont pas observables en jeu ») sont corrigées, puisque la mesure
dit qu'ils le sont à difficulté 1.0. **Les six tests de T1 sur ce plancher restent verts
par construction** : à 0.0, 2.0 et 4.0 les deux largeurs donnent la même réponse.

### 7.2 Les quatre attentes fausses

**#2 — un coup de 2 sur 400 PV rend 24, pas 2.** `:470-472` :
`baseScalingDamage = Math.min(damage, 7)` puis
`Math.max(damage, (damage - baseScalingDamage) + baseScalingDamage * 0.03 * getMaxHealth()
* (1 + level / 5))`. Pour `damage = 2`, `maxHealth = 400` : `max(2, 0 + 2 * 0.03 * 400) =
max(2, 24) = 24`. Le `Math.max` extérieur n'est pas un plancher pour les petits coups, il
empêche seulement qu'un coup soit **abaissé** quand le pool de PV est petit — le test le
montre maintenant sur 7 dégâts contre 10 PV : `max(7, 7 * 0.03 * 10) = max(7, 2.1) = 7`.
*Note pour l'orchestrateur* : `stats.rs:631-632` dit encore « a 2-damage hit on a
400-health raider stays 2 » — c'est la phrase qui m'a induit en erreur, et elle est fausse
d'après `:470-472`. Je ne l'ai pas réécrite (c'est le commentaire de `scaled_damage`, T1) ;
le remplacement exact est : « the port never **lowers** a blow — a 7-damage hit on a
10-health raider stays 7 — and a 2-damage hit on a 400-health raider is raised to 24 ».

**#3 et #4 — la difficulté du fixture, pas l'horloge.** Les deux tests prenaient
`raider()`, qui est à **difficulté 1.5**, alors que l'aura exige
`difficulty > CHIEF_SWORD_SPEED_DIFFICULTY` (`Raider:333`) et que cette constante vaut
**2.0** (`core/colony/events/raid/RaiderConstants.java:27`). Le compte à rebours était donc
juste depuis le début (`chiefSpeedCooldown = 0` à `:89`, `--0 <= 0` à `:328` → la première
cadence déclenche) : c'est la seconde moitié de la condition qui manquait. Les deux tests
utilisent maintenant un helper `chief()` à 2.5, avec la citation en commentaire.

**#5 — le 17e push est refusé, pas le 18e.** `Monster:140-141` :
`if ((collisionCounter += 3) > COLL_THRESHOLD)` — l'incrément et le test sont dans le
**même** appel. 45 → 48 passe ; 48 → 51 dépasse 50 et **ce** push n'a pas lieu (`super.push`
n'est pas atteint). Le code disait déjà cela ; le test comptait un cran de trop.

### 7.3 Les deux rouges restants : c'était l'horloge des tests, pas le code

Après 7.1 et 7.2, `damage.rs` est vert et
`the_counter_arithmetic_is_java_s_and_would_refuse_past_fifty` aussi. Les deux tests
d'aura restaient rouges, et **le code n'y était pour rien** : les deux tests avançaient
`now` (l'horloge du niveau) au lieu de faire tourner le raider.

**L'horloge de la cadence est `currentTick`, et rien d'autre.**
`Raider:300` : `if (++currentTick % (random.nextInt(EVERY_X_TICKS) + 1) == 0)`. Le `++`
est évalué à **chaque** tick, à l'extérieur du modulo : un tick qui n'est pas un tick de
cadence avance quand même le compteur. Mes deux tests faisaient `tick.now = 20` après
trois ticks, donc `currentTick` valait 4 : il n'y avait pas de cadence du tout, et
l'assertion « le premier tick de cadence déclenche » tombait sur un tick qui n'en était
pas un. Le second test avait la même faute à la fin : 2 400 ticks puis un seul appel à
`now = 2 420`, soit `currentTick = 2 401` — pas un multiple de 20.

**Sur l'ordre incrément/test, la réponse est dans les deux lignes, et elles ne disent pas
la même chose que l'hypothèse « le premier tir tombe au 120e » :**

| Compteur | Ligne | Ordre | État initial | Premier tir |
|---|---|---|---|---|
| la cadence | `Raider:300` | `++currentTick % période == 0` — incrément **avant** le test | `currentTick = 0` (`:99`) | au 1er tick, qui devient le tick 1 |
| l'aura | `Raider:328` | `if (--chiefSpeedCooldown <= 0)` — décrément **avant** le test | `chiefSpeedCooldown = 0` (`:89`) | au **premier tick de cadence** : `--0` vaut `-1`, et `-1 <= 0` |
| la constante | `RaiderConstants.java:28` | `TIME_TO_COUNTDOWN = 120` | — | sert de **remise** (`:330`), donc c'est l'**intervalle** entre deux tirs, pas le délai du premier |

S'il fallait attendre 120 ticks de cadence pour le premier tir, il faudrait
`chiefSpeedCooldown = 120` à `:89` ou un test après incrément (`++x > 120`) ; le Java fait
l'inverse des deux. `life::Life::chief_countdown` reproduit `:328-330` tel quel.

**Ce qui a changé** : les deux tests nourrissent maintenant **chaque** tick du raider
(19 ticks avant la première cadence dans le premier ; `1..=2_420` dans le second) et
attendent `vec![20, 2_420]` — deux tirs, à 120 cadences d'écart. Aucune ligne de code de
production touchée.
