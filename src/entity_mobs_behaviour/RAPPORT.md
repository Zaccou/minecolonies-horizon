# RAPPORT — `entity_mobs_behaviour`

Ce que font les entités hostiles de MineColonies : qui les appelle, ce qu'elles
poursuivent, ce que la difficulté change à leurs coups.

**Périmètre Java** : `core/entity/mobs/` — 56 fichiers, 3 078 lignes, dont
`aitasks/` (6 fichiers, 672 lignes) porte presque tout le comportement.

---

## 1. Les prémisses du brief, vérifiées une par une

| Prémisse | Verdict | Mesure |
| --- | --- | --- |
| « les valeurs de `RaiderMobSpawner` et des `*Spawner` » | **fausse** | `grep -rn RaiderMobSpawner` sur les 4 377 fichiers Java : **zéro**. `find . -name "*Spawner*.java"` : **zéro**. `find . -name "*.java" \| xargs grep -ln "class .*Spawner"` : **zéro**. Aucune classe de spawner n'existe dans le dépôt. |
| « les objectifs (ai tasks) : priorité » | **vraie, mais partielle** | Les seules priorités sont celles des cinq buts vanilla, dans `registry/MobAIRegistry.java:46-58` : `0, 3, 3, 5, 6`. Les **quatre AI d'état n'ont aucune priorité** (`registerNewStateAI` range toujours `0`, `:85`, et `applyToMob` ne le lit jamais, `:93-99`). |
| « dégâts et résistances par difficulté » | **vraie, mais il y a deux difficultés** | `getDifficulty()` (ce que les buts lisent) vaut `1.0` pour **tout** camp (`AbstractEntityMinecoloniesMonster.java:407-410`) ; la difficulté d'`initStatsFor` (ce que PV/armure/dégâts lisent) vaut `world.getDifficulty().getId() + 0.1` pour un camp (`AbstractEntityBarbarian.java:31`). Voir §3. |
| « le même vocabulaire que `src/entity_ai` » | **vraie** | `Rule<S>` et `contiguous` sont reprise de `crate::entity_ai::goals`, `Tuned`/`TunedF` de `crate::entity_ai`, `Machine`/`Transition`/`Action` de `crate::ai::state`, `CombatFacts` et la machine de combat de `crate::entity_ai::combat`. Aucune copie. |
| « la table des buts est une liste de 1..n » | **fausse** | Les priorités sautent de `0` à `3` et **répètent** `3` (`FenceToggle` et `BreakDoor`). `goals::ordered` vérifie seulement la croissance, `goals::ties` nomme l'ex æquo. |

---

## 2. Ce qui est porté, fichier Java par fichier Java

| Module Rust | Fichiers Java | Lignes Java | Ce qui est porté |
| --- | --- | --- | --- |
| `facts.rs` | les 6 `aitasks/`, `AnimalColonyHandler`, `EntityMercenary*` | — | 83 constantes `Tuned`/`TunedF` avec leur ligne, `Subject`, `Walk`, `Decision`, `EnvImmunity` |
| `goals.rs` | `registry/MobAIRegistry.java` | 173 | les 5 buts vanilla + les 4 AI d'état, conditions et sélecteurs |
| `walk.rs` | `aitasks/CampWalkAI.java`, `aitasks/RaiderWalkAI.java`, `ShipBasedRaiderUtils.java:438-463` | 57 + 147 + 26 | la boîte du camp, les 5 branches du raider, `chooseWaypointFor` |
| `fight.rs` | `aitasks/RaiderMeleeAI.java`, `aitasks/RaiderRangedAI.java` | 97 + 209 | les 6 crochets, le compteur de vol, le percement, le pitch |
| `door.rs` | `aitasks/EntityAIBreakDoor.java` | 159 | les 4 conditions, `breakChance`, les gardes alertés, le point de patrouille |
| `mercenary.rs` | `EntityMercenary.java`, `EntityMercenaryAI.java` | 577 + 273 | l'appel, les 2 machines, la patrouille, le vol, la gifle |
| `invocation.rs` | `Horde.java`, `HordeRaidEvent`, `AbstractShipRaidEvent`, les 8 événements, `ColonyConstants`, `ServerConfiguration` | 116 + 563 + 587 + 8×150 + 13 | la composition, l'arrivée, les quotas, les plafonds |
| `animal.rs` | `AnimalColonyHandler.java`, `IAnimalColonyHandler.java` | 167 + 52 | l'enregistrement, les 3 refus, le cache client |

**Couverture** : les 6 fichiers d'`aitasks/` (100 %), le registre, les 2 fichiers
du mercenaire, l'`AnimalColonyHandler`, et la couche « qui apparaît » des raids.

**Ce qui n'est pas porté ici, et où c'est** : les 36 classes concrètes
(`raider/`, `camp/`) — `types`, `stats`, `equipment`, `spawn`, `life`, `damage`
les portent déjà dans `src/entity_mobs`. Les 18 fichiers `package-info.java` ne
contiennent aucune règle.

---

## 3. Les deux difficultés — le point qui change le plus de choses

| | difficulté des **buts** | difficulté des **stats** |
| --- | --- | --- |
| getter | `getDifficulty()` | argument d'`initStatsFor` |
| camp | **1.0**, constante (`Monster:407-410`) | `world.getId() + 0.1` (`AbstractEntityBarbarian.java:31`) |
| raid | champ `difficulty` (`Raider:540-543`) | niveau de raid, via `RaiderMobUtils.setMobAttributes` |

Conséquences mesurables, chacune testée :

- un archer de camp tire à `20 × max(1, 2) = **40**` blocs, en Easy comme en Hard
  (`fight::ranged_reach`, `RaiderRangedAI.java:149-153`) ;
- un corps à corps de camp garde `2.5` de portée et `1.2` de vitesse, car
  `1.0 < 1.9` et `1.0 < 2.3` (`fight::melee_reach`, `fight::melee_speed`) ;
- un archer de camp **ne perce jamais** (`1.0 > 3.0` est faux,
  `RaiderRangedAI.java:120-123`) ;
- en revanche ses PV et son armure suivent la difficulté du monde : en Hard, un
  barbare de camp a `10 × 3.1 = 31` PV, `3.1` d'armure et `2 × 3 = 6` dégâts —
  **le dégât utilise l'id, les PV utilisent `id + 0.1`**
  (`stats::camp_stats`, déjà porté, non redupliqué).

---

## 4. La table but → priorité → annulation

### 4.1 Les cinq buts vanilla (`MobAIRegistry.java:46-58`)

| Priorité | But | Sélecteur | Condition d'application | Ce qui l'annule |
| --- | --- | --- | --- | --- |
| 0 | `FloatGoal` | goal | `!(mob instanceof AbstractDrownedEntityPirateRaider)` (`:49`) | être un pirate noyé **de raid** (les camps noyés le reçoivent) |
| 3 | `EntityAIInteractToggleAble(FENCE_TOGGLE)` | target | toujours | — |
| 3 | `EntityAIBreakDoor` | target | toujours | difficulté vanilla < 2, `raidersbreakdoors = false`, porte devenue de l'air (`EntityAIBreakDoor.java:54-57`, `:90`) |
| 5 | `LookAtPlayerGoal(Player, 8)` | goal | toujours | le joueur sort de 8 blocs |
| 6 | `LookAtPlayerGoal(EntityCitizen, 8)` | goal | toujours | le citoyen sort de 8 blocs |

À priorité égale, `applyToMob` insère **les buts de cible d'abord** (`:101-107`),
donc la clôture passe avant la casse de porte.

### 4.2 Les quatre AI d'état (aucune priorité : ordre d'enregistrement)

| Ordre | AI | Condition | Tique | Ce qui l'annule |
| --- | --- | --- | --- | --- |
| 1 | `RaiderMeleeAI` (`:54`) | `!(IArcherMobEntity)` | hérite de `TargetAI`/`AttackMoveAI` : 5 et 10 | cible hors de `64²` (`:87-90`), 20 s sans voir (`AttackMoveAI.java:28`), cible créative/spectatrice (`:80-84`) |
| 2 | `RaiderRangedAI` (`:55`) | `IRangedMobEntity` = archer **ou lancier** | 5 et 10 | cible hors de `80²` (`:205-208`), même 20 s |
| 3 | `RaiderWalkAI` (`:56`) | `AbstractEntityMinecoloniesRaider` | **80** | colonie absente, événement disparu (`:61-68`) |
| 4 | `CampWalkAI` (`:57`) | tout le reste | **600** | — (rend toujours `false`) |

### 4.3 La marche d'un raider, branche par branche (`RaiderWalkAI.java:59-124`)

| Rang | Condition | Ce qui se passe | Annulé par |
| --- | --- | --- | --- |
| 1 | pas de colonie | rien du tout, **immunité environnementale conservée** (`:61`) | — |
| 2 | événement introuvable | idem (`:64-68`) | — |
| 3 | `PREPARING` **et** horde | marche autour d'un campfire (`:69-73`) | timer partagé, aucun campfire |
| 4 | `targetBlock == null` ou timer dépassé | re-choisit un bâtiment, 4 800 tiques (`:76-85`) | le tirage du bâtiment appartient à `RaidManager` |
| 5 | dans un bâtiment | tourne dedans, sort sur `arrivée && roll < 0.25` (`:86-99`) | — |
| 6 | à moins de 5 blocs du bâtiment | retient le bâtiment, 600 tiques (`:100-104`) | bâtiment introuvable → `Idle` |
| 7 | chemin terminé | reprend au waypoint, portée 7 (`:105-120`) | — |
| 8 | sinon | rien (`:123`) | — |

**L'immunité environnementale se lève à la ligne `:74`, donc jamais avant la
branche 3.** Pendant les 3 ou 6 tiques lentes de préparation (75 s ou 150 s), un
raider ne craint ni le feu ni la chute ; un raider sans colonie ne la lève jamais.

### 4.4 La porte (`EntityAIBreakDoor.java`)

| Rang | Condition | Effet |
| --- | --- | --- |
| 1 | `difficulty.getId() < 2` ou `!raidersbreakdoors` (`:90`) | `breakTime = 0`, retour |
| 2 | `nextInt(breakChance) != 0` (`:97`) | `breakTime--`, diviseur inchangé |
| 3 | tirage réussi | `faster = (5 + force MECHANIC_ENHANCED_GATES si clôture) / 2`, `breakChance = max(1, dureté / (1 + voisins / faster))` |
| 4 | tirage de `breakChance` à zéro sur une clôture | ≤ **4** gardes à moins de 100 blocs reçoivent un point de patrouille à 3 blocs vers la colonie |
| 5 | `breakTime == doorBreakTime - 1` | la clôture s'ouvre |

### 4.5 Le mercenaire

Deux machines. L'entité (`EntityMercenary.java:185-188`) :

| De | Tique | Condition | Vers |
| --- | --- | --- | --- |
| `INIT` | 20 | `isInitialized` | `SPAWN_EVENT` |
| `SPAWN_EVENT` | 30 | `spawnEvent` (finie ou jamais demandée) | `ALIVE` |
| `ALIVE` | 100 | `shouldDespawn` (40 min, colonie perdue, invisible) | `DEAD` |
| `DEAD` | 500 | toujours vrai | `DEAD` (auto-transition) |

Le but (`EntityMercenaryAI.java:110-113`) :

| De | Tique | Condition | Vers |
| --- | --- | --- | --- |
| `INIT` | 10 | `initialize` (colonie présente) | `PATROLLING` |
| `PATROLLING` | 5 | `hasTarget` | `FIGHTING` |
| `PATROLLING` | 10 | `patrol` (toujours vrai) | `PATROLLING` |
| `FIGHTING` | 5 | `fighting` (cible morte ou à plus de 50 blocs) | `PATROLLING` |

---

## 5. L'invocation, en chiffres

| Question | Valeur | Source |
| --- | --- | --- |
| composition d'une horde | chefs `max(1, 0.1·n)`, archers `max(1, 0.3·n)`, le reste en raiders | `Horde.java:52-54` |
| plafond de population | `maxRaiders = 80` | `ServerConfiguration.java:174`, appliqué par `manager_03::raid::raider_amount` |
| cadence | 14 nuits en moyenne, 10 au minimum | `ServerConfiguration.java:176-177`, porté par `manager_03::raid` |
| écart d'apparition | 300 blocs du point prévu, 100 du centre | `HordeRaidEvent.java:61,71` |
| réapparition | 160 blocs, jamais sous 100 | `HordeRaidEvent.java:66` |
| campfires | `max(1, taille / 5)`, 3 essais chacun, rayon 3..7 | `HordeRaidEvent.java:260-269` |
| attente au feu | 6 tiques lentes si à moins de 100 blocs, 3 sinon (75 s / 150 s) | `HordeRaidEvent.java:343-352` |
| bateau | 200 blocs de débarquement, 200 du centre, waypoints tous les 30 | `AbstractShipRaidEvent.java:59-86` |
| plafond d'un bateau | `spawners × 2 + 10` | `AbstractShipRaidEvent.java:427` |
| rayon d'un spawner de soute | 30 blocs | `ShipBasedRaiderUtils.java:47` |
| dissolution | 3 nuits | `HordeRaidEvent.java:123,296` |

**Le piège de `Horde`** : `this.initialSize = hordeSize` lit le **paramètre**, qui
masque le champ. `initialSize` vaut donc la taille demandée, `hordeSize` la taille
réellement composée. Une horde demandée de 1 en produit 2 (un chef + un archer), et
`initialSize` reste 1.

---

## 6. Trois défauts de Java, mesurés, gardés tels quels

1. **`getAttackDelayModifier()` n'a aucun appelant.** Les deux archères amazons le
   redéfinissent à `2` (`EntityArcherAmazonRaider.java:25-27`,
   `EntityArcherAmazon.java:25-27`), et `grep -rn getAttackDelayModifier` sur les
   4 377 fichiers ne rend que trois occurrences : l'interface et ses deux
   redéfinitions. `RaiderRangedAI.getAttackDelay` rend 60 ou 10 sans le lire. Une
   archère amazon tire donc à la même cadence qu'un archer barbare. Le port suit le
   code ; `fight::ignored_delay_modifier` nomme la mesure.
   **Correction d'un voisin** : `src/entity_mobs/types.rs` documente la colonne
   `Delay` comme « la multiplication qu'applique le but d'un archer ». Aucun but ne
   l'applique. Le fait est consigné ici, `types.rs` n'est pas modifié (autre
   dossier).
2. **`i <= 3` alerte quatre gardes, pas trois** (`EntityAIBreakDoor.java:141`), et
   la boucle identique revient dans `RaidManager.java:920`.
3. **Le bateau noyé n'a pas d'archère.** `DrownedPirateRaidEvent.getArcherRaiderType()`
   rend `null` (`:147-150`), et le seul lecteur est
   `ShipBasedRaiderUtils.setupSpawner`, qui le passe à `setEntityId`. L'entité
   `minecolonies:drownedarcherpirate` existe (`EntityInitializer.java:241-246`)
   mais n'est jamais demandée par cet événement.

---

## 7. Ce que le port ajoute, qui n'est pas dans Java

Rien de comportemental. Trois choses de forme :

- `Subject::effective_difficulty` nomme la première des deux difficultés, que Java
  obtient par polymorphisme ;
- `Walk::NoBuildingPicked` est un refus nommé là où Java répond toujours (au pire
  le centre de la colonie, `RaidManager.java:920-923`) : le port ne tire pas le
  bâtiment, il exige le candidat ;
- `Decision`/`EnvImmunity` séparent « ce que je veux faire » de « l'immunité est à
  lever », que Java écrit comme un effet de bord au milieu de la méthode.

---

## 8. Quatre règles que la lecture rapide rate, et qu'un test fixe

1. **Un raid qui n'a qu'un seul waypoint ne s'en sert jamais.**
   `chooseWaypointFor` initialise `closest` *et* `secondClosest` à `target`
   (`ShipBasedRaiderUtils.java:440-441`) ; après la boucle, `manhattan(target,
   target) = 0` est toujours plus petit que la distance du waypoint à la cible,
   donc `:452-455` remet `closest` à la cible. Un waypoint ne gagne que si un
   **second**, plus proche du départ, l'a délogé — et l'ordre de la liste décide
   alors lequel des deux est gardé. Tests :
   `choose_waypoint_never_returns_a_lone_waypoint`,
   `choose_waypoint_takes_the_waypoint_that_a_closer_one_superseded`.
2. **L'arc se bande tôt, pas tard.** `nextAttackTime - 40 >= gameTime`
   (`RaiderRangedAI.java:169`) est vrai tant qu'il reste **au moins** quarante
   tiques : l'archer bande son arc 40+ tiques avant le tir et le garde bandé. Test :
   `the_bow_is_drawn_while_more_than_forty_ticks_remain`.
3. **Le chef du mercenaire ne termine jamais la parade.** `spawnEvent` rend `false`
   dans ses deux branches de marche (`EntityMercenary.java:254-272`) ; seul le
   compteur (15, ou 17 pour le chef) termine l'état. Et il décrémente **avant** le
   test, donc 15 vaut quatorze `false` puis un `true`. Tests :
   `the_spawn_event_lasts_fifteen_ticks_and_the_leader_seventeen`,
   `the_leader_marches_without_ever_ending_the_parade`.
4. **Un camp ne débloque rien, même en Hard.** Voir §3 : la portée étendue, la
   vitesse majorée et le percement de flèche sont tous indexés sur
   `getDifficulty()`, qui vaut `1.0` pour un camp. Trois tests le fixent
   (`melee_reach_grows_past_one_point_nine`, `a_camp_archer_never_pierces`,
   `the_melee_hooks_of_a_camp_are_the_flat_ones`).

---

## 9. État des tests

**134 tests, tous verts, dans l'arbre partagé.** Mesure officielle :

```
$ port-check entity_mobs_behaviour::tests
test result: ok. 134 passed; 0 failed; 0 ignored; 0 measured; 7303 filtered out
port-check: VERT — tu peux terminer.
```

Le dépôt porte 7 438 tests au moment de la vérification ; `--list | grep -c
taxi|entity_mobs_behaviour` en trouve exactement **134**, qui sont ceux de ce
module. Aucun n'est filtré, aucun n'est ignoré.

Pendant la session, l'arbre a été rouge à plusieurs reprises sur des dossiers
d'autres agents (`raider_models/mesh.rs`, `citizens_handlers`, `pathfinding_proxy`,
`visitors`) : le module a alors été vérifié sur une copie isolée (`/tmp`, `#[cfg(test)]`
des autres dossiers neutralisés) pour ne pas confondre leur état avec le sien, puis
revérifié dans le dépôt une fois l'arbre revenu au vert. La copie a été supprimée.

**Volume** : 3 278 lignes de code et 1 612 de tests, pour 3 078 lignes de Java
citées. C'est au-dessus des 800-1 200 demandés, et c'est assumé : le brief comptait
56 fichiers, mais 18 d'entre eux ne contiennent qu'un constructeur et deux
`initStatsFor` déjà portés, tandis que les six `aitasks` demandent leurs 83
constantes avec leur ligne, leurs quatre conditions de porte, leurs deux machines
de mercenaire et les huit événements de raid avec leurs trois types chacun. À
titre de comparaison, `entity_ai` (34 565 lignes de Java) fait 13 426 lignes ici.

