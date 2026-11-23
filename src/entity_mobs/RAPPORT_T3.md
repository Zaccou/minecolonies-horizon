# T3 — faire apparaître un raider

Tranche T3 du lot raids (`GAP_RAIDS.md` §3, brief `§5`).
Livré : `src/entity_mobs/spawn.rs` (975 L) et `src/entity_mobs/state.rs` (649 L), **28 tests**.
`src/entity_mobs/mod.rs` gagne deux lignes de déclaration (`pub mod spawn; pub mod state;`) —
c'est le seul fichier hors des deux miens que j'ai touché, et il est dans mon dossier. `lib.rs`,
`Cargo.toml`, `data/`, `assets/` : **non touchés**.

**Aucune compilation lancée**, conformément au brief : le code a été écrit contre les signatures
relevées dans `.horizon/sdk/surface.json` et `.horizon/sdk/api/crates/`, et chaque appel du host
est cité dans le tableau §5 pour que la première compilation soit vérifiable ligne à ligne.

---

## 1. Ce que la tranche livre

| Fichier | Ce qu'il porte |
|---|---|
| `state.rs` | `Raider` (les 5 faits), l'`AttachmentType<Raider>` `RAIDER` + son `AttachmentCodec`, `to_compound`/`from_compound` avec refus nommés, `Raider::reload` (le verdict de `:257-260`), `Raider::stamp` (`:302-305`) |
| `spawn.rs` | `spawn_raiders` (la spirale + l'adoption), `deviations`/`next_deviation`/`spawn_position`/`spawn_positions`, `attributes`/`stats_for`, `resolve`/`equip_living`/`equip_unspawned`, `finalize` (le hook), `RaidTarget`, les deux énumérations de refus |

28 tests, tous exécutables avec le faux hôte **actuel** sauf ceux que `MANQUANT.md` M-11 nomme :
17 dans `spawn.rs` (dont **4** qui passent réellement par `FakeHost` et couvrent 7 des 9 refus —
`NoLevel`, `ZeroCount`, `NoColony`, `NoEvent`, `NotARaidKind`, `NotFinite`, et un `SpawnRefused`
observé sur les `Call::Spawn` ; `Equipment` et `Attribute` demandent un faux `living`/`item_key`,
donc M-11), 11 dans `state.rs` (codec pur, sans hôte).

---

## 2. Tableau des règles portées, et leur ligne Java

Chemins Java relatifs à `minecolonies-src/src/main/java/com/minecolonies/`.

### 2.1 `RaiderMobUtils.spawn` — la spirale (`api/entity/mobs/RaiderMobUtils.java:108-148`)

| # | Règle Java | Ligne | Rust |
|---|---|---|---|
| 1 | garde `spawnLocation != null && entityToSpawn != null && world != null && numberOfSpawns > 0` | `:116` | `spawn.rs::spawn_raiders` — `NoLevel` / `ZeroCount` (les deux autres ne peuvent pas être nuls en Rust) |
| 2 | `spawnDeviationX = 0`, `spawnDeviationZ = 0` | `:118-119` | les deux mutables de `spawn_raiders` |
| 3 | `create(world)` puis `addEntity` | `:123`, `:134` | `level.spawn_mob(...)` (`host/levels.rs:795-810`), qui crée *et* fait rejoindre le niveau |
| 4 | `if (entity != null)` : un refus **saute le slot** et **n'avance pas** les compteurs | `:125-126`, `:138` | `continue` dans la boucle, avant `next_deviation` |
| 5 | position = `findAround(world, spawnLocation.offset(dx, 0, dz), 5, 5, SOLID_AIR_POS_SELECTOR)` | `:127` | `spawn_position(at, deviation)` — **sans la recherche** (M-10) |
| 6 | repli `spawnLocation.above()` si la recherche ne trouve rien | `:128-131` | **non porté**, et c'est dit : sans la recherche, le repli mettrait tout le monde un bloc trop haut |
| 7 | `absMoveTo(x, y, z, wrapDegrees(random.nextDouble() * 360), 0)` — orientation aléatoire, **coin du bloc** | `:133` | `corner(at)` pour la position ; le lacet vient du tirage interne de `spawn_mob` |
| 8 | `spawnDeviationZ += 1` | `:138` | `next_deviation` |
| 9 | `if (spawnDeviationZ > 5) { spawnDeviationZ = 0; spawnDeviationX += 1; }` | `:140-144` | `next_deviation` (`LAST_DEVIATION = 5`) |
| 10 | `setColony(colony)` | `:135` | `Raider::spawned(colony_id, …)` puis `RAIDER.set(...)` |
| 11 | `setEventID(eventID)` | `:136` | le même `Raider` (`event_id`) |
| 12 | `registerWithColony()` | `:137` | `spawn.rs::adopt` → `EventBook::register_entity` |

### 2.2 `setMobAttributes` et `initStatsFor` — les attributs (`RaiderMobUtils.java:68-85`, `AbstractEntityMinecoloniesMonster.java:243-252`)

| # | Règle Java | Ligne | Rust |
|---|---|---|---|
| 13 | `getRaidDifficultyModifier()` et `getColonyRaidLevel()` sont **lus sur la colonie** | `:70`, `:73` | `RaidTarget::difficulty`, `RaidTarget::raid_level` (composés par l'appelant, cf. §7.2) |
| 14 | `FOLLOW_RANGE.setBaseValue(FOLLOW_RANGE * 2)` | `:71` | `attributes()[0]` = `minecraft:follow_range`, valeur de T1 |
| 15 | `MOVEMENT_SPEED.setBaseValue(difficulty < 2.4 ? 0.25 : 0.25 * 1.2)` | `:72` | `attributes()[1]` = `minecraft:movement_speed` |
| 16 | `attackDamage = ATTACK_DAMAGE + difficulty * min(raidLevel / 400, 3)` | `:76-79` | T1 `attack_damage`, écrit en `attributes()[2]` = `minecolonies:mc_mob_damage` |
| 17 | `baseHealth = getHealthBasedOnRaidLevel(raidLevel) * difficulty` | `:82` | T1 `base_health_for_raid_level` |
| 18 | `initStatsFor(baseHealth, difficulty, attackDamage)` | `:84` | `stats::spawn_stats(raid_level, difficulty, kind.variant)` |
| 19 | `MOB_ATTACK_DAMAGE.setBaseValue(baseDamage)` | `Monster:245` | `attributes()[2]` |
| 20 | `ARMOR.setBaseValue(difficulty * ARMOR)` | `Monster:247-248` | `attributes()[3]` = `minecraft:armor` |
| 21 | `MAX_HEALTH.setBaseValue(baseHealth)` puis `setHealth(getMaxHealth())` | `Monster:250-251` | `attributes()[4]` puis `living.set_health(...)` — **l'ordre est testé** |
| 22 | l'override de classe (`initStatsFor`) : armure, dégâts, PV | `EntityChief*Raider.java:33-37` … | T1 `apply_variant`, atteint par `kind.variant` ; un chef = 2.0 / 3.0 / 15.0 à difficulté 1, testé |
| 23 | vanilla `ATTACK_DAMAGE` n'est **jamais** écrit | `Monster:327` | absent des 5 écritures, et un test le refuse explicitement |

### 2.3 `registerWithColony`, le retrait, le rechargement

| # | Règle Java | Ligne | Rust |
|---|---|---|---|
| 24 | `if (colony == null \|\| eventID == 0 \|\| dead) { remove(DISCARDED); return; }` | `Raider:405-409` | `NoColony` / `NoEvent` — refus **avant** la boucle (divergence mesurée, §3.1) |
| 25 | `RaiderMobUtils.setMobAttributes(this, getColony())` | `:410` | `adopt`, sur le vivant, après l'attachement |
| 26 | `colony.getEventManager().registerEntity(this, eventID)` | `:411` | `target.events.register_entity(event_id)` (`src/manager_05/events.rs:363`) |
| 27 | `if (!(event instanceof IColonyEntitySpawnEvent)) entity.remove(DISCARDED)` | `EventManager.java:106-110` (le retrait en `:109`) | `Route::Discarded` → `entity.discard(&mut *host)` |
| 28 | `putLong(TAG_TIME, worldTimeAtSpawn)` / `putInt(TAG_COLONY_ID, …)` / `putInt(TAG_EVENT_ID, eventID)` | `Raider:227-229` | `to_compound` — clés `time`, `colony`, `mc_event_id` (`NbtTagConstants.java:521`, `:61`, `:122`) |
| 29 | `worldTimeAtSpawn = compound.getLong(TAG_TIME)`, `eventID = getInt(TAG_EVENT_ID)`, colonie si `contains(TAG_COLONY_ID)` | `Raider:246-255` | `from_compound` (tolérance Java : un type étranger lit **0**) |
| 30 | `if (colony == null \|\| eventID == 0) remove(DISCARDED)` | `:257-260` | `Raider::reload` → `Reload::Discard(NoColony\|NoEvent)` |
| 31 | `if (worldTimeAtSpawn == 0) worldTimeAtSpawn = getGameTime()` — **une seule fois** | `:302-305` | `Raider::stamp(now) -> bool` (T4 l'appellera) |
| 32 | `shouldDespawn` exige `worldTimeAtSpawn != 0` | `:219-222` | `Raider::is_stamped()` — le champ est sauvé à **0** au spawn, comme Java |
| 33 | `setColony(null)` ne fait rien | `:497-503` | `NoColony` est un refus, pas un `setColony(null)` silencieux |
| 34 | `finalizeSpawn` → `RaiderMobUtils.setEquipment(this)` | `Raider:369-378` (`:376`) | `spawn.rs::finalize` |
| 35 | `setEquipment` à la construction | `Raider:167`, `Monster:102` | `adopt` (b), et le hook |
| 36 | `new Random().nextBoolean()` **pour un capitaine seulement** | `RaiderMobUtils.java:184-200` (`:186`) | `coin_matters` + `pirate_coin` + `pirate_armour` (T2) |

---

## 3. Divergences assumées, avec leur raison

### 3.1 Refuser `NoEvent` / `NoColony` avant la boucle

Java crée l'entité, l'ajoute, puis `registerWithColony` la retire (`:405-409`). Le port refuse
l'appel entier avant le premier `spawn_mob`. Même état final (aucun raider), coût différent
(`count` créations en moins) et surtout **une réponse nommée** au lieu d'un succès qui ne dit
rien. Ce que ça change pour l'appelant : `spawn_raiders` ne rend jamais un `Ok` vide.

### 3.2 `SpawnRefused` quand le groupe est vide

Java avale silencieusement un `create()` nul (`:125-126`) et continue. Un appel qui n'a placé
personne rend donc, chez Java, la même chose qu'un raid réussi de zéro raider. Le port nomme le
cas : `Err(SpawnRefused)` **seulement** si la liste est vide ; partiellement réussi = `Ok` plus
court, comme Java (et le compteur de déviation ne bouge pas, comme `:138` l'exige).

### 3.3 Le lacet aléatoire n'est pas retiré

`:133` tire `world.random.nextDouble() * 360`. `LevelRef::spawn_mob` tire déjà un lacet
aléatoire du flux du niveau avant de finaliser le mob (sa doc, `host/levels.rs:795-810`), donc le
raider arrive bien orienté au hasard. Redessiner ici consommerait un **second** nombre et ne
donnerait pas celui de Java, puisque le premier tirage a déjà avancé le flux. Conséquence
mesurée : la distribution est la même, la suite de nombres ne l'est pas.

### 3.4 Le coin du capitaine pirate vient du flux du niveau

Java sème un `Random` neuf (`RaiderMobUtils.java:186`), donc le flux du niveau n'est **pas**
touché. Le port n'a qu'une source (`LevelRef::with_random`) et l'utilise ; si le niveau n'est pas
autoritaire (`level_random` → `None`), le capitaine porte le **second** jeu
(`FALLBACK_PIRATE_ARMOUR = false`, `:193-199`) plutôt qu'un raid refusé.

### 3.5 Un type NBT étranger lit 0, pas un refus

`CompoundTag.getInt`/`getLong` répondent 0 pour une clé d'un autre type comme pour une clé
absente. Le port fait pareil pour les **trois clés de Java** — un refus strict serait un
comportement *différent*, pas plus sûr : il retirerait un raider dont le `time` a été abîmé là où
Java le garde (et ne le fait jamais despawer). Les **deux clés du port** (`main_pos`,
`difficulty`) sont strictes : `Missing` / `WrongKind` / `WrongLength` / `NotFinite`, nommés.

### 3.6 Le compound du raider porte deux clés que Java n'a pas

`minecolonies:raider_main` (la position de l'ancre de colonie, à la place de
`IColonyManager.getColonyByWorld`) et `minecolonies:difficulty` (que Java re-dérive à chaque
`registerWithColony`, et que le port n'a personne pour re-dériver — T4 s'en chargera). Les deux
sont préfixées pour ne pas se confondre avec `time`/`colony`/`mc_event_id`.

---

## 4. Refus nommés

Aucun `unwrap()` sur une donnée venue d'un fichier : les deux seules fonctions qui lisent un
compound rendent un `Result` avec un refus nommé, et les deux refus du host sont des variantes
d'énumération.

### 4.1 `spawn::Refusal` — pourquoi un spawn n'a rien fait

| Variante | Qui la produit | Java |
|---|---|---|
| `NoLevel` | `level: Option<LevelRef>` reçu à `None` | `:116` `world != null` |
| `ZeroCount` | `count <= 0` | `:116` `numberOfSpawns > 0` |
| `NoColony` | `RaidTarget::colony == 0` | `Raider:405` `colony == null` |
| `NoEvent` | `event_id == 0` | `Raider:405-409` |
| `NotARaidKind` | `!kind.walks_toward_colony()` (T2) | `instanceof AbstractEntityMinecoloniesRaider` (`RaiderMobUtils:44`) |
| `NotFinite` | difficulté NaN/∞ | **ajout du port** : aucun attribut n'accepte NaN, et le codec refuserait de le sauver |
| `SpawnRefused` | le host a refusé **toutes** les créations | `:125-126` (qui ne dit rien) |
| `Equipment(EquipRefusal)` | un item introuvable (`item_key` → `None`) ou une écriture refusée | M-8b ; `setItemSlot` ne peut pas échouer en Java |
| `Attribute(&'static str)` | `set_attribute_base` → `false` (cas réel : **M-9**, `mc_mob_damage` non déclaré) | Java lèverait |

`EquipRefusal` : `UnknownItem(&'static str)` et `WriteFailed`.

### 4.2 `state::Refusal` — pourquoi un compound n'est pas un `Raider`

| Variante | Sens |
|---|---|
| `Missing(key)` | la clé du port est absente (`main_pos`, `difficulty`… ) |
| `WrongKind { key, expected }` | la clé est là, du mauvais type |
| `WrongLength { key, expected, found }` | `IntArray` qui ne fait pas trois coordonnées |
| `NotFinite(key)` | `difficulty` NaN/∞ (à l'écriture **et** à la lecture) |

Et `Reload` / `Discard` pour la décision de `:257-260` : `Keep(main_pos)` /
`Discard(NoColony | NoEvent)`, avec `Discard::name()`.

---

## 5. Les appels au host, et leur signature exacte

Relevés dans `.horizon/sdk/surface.json` (colonne de droite), pour que la première compilation
soit vérifiable d'un coup d'œil — c'est la seule vérification que je n'ai pas pu faire.

| Appel dans `spawn.rs` | Signature du SDK |
|---|---|
| `level.spawn_mob(&mut *host, &kind_id, corner(pos), SPAWN_REASON)` | `fn spawn_mob(self, &mut dyn ServerHost, &str, [f64;3], SpawnReason) -> Option<EntityRef>` |
| `host.living(entity)` | `fn living(&self, EntityRef) -> Option<LivingRef>` |
| `living.set_attribute_base(&mut *host, id, v)` | `fn set_attribute_base(self, &mut dyn ServerHost, &str, f64) -> bool` |
| `living.set_health(&mut *host, f32)` | `fn set_health(self, &mut dyn ServerHost, f32) -> bool` |
| `living.set_equipment(&mut *host, slot, Some(stack))` | `fn set_equipment(self, &mut dyn ServerHost, EquipmentSlot, Option<ItemStack>) -> Result<bool, StackWriteError>` |
| `entity.discard(&mut *host)` | `fn discard(self, &mut dyn ServerHost) -> bool` |
| `host.attachments()` puis `RAIDER.set(store, Holder::Entity(entity.id()), saved)` | `fn attachments(&mut self) -> &mut dyn AttachmentStore` ; `fn set<S: AttachmentStore + ?Sized>(&self, &mut S, Holder, T) -> Result<(), AttachmentError>` |
| `host.item_key(&identifier)` | `fn item_key(&self, &Identifier) -> Option<ItemKey>` |
| `ItemStack::of(key)` | `fn of(ItemKey) -> ItemStack` |
| `level.with_random(&mut *host, \|r\| r.next_boolean())` | `fn with_random<T>(self, &mut dyn ServerHost, impl FnOnce(&mut LegacyRandom) -> T) -> Option<T>` |
| `edits.set_equipment(mob, slot, Some(stack))` | `fn set_equipment(&self, UnspawnedMobRef, EquipmentSlot, Option<ItemStack>) -> Result<(), UnspawnedMobError>` |

Aucune API inventée : si l'une de ces lignes ne compile pas, c'est le signe que `surface.json`
et les sources divergent — à me renvoyer tel quel.

---

## 6. Ce qui n'est pas exprimable sans une primitive, et pourquoi

Détail complet et signatures dans `MANQUANT.md` §7 (M-1, M-2, M-9, M-10, M-11, M-12). Résumé :

| Id | Ce qui manque | Ce que ça coûte **à cette tranche** |
|---|---|---|
| **M-1** | `wiring::colony_by_id(host, level, id)` | un raider rechargé ne retrouve pas sa colonie par son id : l'attachement sauve `main_pos` et `reload` rend la position |
| **M-2** | `wiring::record_at` en `pub(crate)` | la ligne ci-dessus ne peut pas aller plus loin ; `spawn.rs` et `state.rs` **ne lisent aucun compound de colonie** (aucune duplication) |
| **M-9** | déclaration de `minecolonies:mc_mob_damage` (`Registrar::declare_attribute`) | `set_attribute_base` refusera l'attribut : `Refusal::Attribute`. **C'est le seul bloqueur de bout en bout de T3** |
| **M-10** | `solid`/`liquid`/`air` sur un `BlockState` (ou `level_block_flags`) | la position est `at + (dx, 0, dz)` et non le résultat de `findAround` : sur une falaise ou dans l'eau, un raider peut apparaître dans un bloc |
| **M-11** | `attachments`, `living`, `entity_discard` + `Call::Discard` dans `src/harness/host.rs` | 3 des 4 tests du brief ne peuvent pas observer le faux hôte ; ils testent la **décision** à la place |
| **M-12** | un hook `finalize_spawn` avec `&mut dyn ServerHost` | un capitaine pirate **fabriqué par le jeu** porte le second jeu d'armure au lieu d'un tirage |

---

## 7. Prémisses du brief qui sont fausses, et ce que j'ai fait à la place

### 7.1 « L'application des attributs au spawn passe par le hook `finalize_spawn` »

**Faux, et c'est mesuré.** `AbstractEntityMinecoloniesRaider.java:369-378` (`finalizeSpawn`)
appelle **une seule** chose : `RaiderMobUtils.setEquipment(this)` (`:376`). Les attributs
arrivent dans `registerWithColony` (`:403-413`, l'appel en `:410`), sur un mob **déjà dans le
monde**, parce qu'ils dépendent du niveau de raid et de la difficulté de la colonie — deux
choses qu'un mob finalisé ne porte pas.

Pire : sur le chemin d'un raid, `finalizeSpawn` n'est **même jamais appelé**.
`RaiderMobUtils.spawn` finit par `CompatibilityUtils.addEntity` (`:134`), qui est
`world.addFreshEntity` (`api/util/CompatibilityUtils.java:45-48`) ; c'est `create()` qui a posé
l'équipement, dans le constructeur (`:167`).

Ce que T3 fait : `spawn.rs::finalize` équipe (Java `:376`), `spawn.rs::adopt` écrit les
attributs sur le vivant (Java `:410`). Les deux moments de Java sont conservés, chacun avec son
contenu.

### 7.2 « `spawn_raiders(host, level, kind, count, at, colony, event_id)` »

Le paramètre `colony` n'a **pas d'objet à recevoir**. `IColony` est lu quatre fois par Java :
`getID()` (`Raider:228`), `getRaiderManager().getRaidDifficultyModifier()` (`:70`),
`getColonyRaidLevel()` (`:73`), `getEventManager()` (`Raider:411`). Or
`crate::colony::Colony` (`src/colony/colonie.rs:211-228`) porte un id, un nom, un niveau, un
centre, des citoyens, des bâtiments, des ordres et des membres — et **aucun `IRaiderManager`** :
la difficulté et le niveau de raid sont dans `crate::manager_03::raid` (`difficulty_modifier`,
`colony_raid_level`), calculés à partir des résidents et des bâtiments, donc par celui qui lance
le raid.

T3 prend donc `&RaidTarget { colony, main_pos, difficulty, raid_level, events }`, composé par
l'appelant, et ne devine aucun des cinq. C'est écrit dans la doc du type, à l'endroit où un
lecteur cherchera `IColony`.

### 7.3 « `NoLevel` » comme refus, alors qu'un `LevelRef` n'est jamais nul

Java teste `world != null` (`:116`) ; un `LevelRef` est une valeur, pas un pointeur. Le refus
existe donc, mais il se paie d'une signature `level: Option<LevelRef>` : `None` **est** le
« pas de niveau » de Java. Une alternative (prendre `LevelRef` et laisser un niveau périmé
tomber en `SpawnRefused`) aurait effacé la distinction entre « il n'y a pas de monde » et « le
monde a refusé la créature ».

### 7.4 Le test « `Call::Discard` observé » du brief

`src/harness/calls.rs:10-47` n'a **aucune** variante `Discard`, et `FakeHost` n'implémente pas
`entity_discard` (il tombe donc sur le défaut paniquant du SDK). Ce test ne peut pas exister
aujourd'hui : il est écrit comme test de la **décision** (`Route::Discarded` →
`Ok(false)` → entité retirée), et M-11 donne les six lignes à ajouter au faux hôte pour
l'observer. Je n'ai pas réécrit le faux hôte : il n'est pas dans mon dossier.

### 7.5 `GAP_RAIDS.md` §4.3 (« wasm ou `native-mod` ? ») ne bloque pas T3

Le §4.3 laisse ouvert le paquet est wasm ou `native-mod`, et prévient que si le paquet
repasse wasm, T3/T4/T5/T6/T7 perdent `EntityPart` (les buts d'IA). Mesuré pour cette tranche :
**aucun des appels de T3 n'est natif seulement**. `spawn_mob`, `living`, `attachments`,
`with_random`, `item_key`, `set_equipment` et `entity_discard` portent tous `"wasm": true` dans
`.horizon/sdk/surface.json`. T3 ne perd rien dans les deux hypothèses ; la question reste celle
des buts d'IA, donc de T4 à T8.

---

## 8. État de vérification, et ce qu'il reste à faire côté orchestrateur

- **Compilation : non lancée** (règle 2 du brief). Rien ici n'est « vert » au sens du projet :
  c'est du code relu contre `surface.json`, pas du code compilé.
- **Ce que l'orchestrateur doit déclarer** (hors de mon dossier) :
  1. `src/entity_mobs/mod.rs` : déjà fait par moi (`pub mod spawn; pub mod state;`) ;
  2. `src/lib.rs` : enregistrer `entity_mobs::spawn::finalize` comme écouteur `finalize_spawn`
     (`fn(&dyn Host, &mut FinalizeSpawnEvent) -> Flow`) — sans lui, un raider apparaît les mains
     vides ;
  3. `Registrar::declare_attribute("mc_mob_damage", 2.0, 1.0, 20.0, …)` — **M-9**, sans quoi
     `spawn_raiders` rend `Refusal::Attribute` et retire le raider qu'il vient de créer ;
  4. les 18 `data/minecolonies/horizon/entity_type/*.json` de T2, sinon `spawn_mob` répond
     `None` pour `minecolonies:barbarian` et T3 rend `SpawnRefused` (correct, mais muet sur la
     cause : c'est le fichier qui manque).
- **Ordre de priorité pour débloquer un raider visible** : M-9 → les 18 `entity_type` → le hook
  `finalize_spawn` → M-8a (les `damage_type`, pour que T5 puisse frapper).

*Aucune compilation, aucun test lancé ; mesures faites par lecture de `minecolonies-src/`,
`.horizon/sdk/surface.json` et `src/`. Fichiers écrits : `spawn.rs`, `state.rs`, `mod.rs`
(deux lignes), `MANQUANT.md` (section T3), ce rapport.*
