# Poste 1 de `GAP_CODE.md` découpé : les entités de raid et les camps

**Ce que ce document est.** Le découpage du poste 1 de `GAP_CODE.md:662` (entités de raid + camps) en
tranches livrables de 400 à 900 lignes de Rust. Il ne contient **aucun code de jeu** : il dit quoi
écrire, où, avec quelles primitives déjà présentes, et ce qui manque au SDK avec la signature qui
fermerait le trou.

**Périmètre mesuré, pas recopié.** Toutes les lignes ci-dessous viennent de `find` + `wc -l` lancés sur
`/workspace/minecolonies-src` le 2026-11-17, pas de `GAP_CODE.md` :

```sh
cd /workspace/minecolonies-src
find src/main/java/com/minecolonies/api/entity/mobs \
     src/main/java/com/minecolonies/core/entity/mobs -name '*.java' > /tmp/mobs.txt
wc -l < /tmp/mobs.txt                       # 99 fichiers
xargs wc -l < /tmp/mobs.txt | tail -1       # 5598 lignes (package-info compris)
xargs cat < <(grep -v package-info /tmp/mobs.txt) | wc -l   # 5568 lignes de code
```

| Sous-arbre | Fichiers | Lignes |
|---|---:|---:|
| `api/entity/mobs/**` | 43 | 2 520 |
| `core/entity/mobs/raider/**` (18 classes + 4 package-info) | 22 | 591 |
| `core/entity/mobs/camp/**` (18 classes + 4 package-info) | 22 | 570 |
| `core/entity/mobs/aitasks/**` (5 classes + 1 package-info) | 6 | 672 |
| `core/entity/mobs` (racine : mercenaire, animaux, registre) | 6 | 1 245 |
| **Total** | **99** | **5 598** |

## Cinq prémisses du brief sont fausses ou incomplètes, et voici la mesure

1. **Le volume annoncé n'est pas celui du disque.** `GAP_CODE.md:662` annonce **5 366 L** pour
   `api/core/entity/mobs/**`. Mesuré : **5 598 L** (5 568 hors `package-info`), soit **+232** (ou
   +202). L'écart n'est pas expliqué par le périmètre (`api/entity/mobs` + `core/entity/mobs` = le
   seul découpage qui donne 99 fichiers). **`a verifier`** par l'auteur du poste 1 ; ce document
   travaille sur 5 598.

2. **« 5 366 L de Java » ne veut pas dire 5 366 L de règles à porter.** Sur les 99 fichiers,
   **36 sont des sous-classes de constructeur** (579 + 558 = **1 137 L**, 20 % du lot) qui n'ajoutent
   au plus qu'un `initStatsFor`, et **21 sont des interfaces marqueurs** (7 à 25 L). Les règles
   portables sont concentrées dans **8 fichiers** : `AbstractEntityMinecoloniesMonster` (422),
   `AbstractEntityMinecoloniesRaider` (551), `RaiderMobUtils` (221), les 5 `aitasks` (672),
   `MobAIRegistry` (173). Le Rust à écrire se mesure donc contre **~2 800 L utiles**, pas 5 366 — ce
   que le découpage ci-dessous reflète (≈6 100 L, dont un tiers de tests).

3. **« C'est la seule chose qui empêche un raid d'exister » est faux au sens strict.** Avec les
   entités seules, un raid apparaît et reste planté : `RaiderWalkAI.java:78-82` demande les
   **waypoints** de l'événement et `RaidManager.getRandomBuilding()` (`:881`), et `RaiderWalkAI.java:136`
   demande un **campfire** — trois choses **absentes** du port (mesuré : `rg 'waypoint|get_random_building|campfire' src`
   ne rend rien dans le domaine raid). Le découpage isole donc T6 (« marcher vers la colonie ») et
   nomme les trois primitives manquantes avec leur signature.

4. **Le dossier `src/entity_mobs/` n'existe pas pour le compilateur.** `src/lib.rs` déclare
   `pub mod entity;` (`:59`), `entity_ai` (`:119`), `entity_pathfinding` (`:120`) — **pas
   `entity_mobs`**. Et `src/entity_mobs/mod.rs:3` contient littéralement `pub mod ;`, qui ne compile
   pas. Le dossier est donc **inerte** : la première tranche a besoin que l'orchestrateur déclare le
   module dans `src/lib.rs` **et** remplace ce `mod.rs`.

5. **`GAP_CODE.md:733-736` donne une explication probable qui est fausse.** Il écrit que les 12
   paquets `camp/`+`raider/` sont absents parce qu'« une entité demanderait une API d'enregistrement
   d'entité absente du SDK — je ne l'ai pas prouvé ». C'est prouvé faux ici : le SDK fournit
   **quatre** voies d'enregistrement, et le port en utilise déjà une pour le citoyen.
   `data/minecolonies/horizon/entity_type/citizen.json` déclare un type qui copie
   `minecraft:wandering_trader`, et `src/citizen.rs:14` le nomme. La cause réelle de l'absence est
   le volume et l'ordre de travail, pas l'API.

   *Corollaire gênant* : `data/minecolonies/tags/entity_types/raiders.json` liste **déjà** les 18
   identifiants (`minecolonies:barbarian`, `minecolonies:pirate`, …) alors qu'**aucun** de ces 18
   types n'a de fichier `data/minecolonies/horizon/entity_type/` (mesuré : le dossier ne contient que
   `citizen.json`). Le tag promet 18 types que le code n'a pas.

---

## 1. Liste exhaustive du lot (99 fichiers, 5 598 lignes)

Chemins relatifs à `minecolonies-src/src/main/java/com/minecolonies/`. Tous mesurés.

### 1.1 `api/entity/mobs/` — 43 fichiers, 2 520 lignes

| # | Fichier | Lignes |
|---|---|---:|
| 1 | `api/entity/mobs/AbstractEntityMinecoloniesMonster.java` | 422 |
| 2 | `api/entity/mobs/AbstractEntityMinecoloniesRaider.java` | 551 |
| 3 | `api/entity/mobs/IArcherMobEntity.java` | 9 |
| 4 | `api/entity/mobs/IChiefMobEntity.java` | 7 |
| 5 | `api/entity/mobs/ICustomAttackSound.java` | 15 |
| 6 | `api/entity/mobs/IMeleeMobEntity.java` | 7 |
| 7 | `api/entity/mobs/IRangedMobEntity.java` | 25 |
| 8 | `api/entity/mobs/ISpearmanMobEntity.java` | 9 |
| 9 | `api/entity/mobs/RaiderMobUtils.java` | 221 |
| 10 | `api/entity/mobs/RaiderType.java` | 14 |
| 11 | `api/entity/mobs/amazons/AbstractEntityAmazon.java` | 64 |
| 12 | `api/entity/mobs/amazons/AbstractEntityAmazonRaider.java` | 63 |
| 13 | `api/entity/mobs/amazons/IAmazonChief.java` | 11 |
| 14 | `api/entity/mobs/amazons/IAmazonEntity.java` | 13 |
| 15 | `api/entity/mobs/amazons/IAmazonSpearman.java` | 11 |
| 16 | `api/entity/mobs/amazons/IArcherAmazon.java` | 11 |
| 17 | `api/entity/mobs/barbarians/AbstractEntityBarbarian.java` | 56 |
| 18 | `api/entity/mobs/barbarians/AbstractEntityBarbarianRaider.java` | 55 |
| 19 | `api/entity/mobs/barbarians/IArcherBarbarianEntity.java` | 7 |
| 20 | `api/entity/mobs/barbarians/IBarbarianEntity.java` | 10 |
| 21 | `api/entity/mobs/barbarians/IChiefBarbarianEntity.java` | 7 |
| 22 | `api/entity/mobs/barbarians/IMeleeBarbarianEntity.java` | 7 |
| 23 | `api/entity/mobs/drownedpirate/AbstractDrownedEntityPirate.java` | 114 |
| 24 | `api/entity/mobs/drownedpirate/AbstractDrownedEntityPirateRaider.java` | 118 |
| 25 | `api/entity/mobs/egyptians/AbstractEntityEgyptian.java` | 64 |
| 26 | `api/entity/mobs/egyptians/AbstractEntityEgyptianRaider.java` | 63 |
| 27 | `api/entity/mobs/egyptians/IArcherMummyEntity.java` | 8 |
| 28 | `api/entity/mobs/egyptians/IEgyptianEntity.java` | 10 |
| 29 | `api/entity/mobs/egyptians/IMeleeMummyEntity.java` | 11 |
| 30 | `api/entity/mobs/egyptians/IPharaoEntity.java` | 8 |
| 31 | `api/entity/mobs/pirates/AbstractEntityPirate.java` | 80 |
| 32 | `api/entity/mobs/pirates/AbstractEntityPirateRaider.java` | 97 |
| 33 | `api/entity/mobs/pirates/IArcherPirateEntity.java` | 7 |
| 34 | `api/entity/mobs/pirates/ICaptainPirateEntity.java` | 7 |
| 35 | `api/entity/mobs/pirates/IMeleePirateEntity.java` | 7 |
| 36 | `api/entity/mobs/pirates/IPirateEntity.java` | 10 |
| 37 | `api/entity/mobs/registry/IMobAIRegistry.java` | 106 |
| 38 | `api/entity/mobs/vikings/AbstractEntityNorsemen.java` | 86 |
| 39 | `api/entity/mobs/vikings/AbstractEntityNorsemenRaider.java` | 85 |
| 40 | `api/entity/mobs/vikings/IArcherNorsemenEntity.java` | 11 |
| 41 | `api/entity/mobs/vikings/IMeleeNorsemenEntity.java` | 11 |
| 42 | `api/entity/mobs/vikings/INorsemenChiefEntity.java` | 11 |
| 43 | `api/entity/mobs/vikings/INorsemenEntity.java` | 11 |

### 1.2 `core/entity/mobs/` — 56 fichiers, 3 078 lignes

| # | Fichier | Lignes |
|---|---|---:|
| 44 | `core/entity/mobs/AnimalColonyHandler.java` | 167 |
| 45 | `core/entity/mobs/EntityMercenary.java` | 577 |
| 46 | `core/entity/mobs/EntityMercenaryAI.java` | 273 |
| 47 | `core/entity/mobs/IAnimalColonyHandler.java` | 52 |
| 48 | `core/entity/mobs/aitasks/CampWalkAI.java` | 57 |
| 49 | `core/entity/mobs/aitasks/EntityAIBreakDoor.java` | 159 |
| 50 | `core/entity/mobs/aitasks/RaiderMeleeAI.java` | 97 |
| 51 | `core/entity/mobs/aitasks/RaiderRangedAI.java` | 209 |
| 52 | `core/entity/mobs/aitasks/RaiderWalkAI.java` | 147 |
| 53 | `core/entity/mobs/aitasks/package-info.java` | 3 |
| 54 | `core/entity/mobs/camp/amazons/EntityAmazonChief.java` | 38 |
| 55 | `core/entity/mobs/camp/amazons/EntityAmazonSpearman.java` | 24 |
| 56 | `core/entity/mobs/camp/amazons/EntityArcherAmazon.java` | 29 |
| 57 | `core/entity/mobs/camp/barbarians/EntityArcherBarbarian.java` | 24 |
| 58 | `core/entity/mobs/camp/barbarians/EntityBarbarian.java` | 24 |
| 59 | `core/entity/mobs/camp/barbarians/EntityChiefBarbarian.java` | 38 |
| 60 | `core/entity/mobs/camp/barbarians/package-info.java` | 3 |
| 61 | `core/entity/mobs/camp/drownedpirates/EntityDrownedArcherPirate.java` | 39 |
| 62 | `core/entity/mobs/camp/drownedpirates/EntityDrownedCaptainPirate.java` | 42 |
| 63 | `core/entity/mobs/camp/drownedpirates/EntityDrownedPirate.java` | 36 |
| 64 | `core/entity/mobs/camp/egyptians/EntityArcherMummy.java` | 24 |
| 65 | `core/entity/mobs/camp/egyptians/EntityMummy.java` | 26 |
| 66 | `core/entity/mobs/camp/egyptians/EntityPharao.java` | 39 |
| 67 | `core/entity/mobs/camp/egyptians/package-info.java` | 3 |
| 68 | `core/entity/mobs/camp/norsemen/EntityNorsemenArcher.java` | 25 |
| 69 | `core/entity/mobs/camp/norsemen/EntityNorsemenChief.java` | 38 |
| 70 | `core/entity/mobs/camp/norsemen/EntityShieldmaiden.java` | 25 |
| 71 | `core/entity/mobs/camp/norsemen/package-info.java` | 3 |
| 72 | `core/entity/mobs/camp/pirates/EntityArcherPirate.java` | 24 |
| 73 | `core/entity/mobs/camp/pirates/EntityCaptainPirate.java` | 37 |
| 74 | `core/entity/mobs/camp/pirates/EntityPirate.java` | 26 |
| 75 | `core/entity/mobs/camp/pirates/package-info.java` | 3 |
| 76 | `core/entity/mobs/package-info.java` | 3 |
| 77 | `core/entity/mobs/raider/amazons/EntityAmazonChiefRaider.java` | 39 |
| 78 | `core/entity/mobs/raider/amazons/EntityAmazonSpearmanRaider.java` | 23 |
| 79 | `core/entity/mobs/raider/amazons/EntityArcherAmazonRaider.java` | 29 |
| 80 | `core/entity/mobs/raider/barbarians/EntityArcherBarbarianRaider.java` | 24 |
| 81 | `core/entity/mobs/raider/barbarians/EntityBarbarianRaider.java` | 24 |
| 82 | `core/entity/mobs/raider/barbarians/EntityChiefBarbarianRaider.java` | 39 |
| 83 | `core/entity/mobs/raider/barbarians/package-info.java` | 3 |
| 84 | `core/entity/mobs/raider/drownedpirates/EntityDrownedArcherPirateRaider.java` | 39 |
| 85 | `core/entity/mobs/raider/drownedpirates/EntityDrownedCaptainPirateRaider.java` | 42 |
| 86 | `core/entity/mobs/raider/drownedpirates/EntityDrownedPirateRaider.java` | 36 |
| 87 | `core/entity/mobs/raider/egyptians/EntityArcherMummyRaider.java` | 23 |
| 88 | `core/entity/mobs/raider/egyptians/EntityMummyRaider.java` | 26 |
| 89 | `core/entity/mobs/raider/egyptians/EntityPharaoRaider.java` | 39 |
| 90 | `core/entity/mobs/raider/egyptians/package-info.java` | 3 |
| 91 | `core/entity/mobs/raider/norsemen/EntityNorsemenArcherRaider.java` | 32 |
| 92 | `core/entity/mobs/raider/norsemen/EntityNorsemenChiefRaider.java` | 44 |
| 93 | `core/entity/mobs/raider/norsemen/EntityShieldmaidenRaider.java` | 34 |
| 94 | `core/entity/mobs/raider/norsemen/package-info.java` | 3 |
| 95 | `core/entity/mobs/raider/pirates/EntityArcherPirateRaider.java` | 23 |
| 96 | `core/entity/mobs/raider/pirates/EntityCaptainPirateRaider.java` | 37 |
| 97 | `core/entity/mobs/raider/pirates/EntityPirateRaider.java` | 26 |
| 98 | `core/entity/mobs/raider/pirates/package-info.java` | 3 |
| 99 | `core/entity/mobs/registry/MobAIRegistry.java` | 173 |

**Contrôle d'exhaustivité des 36 types concrets.** `ModEntities.java:37-85` déclare **18** types de
raid et `:89-123` **18** types de camp ; les deux familles sont exactement les 36 fichiers ci-dessus
(18 en `raider/`, 18 en `camp/`), mesuré par `grep -cE 'core/entity/mobs/(raider|camp)/.*/Entity.*\.java'`
→ 18 et 18. `ModEntities.getRaiders()` (`:125-148`) en liste 18, et
`data/minecolonies/tags/entity_types/raiders.json` en cite les mêmes 18.

---

## 2. Ce que fait chaque fichier, et ce qui est portable

Trois verdicts, et un seul vocabulaire :

- **règle pure** — décision sans monde : arithmétique d'attributs, seuils, filtres de cible, ordre des
  écritures. Portable tel quel, testable sans partie en cours.
- **monde** — lit ou écrit le `Level` (spawn, blocs, navigation, entités voisines) : refusé par le
  port comme *implémentation*, mais la **décision** qu'il porte est portable ; c'est le SDK
  (`host/*.rs`) qui exécute.
- **présentation** — son, texture, modèle, renderer : refusé (postes 10 et 11 de `GAP_CODE.md`).

### 2.1 Les socles (2 fichiers, 973 lignes)

| Fichier | Ce qu'il fait | Verdict |
|---|---|---|
| `AbstractEntityMinecoloniesMonster.java` (422) | La base de **tout** mob hostile de MineColonies : une `ThreatTable` par entité (`:76`), remplie dans `hurt` et partagée avec les congénères dans un rayon de 20 (`:295-305`) ; une machine d'état `TickRateStateMachine` (`:81`) tiquée tous les `ENTITY_AI_TICKRATE` (`:279-282`) ; l'équipement posé à la construction (`:102`) ; un compteur de collisions qui neutralise `pushEntities` au-delà de 50 (`:71`, `:122-151`) ; `spawnPos` sauvé en NBT (`:331-348`) ; `initStatsFor` (armure = `difficulty * ARMOR`, PV et dégâts posés) (`:243-252`) ; les sons d'ambiance, de dégât et de mort par `RaiderType` (`:208-224`) ; l'interdiction de changer de dimension (`:229-234`) ; le refus des dégâts entre monstres (`:290-293`) et le despawn en paisible (`:418-421`). | **mixte** : PV/armure/dégâts (`:243-252`), table de menace, compteur de collisions, `spawnPos` → règle pure ; `push`/`pushEntities`, sons, navigation, `decreaseAirSupply` → monde/présentation |
| `AbstractEntityMinecoloniesRaider.java` (551) | Le raider **de raid** : 40 ticks d'invulnérabilité au spawn (`:114`, `:275-282`) ; l'immunité temporaire aux dégâts d'environnement puis un plancher de PV qui dépend de la difficulté (`:425-450`, `:486-490` : `min(difficulty/10 + 0.2, 0.6)`) ; le renvoi d'épines 1 fois sur 5 au-dessus de 30 dégâts (`:59-64`, `:462-465`) ; la mise à l'échelle des dégâts joueur `min(damage, 7)` converti à 3 % des PV max, ×`(1 + niveau_enchant/5)` (`:49-54`, `:467-473`) ; le despawn à 30 minutes (`:36`, `:219-222`) ; l'enregistrement auprès de la colonie et de l'événement (`:403-413`) puis le désenregistrement à la mort et au retrait (`:380-388`, `:415-423`) ; la sauvegarde `TAG_TIME`/`TAG_COLONY_ID`/`TAG_EVENT_ID` et le rejet d'une entité rechargée sans colonie (`:224-263`) ; le passage de raid d'une colonie voisine, 1 chance sur 20 par changement de chunk (`:66-69`, `:307-314`, `:356-365`) ; l'aura de vitesse du chef à 7 blocs toutes les 120 ticks (`:61-69`, `:328-343`) ; `getTeamId() == -1` pour tous (`:545-550`). | **mixte, majoritairement pure** : tout le bloc `hurt`/`aiStep`/`despawn`/enregistrement est de la règle ; seuls `getNavigation`, `changeDimension`, `finalizeSpawn` et le son touchent le monde/présentation |

### 2.2 Les utilitaires et le registre (4 fichiers, 514 lignes)

| Fichier | Ce qu'il fait | Verdict |
|---|---|---|
| `RaiderMobUtils.java` (221) | L'attribut maison `mc_mob_damage` (`:45`, `RangedAttribute` 2.0/1.0/20) ; le calcul de difficulté (`setMobAttributes`, `:68-85`) : portée de suivi `FOLLOW_RANGE*2`, vitesse `0.25` ou `×1.2` au-delà de 2.4 de difficulté, dégâts = `ATTACK_DAMAGE + difficulty * min(raidLevel/400, 3)`, PV = `getHealthBasedOnRaidLevel(raidLevel) * difficulty` avec `max(10, 10 + raidLevel*0.025)` (`:93-96`) ; `spawn()` (`:108-148`) qui crée `n` entités en spirale de 6×6 autour du point, les oriente au hasard, les ajoute, puis `setColony`+`setEventID`+`registerWithColony` ; `setEquipment()` (`:155-202`) qui choisit l'arme et l'armure selon les interfaces marqueurs ; `getBarbariansCloseToEntity` (`:211-220`). | **mixte** : `:42-96` et `:155-202` = règle pure et données ; `:108-148` et `:211-220` = monde (`spawn`, requête de voisinage) |
| `RaiderType.java` (14) | Enum `AMAZON, BARBARIAN, EGYPTIAN, NORSEMAN, PIRATE` — sert d'index aux sons (`AbstractEntityMinecoloniesMonster.java:210`) et à la texture. | **données pures** (5 valeurs) |
| `registry/IMobAIRegistry.java` (106) | L'interface du registre d'IA : deux producteurs de `Goal` (avec et sans prédicat), un producteur d'`IStateAI`, deux accesseurs `Multimap`. | **données pures** (contrat) |
| `registry/MobAIRegistry.java` (173) | **La table d'IA des mobs**, et c'est le fichier le plus dense du lot pour sa taille : `FloatGoal` (priorité 0, sauf noyés), `EntityAIInteractToggleAble(FENCE_TOGGLE)` (3), `EntityAIBreakDoor` (3), `LookAtPlayerGoal(Player)` (5), `LookAtPlayerGoal(EntityCitizen)` (6), `RaiderMeleeAI` (sauf archers), `RaiderRangedAI` (si `IRangedMobEntity`), `RaiderWalkAI` (si raider), `CampWalkAI` (sinon) — `:46-58` ; l'ordre d'application est **état-d'abord, cibles, puis buts** (`:91-116`). | **règle pure** (une table : prédicat → tâche → priorité) |

### 2.3 Les cinq IA (5 fichiers, 669 lignes)

| Fichier | Ce qu'il fait | Verdict |
|---|---|---|
| `aitasks/RaiderMeleeAI.java` (97) | Attaque au corps à corps : les dégâts viennent de `mc_mob_damage` et **la source de dégâts porte le nom de l'entité** (`:42-50`, `MOD_ID` + clé de traduction) ; portée `2.5` ou `+0.4` au-delà de 1.9 de difficulté (`:57-60`) ; délai 30 ticks (`:63-66`) ; vitesse `1.2` ou `×1.2` au-delà de 2.3 (`:69-77`) ; cibles = tag `raider_targets` non invisibles ou joueur non créatif/spectateur (`:80-84`) ; persécution à 64 blocs (`:87-90`). | **règle pure** (les cinq décisions sont des fonctions) |
| `aitasks/RaiderRangedAI.java` (209) | Le tir : flèche créée par `CombatUtils`, pénétration des fluides à `0.99` d'inertie (`:106-110`), dégâts de base = `mc_mob_damage` (`:112`), cible volante comptée et après 5 ticks → perce-armure + feu 10 s + dégâts 10 (`:80-98`, `:113-118`), perce à 2 au-delà de 3.0 de difficulté (`:120-123`), cadence 60 ticks (10 sur cible volante) (`:38`, `:156-164`), bras levé 40 ticks avant (`:43`, `:167-175`), portée `20 * max(difficulty, 2)` (`:150-153`), hauteur de son aléatoire (`:144-147`), persécution à 80 blocs (`:204-208`). | **règle pure** (le projectile lui-même est monde) |
| `aitasks/RaiderWalkAI.java` (147) | La marche du raider : pendant `PREPARING` d'un `HordeRaidEvent`, vers un campfire au hasard (`:69-73`, `:129-145`) ; sinon bâtiment au hasard **toutes les 240 s** (`:76-85`), waypoint choisi par `ShipBasedRaiderUtils.chooseWaypointFor` (`:82`) avec une vitesse `1.8` quand le waypoint est à plus de 50 blocs du premier (`:83`), errance dans le bâtiment à 25 % de chance (`:86-99`), demi-tour si le chemin est fini (`:105-120`) ; coupe l'immunité d'environnement dès l'arrivée en `PROGRESSING` (`:74`). | **règle pure en apparence, monde en pratique** : les décisions sont pures, mais trois entrées (`waypoints`, `randomBuilding`, `campfire`) **ne sont pas portées** → voir §4 M-C |
| `aitasks/CampWalkAI.java` (57) | La marche du **camp** : une boîte de 21×11×21 autour de `spawnPos` (ou de la position courante), une marche aléatoire dedans toutes les 30 s (`:40`, `:46-56`). | **règle pure** |
| `aitasks/EntityAIBreakDoor.java` (159) | Casser une porte : uniquement en difficulté ≥ 2 et si `raidersbreakdoors` (`:90-94`) ; `breakChance` dérivé de la dureté **et du nombre de raiders à 5 blocs** (`:97-114`) ; la recherche `MECHANIC_ENHANCED_GATES` accélère (diviseur + force) (`:103-110`) ; ouvre une porte de clôture (`AbstractBlockGate.removeGate`) au dernier tick (`:148-155`) ; alerte les gardes à 100 blocs et déplace leur point de patrouille à 3 blocs du côté colonie (`:116-145`) ; `setCanBeStuck(false)` pendant la casse (`:70-75`, `:77-85`). | **règle pure** (les écritures de bloc et le déplacement de patrouille sont des décisions, pas du rendu) |

### 2.4 Les six `Abstract` de famille (12 fichiers, 945 lignes)

Chaque famille a **deux** classes abstraites, une pour le raid (`…Raider`) et une pour le camp
(`AbstractEntity…`) ; elles diffèrent par la classe mère (`AbstractEntityMinecoloniesRaider` vs
`AbstractEntityMinecoloniesMonster`) et par trois choses mesurées.

| Fichier | Lignes | Ce qu'il ajoute, et où c'est mesuré |
|---|---:|---|
| `amazons/AbstractEntityAmazonRaider.java` | 63 | `getRaiderType()=AMAZON`, vitesse de nage `1.9` (`:22`, `:59-62`), son d'ambiance 1/100 (`:35-44`), `checkSpawnRules=true` (`:46-50`). **Rien d'autre.** |
| `amazons/AbstractEntityAmazon.java` (camp) | 64 | Idem **plus** `initStatsFor(BARBARIAN_BASE_HEALTH*(difficulty+0.1), difficulty+0.1, ATTACK_DAMAGE*difficulty)` à la construction (`:33`). |
| `barbarians/AbstractEntityBarbarianRaider.java` | 55 | `getRaiderType()=BARBARIAN`, nage `2.0` (`:20`), son 1/100. **Pas de `checkSpawnRules`.** |
| `barbarians/AbstractEntityBarbarian.java` (camp) | 56 | Idem **plus** `initStatsFor` à la construction (`:31`). |
| `egyptians/AbstractEntityEgyptianRaider.java` | 63 | `getRaiderType()=EGYPTIAN`, nage `1.7` (`:22`), son 1/100, `checkSpawnRules=true`. |
| `egyptians/AbstractEntityEgyptian.java` (camp) | 64 | Idem **plus** `initStatsFor` à la construction (`:31`). |
| `pirates/AbstractEntityPirateRaider.java` | 97 | `getRaiderType()=PIRATE`, nage `2.3` (`:24-26`), **4 textures** (`:31`, `:36`, `:47`), coûts de nage `2.5`/`1.1` sur la navigation (`:77-84`), son 1/100, `checkSpawnRules=true`. |
| `pirates/AbstractEntityPirate.java` (camp) | 80 | Idem **plus** `initStatsFor` à la construction (`:40`). |
| `vikings/AbstractEntityNorsemenRaider.java` | 85 | `getRaiderType()=NORSEMAN`, nage `2.3`, **3 textures** (`:29`), `getVoicePitch` aléatoire (`:53-57`), coûts de nage sur la navigation (`:65-72`), son 1/100, `checkSpawnRules=true`. |
| `vikings/AbstractEntityNorsemen.java` (camp) | 86 | Idem **plus** `initStatsFor` à la construction (`:40`). |
| `drownedpirate/AbstractDrownedEntityPirateRaider.java` | 118 | **La plus riche des six** : réécrit `getNavigation()` en entier — vitesse de nage `3.0`, `setSpeedModifier(0.5)`, coûts de nage/plongée **à zéro**, `withWalkUnderWater`, `passDanger` (`:72-99`) ; `decreaseAirSupply` ne consomme rien (`:101-105`) ; son de noyé selon l'eau (`:51-58`) ; `checkSpawnObstruction` (`:60-64`). |
| `drownedpirate/AbstractDrownedEntityPirate.java` (camp) | 114 | Même chose **plus** `initStatsFor` à la construction (`:44`). |

### 2.5 Les 36 classes concrètes (36 fichiers, 1 137 lignes) — sept variantes de statistiques seulement

Le fichier le plus long fait 44 lignes ; **six** ne contiennent qu'un constructeur. Ce que chaque
classe ajoute, mesuré par `grep -n 'initStatsFor|penetrateFluids|setBaseValue|moveControl|setCustomName|public static final'`
sur les 36 fichiers :

| Variante | Code | Fichiers qui la portent |
|---|---|---|
| **V1 chef** (armure `difficulty*2`, dégâts `+1`, PV `×1.5`) | `EntityChiefBarbarianRaider.java:33-37`, `camp/EntityChiefBarbarian.java:32-36`, `EntityAmazonChiefRaider.java:33-37` (armure `difficulty*2*2`), `camp/EntityAmazonChief.java`, `camp/EntityNorsemenChief.java` | 5 |
| **V2 pharaon** (armure `difficulty*2`, dégâts `+1`, PV `×4.5`) | `EntityPharaoRaider.java:33-37`, `camp/EntityPharao.java:33-37` | 2 |
| **V3 chef norse** (armure `difficulty*2 + 15`, dégâts `+1`, PV inchangés ; constantes `BASE_NORSE_ARMOR=15`, `NORSE_HEALTH_REDUCTION_FACTOR=1.25` déclarées ici, `:20-21`) | `EntityNorsemenChiefRaider.java:35-43` | 1 (+1 camp sans le `+15`) |
| **V4 capitaine pirate** (armure `-1`, dégâts `+2`, PV `×1.3`) | `EntityCaptainPirateRaider.java:32-35`, `camp/EntityCaptainPirate.java:32-35` | 2 |
| **V5 capitaine noyé** (armure `-1`, dégâts inchangés, PV `×2.0`, **2 % de chance de s'appeler « Davy Jones »**) | `EntityDrownedCaptainPirateRaider.java:32-40`, `camp/EntityDrownedCaptainPirate.java` | 2 |
| **V6 noyé** (armure `0.25`, PV `×1.5`) | `EntityDrownedPirateRaider.java:31-33`, `camp/EntityDrownedPirate.java`, `EntityDrownedArcherPirateRaider.java:34-36` (avec `penetrateFluids`, `:26`), `camp/EntityDrownedArcherPirate.java` (idem) | 4 |
| **V7 shieldmaiden / archer norse** (PV `/1.25`, armure `15` pour la seule shieldmaiden) | `EntityShieldmaidenRaider.java:31-32`, `EntityNorsemenArcherRaider.java:30` | 2 |
| **Aucune** (constructeur seul) | — | **18** : raid = `EntityBarbarianRaider`, `EntityArcherBarbarianRaider`, `EntityAmazonSpearmanRaider`, `EntityArcherAmazonRaider`, `EntityArcherPirateRaider`, `EntityArcherMummyRaider`, `EntityMummyRaider` (pose un `MovementHandler`, `:24`), `EntityPirateRaider` (idem, `:24`) ; camp = `EntityArcherBarbarian`, `EntityBarbarian`, `EntityAmazonSpearman`, `EntityArcherAmazon`, `EntityNorsemenArcher`, `EntityShieldmaiden`, `EntityMummy` (`MovementHandler`, `:24`), `EntityArcherMummy`, `EntityArcherPirate`, `EntityPirate` (idem, `:24`) |

V1+V2+V3+V4+V5+V6+V7 = **18** fichiers ; constructeur seul = **18** ; total 36. ✔

**Deux asymétries mesurées entre raid et camp, à ne pas lisser :** `raider/norsemen/EntityShieldmaidenRaider`
réduit les PV et pose 15 d'armure (`:31-32`) alors que `camp/norsemen/EntityShieldmaiden` ne fait rien ;
`raider/norsemen/EntityNorsemenArcherRaider` réduit les PV (`:30`) alors que
`camp/norsemen/EntityNorsemenArcher` ne fait rien. Le camp n'est **pas** une copie du raid.

### 2.6 Les 26 interfaces marqueurs d'API + `IAnimalColonyHandler` (27 fichiers, 313 lignes)

| Interface | Ce qu'elle transporte | Verdict |
|---|---|---|
| `IRangedMobEntity` (25) | Deux **valeurs par défaut** : `getAttackDelayModifier()=1` (`:15-18`), `penetrateFluids()=true` (`:24`). C'est la seule interface qui porte de la règle. | règle pure |
| `ISpearmanMobEntity` (9) / `IArcherMobEntity` (9) | Marqueurs étendant `IRangedMobEntity` : ils sélectionnent `RaiderRangedAI` (`MobAIRegistry.java:55`) et l'arme (`RaiderMobUtils.java:165-172`). | données |
| `IMeleeMobEntity` (7) / `IChiefMobEntity` (7) | Marqueurs : sélectionnent `RaiderMeleeAI`, et l'épée+armure de mailles du chef (`RaiderMobUtils.java:157-180`). | données |
| `ICustomAttackSound` (15) | Un son d'attaquant par projectile (`:14`). | présentation |
| `IAmazonEntity` (13) / `IBarbarianEntity` (10) / `IEgyptianEntity` (10) / `IPirateEntity` (10) / `INorsemenEntity` (11) | Marqueurs de famille ; **`IAmazonEntity` et `IPirateEntity` étendent `ICapabilitySerializable<CompoundTag>`** — c'est la capacité Forge posée sur l'entité, donc, côté port, un `AttachmentType` (`IAmazonEntity.java:8`, `IPirateEntity.java:8`). `IPirateEntity` étend aussi `CommandSource` (`:7`). | données |
| 15 interfaces de rôle (`IAmazonChief`, `IAmazonSpearman`, `IArcherAmazon`, `IArcherBarbarianEntity`, `IChiefBarbarianEntity`, `IMeleeBarbarianEntity`, `IArcherMummyEntity`, `IMeleeMummyEntity`, `IPharaoEntity`, `IArcherPirateEntity`, `ICaptainPirateEntity`, `IMeleePirateEntity`, `IArcherNorsemenEntity`, `IMeleeNorsemenEntity`, `INorsemenChiefEntity`) | Aucun corps : elles ne font que composer les marqueurs précédents (ex. `IAmazonChief extends IChiefMobEntity, IArcherAmazon`, `:5-8`). | données |
| `IAnimalColonyHandler` (52) | Le contrat animal↔colonie (hors raid). | données |

### 2.7 Hors raid, dans le même périmètre (3 fichiers, 1 017 lignes)

| Fichier | Lignes | Pourquoi il est hors tranche |
|---|---:|---|
| `core/entity/mobs/EntityMercenary.java` | 577 | Le **mercenaire embauché** : il vole les bâtiments et se bat pour la colonie (`:1-60`), il n'appartient à aucun événement de raid. Il partage `AbstractFastMinecoloniesEntity`, `RaiderConstants` et les items, mais aucune de ses règles n'est sur le chemin d'un raid. → tranche T9, dernière. |
| `core/entity/mobs/EntityMercenaryAI.java` | 273 | L'IA du précédent (`Goal` : vol, poursuite à 50 blocs, blocage à 10). |
| `core/entity/mobs/AnimalColonyHandler.java` | 167 | Lie un **animal** (vache, mouton) à une colonie : enregistrement, nom, propriété. Aucun rapport avec un raider. |

**Contrôle d'addition** (il tombe juste, ce qui vaut preuve que le découpage est exhaustif) :
973 + 514 + 669 + 945 + 1 137 + 313 + 1 017 = **5 568**, plus les **10 `package-info.java`
(30 lignes)** = **5 598 lignes sur 99 fichiers**.

### 2.8 Ce que le lot **ne contient pas**, et qui est indispensable

Mesuré en lisant les imports : ces fichiers sont hors des deux dossiers mais appelés par eux.

| Fichier | Lignes | Qui l'appelle |
|---|---:|---|
| `core/colony/events/raid/RaiderConstants.java` | 116 | **23 des 99 fichiers du lot** (mesuré par `grep -l`) : toutes les valeurs (PV de base, échelles, priorités, portées) |
| `core/colony/events/raid/RaidManager.java` | 1 253 | `getRandomBuilding()` (`:881`), `setPassThroughRaid()` (`:1100`) |
| `core/colony/events/raid/HordeRaidEvent.java` | 563 | `getWayPoints()` (`:549-552`), `getRandomCampfire()` (`:313-320`) |
| `core/colony/events/raid/pirateEvent/ShipBasedRaiderUtils.java` | 464 | `chooseWaypointFor` (`:438-463`), `createWaypoints` (`:332`) |
| `core/generation/defaults/DefaultDamageTypeProvider.java` | ~100 | 33 `damage_type` dont 18 de raid et 15 de camp (`:45-85`) |
| `api/entity/ModEntities.java` | 148 | les 36 noms de types (`:37-123`) et `getRaiders()` (`:125-148`) |
| `api/entity/ai/combat/threat/*` | 376 | `ThreatTable` — **déjà porté** (`src/entity_ai/threat.rs`) |
| `core/entity/ai/combat/AttackMoveAI.java` | ~250 | la machine de combat — **déjà portée en règles** (`src/entity_ai/combat.rs`) |

---

## 3. Découpage en 9 tranches de 400 à 900 lignes de Rust

**Comment les tranches sont découpées.** Par **dépendance de lecture**, pas par fichier Java : une
tranche est ce qu'un agent peut écrire, compiler et tester **sans attendre aucune tranche hors de sa
colonne « Dépend de »**. Les 36
classes concrètes ne sont jamais une tranche (elles font 1 137 L et 18 d'entre elles n'ont aucun corps
utile) : elles deviennent des **lignes de table**.

| # | Tranche | Fichiers Rust (dans `src/entity_mobs/`) | Java source | Estimé (L) | Dépend de |
|---|---|---|---:|---:|---|
| **T1** | valeurs + courbe de statistiques | `constants.rs`, `stats.rs` (+ `tests.rs`) | `RaiderConstants` (116), `RaiderMobUtils:42-96`, `AbstractEntityMinecoloniesMonster:243-252`, `:319-328`, les 7 variantes `initStatsFor` | **700** | rien |
| **T2** | les 36 types et leur équipement | `types.rs`, `equipment.rs` | `ModEntities:37-148`, `RaiderMobUtils:155-202`, `RaiderType` (14), les 26 interfaces marqueurs, `DefaultDamageTypeProvider:45-85` | **700** | T1 |
| **T3** | faire apparaître un raider | `spawn.rs`, `state.rs` | `RaiderMobUtils:108-148` + `:68-85`, `AbstractEntityMinecoloniesRaider:367-378`, `:403-413`, `AbstractEntityMinecoloniesMonster:94-116` | **600** | T1, T2 |
| **T4** | le raider vit, encaisse, meurt, se désenregistre | `life.rs`, `damage.rs` | `AbstractEntityMinecoloniesMonster` (422) + `AbstractEntityMinecoloniesRaider` (551) | **900** | T1, T3 |
| **T5** | frapper : corps à corps et tir | `melee.rs`, `ranged.rs` | `RaiderMeleeAI` (97), `RaiderRangedAI` (209), `IRangedMobEntity` (25), `ICustomAttackSound` (15) | **800** | T1, T2, T4 |
| **T6** | marcher vers la colonie, ou errer dans le camp | `walk.rs`, `waypoint.rs` | `RaiderWalkAI` (147), `CampWalkAI` (57), `ShipBasedRaiderUtils.chooseWaypointFor:438-463`, `RaidManager.getRandomBuilding:881-910`, `HordeRaidEvent:313-320`, `:549-552` | **650** | T1, T4 |
| **T7** | portes et clôtures | `doors.rs` | `EntityAIBreakDoor` (159) + `AbstractBlockGate.removeGate` + `MobAIRegistry:46-58` (la table) | **550** | T1, T4 |
| **T8** | les 18 camps, et pourquoi ils ne sont pas une copie du raid | `camps.rs` | `camp/**` (18 × 24-42), `AbstractEntity*` camp (6 × 56-114), `AbstractEntityMinecoloniesMonster:122-151` | **450** | T1, T2, T4, T6 |
| **T9** | *(optionnelle, hors chemin de raid)* le mercenaire | `mercenary.rs`, `mercenary_ai.rs` | `EntityMercenary` (577), `EntityMercenaryAI` (273) | **800** | T1, T4 |
| | | | | **≈6 150** | |

**Contrôle du total.** 5 568 L de Java de code → ≈6 150 L de Rust, soit **×1,10** — dans la fourchette
mesurée du port (`GAP_CODE.md:652-658` : ×0,94 à ×1,56) et **dans** les « 4 500 à 7 000 » annoncés,
T9 comprise. **T1 à T8 font ≈5 350 L**, dont ~1 400 L de tests.

**Ce que chaque tranche livre, en une phrase.**

- **T1** — toutes les constantes du lot avec leur `fichier:ligne`, et la seule fonction qui décide des
  PV, de l'armure, des dégâts et de la vitesse d'un raider. Aucune entité, aucun hook : de
  l'arithmétique et 36 jeux d'attributs.
- **T2** — les 36 identifiants, leur famille, leur rôle (mêlée / archer / lancier / chef), leur
  équipement, leur type de dégâts et leur `damage_type` — une table, pas 36 classes.
- **T3** — un raider **existe** : il apparaît à une position, reçoit ses attributs et son équipement,
  s'enregistre auprès d'un événement et sauvegarde de quoi se retrouver.
- **T4** — un raider **vit** : invulnérabilité de spawn, plancher de dégâts d'environnement, épines,
  mise à l'échelle des dégâts joueur, aura du chef, despawn à 30 min, désenregistrement à la mort.
- **T5** — un raider **frappe** : portée, cadence, dégâts typés par famille, persécution, perce-armure,
  cibles volantes, filtre `raider_targets`.
- **T6** — un raider **va quelque part** : bâtiment au hasard toutes les 240 s, waypoint le plus
  proche, campfire en `PREPARING`, errance de camp dans 21×11×21.
- **T7** — un raider **entre** : casse une porte selon la difficulté et le nombre de congénères,
  accélère avec `MECHANIC_ENHANCED_GATES`, ouvre les clôtures, alerte les gardes à 100 blocs.
- **T8** — les **camps** : mêmes types, autre comportement (marche aléatoire au lieu du raid), et les
  deux asymétries mesurées entre raid et camp (§2.5) sont testées, pas lissées.
- **T9** — le mercenaire, qui n'est sur aucun chemin de raid et peut attendre.

---

## 4. Primitives présentes, primitives manquantes

### 4.0 Ce que le SDK fournit déjà (et qui rend le poste 1 faisable)

Le contraire de ce que supposait `GAP_CODE.md:733-736` : **rien ne manque au niveau enregistrement**.

| Besoin Java | Primitive disponible | Où |
|---|---|---|
| `new EntityType` par raider (`ModEntities:37-123`) | un **type de contenu** qui copie un mob vanilla | `docs/modding/src/how-to/content-mods.md:552-553` (« copies a vanilla type … or a living mob ») ; c'est ce que fait déjà `data/minecolonies/horizon/entity_type/citizen.json` |
| `EntityAttributeCreationEvent.put(...)` (`MineColonies.java:222-258`) | `EntityAttributeDeclaration{id, template, attributes}` | `crates/horizon-mod-vocab/src/parts/entity_attributes.rs:4-10` ; `docs/…/content-mods.md:703-706` |
| `registerGoals` + `MobAIRegistry.applyToMob` | `EntityPart::register_goals` (natif seulement) | `crates/horizon-mod-vocab/src/parts/entities.rs:140-142`, `:187-188` ; `docs/…/entity-parts-and-mob-goals.md` |
| attribut maison `mc_mob_damage` (`RaiderMobUtils:45`) | `Registrar::declare_attribute` + `widen_attribute_bounds` | `docs/…/content-mods.md:639-646`, `:669-672` |
| `RaiderMobUtils.spawn()` (`:108-148`) | `LevelRef::spawn_mob(kind, pos, reason)` | `crates/horizon-mod-vocab/src/host/levels.rs:795-810` ; déjà utilisé en `src/hire.rs:154-161` |
| `finalizeSpawn` + `setEquipment` | `finalize_spawn` + `UnspawnedMobEdits::set_equipment` | `crates/horizon-mod-vocab/src/hooks/finalize_spawn.rs:4-38` |
| `registerWithColony` / `unregisterEntity` / `onEntityDeath` | **déjà porté** | `src/manager_05/events.rs:363-380` (`register_entity`, `unregister_entity`, `entity_died`) |
| `ThreatTable` (`:76`) | **déjà porté** | `src/entity_ai/threat.rs:361-617` |
| `AttackMoveAI` (`RaiderMeleeAI` en hérite) | **déjà porté en règles** | `src/entity_ai/combat.rs:119-422` |
| `PathingStuckHandler` (`:184-196`) | **déjà porté en règles** | `src/entity_pathfinding/stuck.rs:181-288` |
| `hurt` d'une entité par un type de dégâts | `EntityRef::hurt(damage_type, amount, direct, causing)` | `crates/horizon-mod-vocab/src/host/entities.rs:612-619` |
| intercepter les dégâts subis (épines, plancher) | `living_damage_pre` | `crates/horizon-mod-vocab/src/hooks/living_damage_pre.rs:4-32` |
| `removeWhenFarAway` / `shouldDespawn` | `mob_despawn` | `crates/horizon-mod-vocab/src/hooks/mob_despawn.rs:4-22` |
| `changeDimension → null` (`Raider:236-241`) | `entity_travel_to_dimension` (annulable) | `crates/horizon-mod-vocab/src/hooks/entity_travel_to_dimension.rs:4-12` |
| `getEntitiesOfClass` (`:299`, `RaiderMobUtils:211`) | `LevelRef::entities_in(min, max)` | `crates/horizon-mod-vocab/src/host/levels.rs:282-288` |
| PV, armure, vitesse, équipement d'un mob vivant | `set_health`, `set_attribute_base`, `set_equipment`, `add_effect` | `crates/horizon-mod-vocab/src/host/living.rs:436`, `:521`, `:533`, `:357` |
| état par entité **sauvegardé** | `AttachmentType<T>` + `AttachmentCodec` (`copy_on_death`, `sync`) | `crates/horizon-mod-vocab/src/entity/attachment_holder.rs:14-24` + `crates/horizon-mod-runtime/src/attachments.rs:362-372` |
| tests sans partie | `FakeHost`, `FakeMob`, `Call::Spawn` | `src/harness/host.rs:313`, `src/harness/calls.rs:27-61` |

**Correction explicite d'une affirmation du port.** `src/entity_ai/threat/MANQUANT.md` §1 dit
« Aucun état sauvegardé pour une `EntityPart` » et en conclut que la table de menace d'un raider est
perdue au rechargement. La première moitié est vraie (**il n'y a pas de `PartState` pour les
entités**, contrairement aux block entities) ; la conclusion est **fausse pour un raider** :
`AttachmentType` a un `codec` optionnel, qualifié de « optional on-disk representation »
(`crates/horizon-mod-runtime/src/attachments.rs:359-362`), donc une valeur d'attachement **est
sauvegardée** avec l'entité. T3 sauvegarde `{colony_id, main_pos, event_id, spawn_time, difficulty}`
par ce chemin, et la table de menace peut suivre si on l'y met. Le `MANQUANT.md` du module `threat`
reste exact sur ce qu'il visait (état de **Part**) ; il ne faut pas en hériter l'idée qu'un raider ne
peut rien retenir.

### 4.1 Les primitives manquantes, nommées

Sept manques, dont **six dans le port** (M-1 à M-6) et **un dans le SDK** (M-7). Aucun n'est un refus
de principe : chacun a une signature.

| Id | Ce qui manque | Signature qui ferme le trou | Coût si absent |
|---|---|---|---|
| **M-1** | trouver une colonie par identifiant, comme `IColonyManager.getColonyByWorld(id, level)` (`AbstractEntityMinecoloniesRaider.java:253`) | `pub fn colony_by_id(host: &dyn Host, level: LevelRef, id: i32) -> Option<(Colony, [i32; 3])>` dans `src/wiring.rs`, appuyé sur un index de colonies (le « claim map » que `src/wiring.rs:32-37` déclare manquant) | un raider rechargé ne retrouve pas sa colonie. **Contournable** sans index : sauver `main_pos` dans l'attachement (§4.0) et lire `record_at` — c'est ce que fait T3 |
| **M-2** | la lecture d'un record depuis une position | rendre `src/wiring.rs:249 record_at` → `pub(crate) fn record_at(...)` (elle est privée aujourd'hui) | T3 dupliquerait la lecture du compound de colonie, ce que la règle 6 interdit |
| **M-3** | les waypoints d'un raid | `impl events::raid::Raid { pub fn waypoints(&self) -> &[[i32; 3]]; }` (lire `wayPoints`, `HordeRaidEvent.java:549-552`, sauvé `:515`, `:533`) | `RaiderWalkAI:78-82` ne peut pas choisir de waypoint : le raider marche en ligne droite |
| **M-4** | un campfire au hasard | `pub fn campfire(&self, roll: u32) -> Option<[i32; 3]>` (`HordeRaidEvent.java:313-320` : `campFires.get(random.nextInt(size))`, `null` si vide) | pas de phase `PREPARING` jouable (`RaiderWalkAI:129-145`) |
| **M-5** | un bâtiment au hasard, avec son compteur d'usage | `pub struct Chooser { usage: i32, last: Option<[i32;3]> }` + `pub fn next(&mut self, roll: usize, raider_amount: i32, buildings: &[[i32;3]]) -> Option<[i32;3]>` (`RaidManager.java:881-910` : recompute tous les `max(6, raiderAmount/3)`, alerte les gardes à 75 blocs de l'ancien) | le raider n'a pas de cible de marche |
| **M-6** | le choix de waypoint et la génération de waypoints | `pub fn choose_waypoint_for(waypoints: &[[i32;3]], start: [i32;3], target: [i32;3]) -> [i32;3]` (`ShipBasedRaiderUtils.java:438-463`, **règle pure déjà écrite en Java**) et `create_waypoints` (`:332`, monde) | `RaiderWalkAI:82` sans entrée |
| **M-7** | tirer une flèche | `pub fn shoot_arrow(&mut self, shooter: LivingRef, at: EntityRef, damage: f64, speed: f32) -> Option<ProjectileRef>` (`CombatUtils.createArrowForShooter:46` + `shootArrow:80`) — ou étendre `spawn_projectile_from_rotation` (`host/projectiles.rs:33-40`) aux flèches | `RaiderRangedAI` ne peut pas tirer : la doc du SDK énumère les types acceptés (snowball, œuf, perle, potion, bouteille d'expérience, charge de vent, `content-mods.md:575-578`) et **`minecraft:arrow` n'y est pas** → `a verifier` par une mesure, mais la liste est explicite |

**Deux manques de contenu, pas d'API** (ils se règlent en écrivant un fichier, pas du code) :

- **M-8a** les **33** `damage_type` du lot : 18 pour les raids (`DefaultDamageTypeProvider.java:45-65`)
  et 15 pour les camps (`:67-85`). Mesuré : `data/` n'a **aucun** `damage_type` de MineColonies
  (`find data -path '*damage_type*'` ne rend que trois tags `minecraft:`) ; sans eux
  `EntityRef::hurt` refuse (`host/entities.rs:609` : « an unregistered damage type »).
- **M-8b** deux items d'équipement : `minecolonies:chiefsword` et `minecolonies:pharaoscepter`
  (`ModItemsInitializer.java:256`, `:262`) sont **absents** de `data/minecolonies/horizon/item/`. Les
  autres existent : `spear.json`, `iron_scimitar.json`, et les 8 pièces de pirate
  (`pirate_hat/cap`, `pirate_top/chest`, `pirate_legs/leggins`, `pirate_boots/shoes` = les 2 variantes
  de `RaiderMobUtils.java:186-199`). ⚠️ le port nomme l'épée `minecolonies:iron_scimitar` là où Java
  enregistre `scimitar` — divergence de contenu à trancher, pas à deviner.

**Deux non-manques, à dire pour ne pas les chercher** :

- **`setCanBeStuck`** (`EntityAIBreakDoor.java:70-75`, `:77-85`) n'a pas d'équivalent et **n'en a pas
  besoin** : il ne sert qu'à empêcher les dégâts de blocage du **navigateur du moteur** pendant la
  casse. Le port ne possède pas ce navigateur ; `src/entity_pathfinding/stuck.rs:181-288` porte les
  décisions, pas les dégâts.
- **le son d'ambiance / de dégât / de mort** (`AbstractEntityMinecoloniesMonster.java:207-224`,
  `RaiderSounds`) est de la **présentation** : refusé par doctrine (poste 11). Si un jour on le veut,
  la primitive est `fn mob_sound(&mut self, mob: MobRef, slot: SoundSlot, sound: &str, volume: f32,
  pitch: f32) -> bool` — elle n'existe pas (`host/mobs.rs` n'a aucun son) et `sound_play` est un hook
  **client** de lecture, pas une émission par mob.

### 4.2 Primitives par tranche

| Tranche | Présentes (citées) | Manquantes |
|---|---|---|
| **T1** | `src/entity_ai/combat.rs:37-115` (le motif `Tuned`/`TunedF` = une constante + son `fichier:ligne`) ; `src/items/enchant.rs:254` (`damage_multiplier`) pour le facteur `1 + niveau/5` de `:472` | aucune |
| **T2** | `data/minecolonies/horizon/item/` (spear, iron_scimitar, 8 pièces de pirate, mesuré par `ls`) ; `src/generation/tags.rs:199` (`raider_targets`) ; `src/compatibility/markers.rs:120-160` (`RaiderColor`, déjà conscient des raiders) | M-8a, M-8b |
| **T3** | `src/hire.rs:121-161` (le précédent exact : `spawn_mob` puis `move_to`) ; `src/citizen.rs:35-53` (`entity_join_level`) ; `src/harness/host.rs:313` (`FakeHost` sait déjà spawner) ; `src/manager_05/events.rs:363` | M-1, M-2 |
| **T4** | `src/entity_ai/threat.rs:361-617` ; `src/manager_05/events.rs:372` (`entity_died`) ; `src/events/raid.rs:36-79` (`Status`, `Preparing`) ; `src/citizens/needs.rs:68` (`isRaided`) | M-8a (pour `hurt`) ; M-1 pour la relecture après chargement |
| **T5** | `src/entity_ai/combat.rs:159` (`is_entity_valid_target`), `:291` (`move_step`), `:347` (`try_attack`), `:422` (`melee_attack_delay`), `:590` (`notifies_guards`) ; `src/generation/tags.rs:199` ; `src/items/enchant.rs` (dégâts du joueur, pas du raider) | M-7 |
| **T6** | `src/manager_03/raid.rs:175-215` (`SpawnResult`), `:154` (`REQUESTABLE_RAID_TYPES`), `:245` (`min_spawn_distance`) ; `src/events/raid.rs:36-79` (`Status::Preparing`) ; `src/colony/colonie.rs:154` (liste des bâtiments) ; `src/harness/level.rs` | **M-3, M-4, M-5, M-6** |
| **T7** | `src/research/progress.rs:428` (`getEffectStrength`, 0 si absent) ; `src/entity_ai/guard.rs:163` (`temp_patrol_point`), `:540` (le `setTempNextPatrolPoint` de `EntityAIBreakDoor.java:143`) ; `src/colony_world/intent.rs:15-62` (`Change::Break` = `destroyBlock`) ; `src/entity_pathfinding/stuck.rs:26-70` | aucune (M-3/M-5 pour cibler la porte, si T6 n'est pas encore là → `a verifier` : T7 peut recevoir la position en entrée) |
| **T8** | tout T1/T2/T4 + `src/harness/host.rs:220-296` (`mob_goals`, `mob_remove_goal`, `mob_move_to`) | aucune (le camp ne lit ni waypoint ni bâtiment) |
| **T9** | `src/entity_ai/combat.rs`, `src/jobs/` (vol d'items : `src/inventory`) | aucune nouvelle |

### 4.3 Une conséquence d'architecture à trancher une fois, pour tout le lot

Le port est déclaré **`native-mod`** (`horizon-mod.toml` : `[native] game/horizon/mixins` + un
`[[native.loop]] hut-tick`), ce qui autorise `r.entity_part(...)` (`parts/entities.rs:140-142,187-188`
est `#[cfg(not(target_arch = "wasm32"))]`). **Mais `BUILD.md:3` affirme encore que le paquet est un
« mod de code wasm »**, et `src/lib.rs:19-22` justifie des choix par « The mod is **wasm** ». Les deux ne
peuvent pas être vrais. **`a verifier` par l'orchestrateur** : si le paquet repasse wasm, les tranches
T3/T4/T5/T6/T7/T8 perdent `EntityPart` (les buts d'IA) et **seul T1/T2 restent livrables**. Autant le
savoir avant d'écrire la première ligne.

---

## 5. Briefs prêts à coller

Chaque brief est autonome : il nomme le dossier, le contrat, ce qui existe, ce qui ne se fait pas.
La phrase de tête de `AGENTS.md` (« une session par dossier ») et les règles du projet s'appliquent
sans être répétées.

### T1 — valeurs et courbe de statistiques

```
Tranche T1 du poste 1 de GAP_CODE.md : les constantes du lot raider et la seule fonction qui décide
des PV, de l'armure, des dégâts et de la vitesse.

DIR : /home/zaccou/opencode-server/workspace/port-minecolonies/src/entity_mobs/
FICHIERS : constants.rs, stats.rs, tests.rs (n'écris nulle part ailleurs ; ni lib.rs, ni Cargo.toml)
LIS D'ABORD : src/entity_mobs/GAP_RAIDS.md §2.1, §2.5, §4.2 (ligne T1) ; puis
  src/entity_ai/combat.rs:37-115 pour le motif `Tuned` (une constante + son fichier:ligne)
  src/items/enchant.rs:254 (damage_multiplier) pour le facteur d'enchantement de :472

CONTRAT
- constants.rs : les 38 constantes de RaiderConstants.java:13-104 (mesuré : `grep -c 'public static final'` = 38), chacune avec `/// ... RaiderConstants.java:NN`
  et un champ `source`. Aucune valeur inventée : si une valeur manque dans le Java, écris-la comme
  `a verifier` dans une constante documentée, pas au hasard. TICKS_TO_DESPAWN = 20*60*30 (:36),
  BARBARIAN_BASE_HEALTH = 10 (:84), BARBARIAN_HEALTH_MULTIPLIER = 0.025 (:85), ATTACK_DAMAGE = 2.0 (:46),
  ARMOR = 1 (:82), CHIEF_BONUS_ARMOR = 2 (:83), MAX_MELEE_RAIDER_PERSECUTION_DISTANCE = 64 (:74),
  MAX_ARCHER_... = 80 (:75), MELEE_ATTACK_DELAY = 30 (:97), EXTENDED_REACH* (:90-92), ADD_SPEED* (:102-104).
- stats.rs : `health_for_raid_level(level) = max(10, 10 + level*0.025)` (RaiderMobUtils.java:93-96),
  `attack_damage(difficulty, raid_level) = 2.0 + difficulty*min(level/400, 3)` (:76-79),
  `movement_speed(difficulty) = 0.25 ou 0.25*1.2 si difficulty >= 2.4` (:72),
  `follow_range() = 70` (:71 : FOLLOW_RANGE*2), `armor(difficulty) = difficulty*1` (:247),
  `min_health_pct_for_env_damage(difficulty) = min(difficulty/10 + 0.2, 0.6)` (Raider:486-490),
  `scaled_damage(damage, max_health, enchant_level)` (:467-473 : min(damage,7) à 3 % des PV max ×(1+n/5)),
  et la table des 7 variantes `initStatsFor` de §2.5 (chef, pharaon, chef norse, capitaine pirate,
  capitaine noyé, noyé, shieldmaiden/archer norse) — une enum + une fonction, pas 36 classes.

TESTS (au moins 40, sans partie en cours)
- la santé ne descend jamais sous 10 et croît de 0.025 par niveau de raid ;
- les dégâts plafonnent à 2.0 + 3*difficulty quel que soit le niveau au-delà de 1200 ;
- la vitesse change EXACTEMENT à 2.4 (valeur de test : 2.399 / 2.4) ;
- chaque variante applique ses trois facteurs dans l'ordre Java (armure, dégâts, PV) et un chef
  norse ajoute BASE_NORSE_ARMOR=15 (EntityNorsemenChiefRaider.java:20, :38) ;
- le facteur d'enchantement vaut 1.2 au niveau 1 et 1.4 au niveau 2 (:472 + enchant.rs) ;
- le plancher d'environnement vaut 0.2 à difficulté 0 et 0.6 à difficulté 4 et plus.

CE QUI NE SE FAIT PAS
- Aucune entité, aucun hook, aucun appel au host : T1 est une bibliothèque pure.
- Ne recopie pas les constantes de src/entity_ai/combat.rs ni de src/items/enchant.rs : cite-les.
```

### T2 — les 36 types et leur équipement

```
Tranche T2 : la table des 36 types de raider (18 de raid, 18 de camp), leur rôle, leur équipement,
leur type de dégâts, et les deux asymétries raid/camp mesurées.

DIR : .../src/entity_mobs/   FICHIERS : types.rs, equipment.rs (tests dans les deux)
LIS D'ABORD : GAP_RAIDS.md §2.4, §2.5, §2.6, §4.2 (T2) ; ModEntities.java:37-148 ;
  RaiderMobUtils.java:155-202 ; les 26 interfaces marqueurs de api/entity/mobs/**/I*.java

CONTRAT
- Une enum `Family { Amazon, Barbarian, Egyptian, Norseman, Pirate }`, une enum
  `Role { Melee, Archer, Spearman, Chief }`, et une table de 36 lignes
  `(id, family, role, camp: bool, template_mob, stat_variant, swim_speed, textures, penetrate_fluids,
    damage_type)` — id = ce que data/minecolonies/tags/entity_types/raiders.json liste déjà (18 lignes).
- `template_mob` est une DÉCISION DU PORT, pas du Java : le Java a une classe par raider, Horizon
  déclare un type qui copie un mob vanilla (content-mods.md:552-553, :722-729). Écris la décision et
  sa raison en tête de types.rs (mêlée → minecraft:zombie, archer → minecraft:skeleton,
  noyé → minecraft:drowned), et signale-la comme divergence assumée.
- equipment.rs : `equipment_for(family, role) -> Vec<(EquipmentSlot, &'static str)>` d'après
  RaiderMobUtils.java:155-202 (épée de chef + 4 pièces de mailles, scimitar + 2 variantes d'armure de
  pirate tirées au sort :186-199, sceptre de pharaon :163, arc :167, lance :171).
- Chaque ligne porte sa source (`fichier.java:ligne`) et un champ `source` quand c'est une constante.

CE QUI EXISTE DÉJÀ (ne pas dupliquer)
- les items : data/minecolonies/horizon/item/{spear,iron_scimitar,pirate_*.json} ;
- le tag des cibles : src/generation/tags.rs:199 (raider_targets) ;
- la couleur de raider sur la minimap : src/compatibility/markers.rs:120-160.

UN FAIT QUI SIMPLIFIE LA TABLE : les 36 types reçoivent la MÊME ligne d'attributs par défaut
(`core/MineColonies.java:222-258` : 36 `event.put(..., AbstractEntityMinecoloniesRaider
.getDefaultAttributes())`, mesuré par `grep -c`), et les six attributs sont posés une fois dans
`AbstractEntityMinecoloniesMonster.java:319-328`. Les différences entre types ne viennent donc PAS de
la ligne d'attributs mais d'`initStatsFor` au spawn (T1). Dans Horizon, chaque `entity_type/*.json`
nomme sa ligne (le template copié diffère : zombie / skeleton / drowned), et c'est `finalize_spawn`
(T3) qui applique la courbe. Ne recopie pas 36 lignes d'attributs dans le code.

CE QUI MANQUE, À ÉCRIRE DANS MANQUANT.md
- M-8a : 33 damage_type (DefaultDamageTypeProvider.java:45-85) absents de data/ ;
- M-8b : minecolonies:chiefsword et minecolonies:pharaoscepter absents de data/minecolonies/horizon/item/,
  et le port nomme l'épée iron_scimitar là où Java enregistre scimitar.

TESTS
- les 36 ids sont uniques et les 18 du tag raiders.json y figurent tous ;
- aucune ligne de camp n'est une copie d'une ligne de raid : les 2 asymétries de §2.5 sont testées
  nommément (camp norsemen archer et camp shieldmaiden n'ont PAS la réduction de PV du raid) ;
- équipement : un chef porte toujours 5 pièces, un archer toujours un arc, un pirate jamais d'arc.

CE QUI NE SE FAIT PAS
- Pas de fichier data/ : la liste des 18 JSON à générer va dans MANQUANT.md, l'orchestrateur écrit data/.
- Pas de classe par type : si tu écris 36 structs, tu as défait le découpage.
```

### T3 — faire apparaître un raider

```
Tranche T3 : un raider existe. Il apparaît à une position, reçoit attributes + équipement, s'enregistre
auprès d'un événement de colonie, et sauvegarde de quoi se retrouver après un rechargement.

DIR : .../src/entity_mobs/   FICHIERS : spawn.rs, state.rs
LIS D'ABORD : GAP_RAIDS.md §4.0, §4.1 (M-1, M-2) ; src/hire.rs:121-161 (le précédent exact) ;
  src/citizen.rs:35-53 ; RaiderMobUtils.java:68-85, :98-148 ; AbstractEntityMinecoloniesRaider.java:367-378,
  :403-413 ; AbstractEntityMinecoloniesMonster.java:94-116

CONTRAT
- state.rs : `AttachmentType<Raider>` avec un `AttachmentCodec` (crates/horizon-mod-runtime/src/
  attachments.rs:362-372) portant { colony_id: i32, main_pos: [i32;3], event_id: i32,
  spawn_time: i64, difficulty: f64 }. C'est ce qui remplace TAG_TIME/TAG_COLONY_ID/TAG_EVENT_ID
  (Raider:227-229, :246-250) sans inventer d'API : un codec = sauvegardé avec l'entité.
- spawn.rs : `spawn_raiders(host, level, kind, count, at, colony, event_id) -> Result<Vec<EntityRef>, Refusal>`
  qui reproduit RaiderMobUtils.java:108-148 : spirale 6×6 (`spawnDeviationZ` puis X, :138-144), orientation
  aléatoire (:133), ajout, setColony/setEventID/registerWithColony (:135-137). Refus nommés : `NoLevel`,
  `ZeroCount`, `SpawnRefused` (le `None` de spawn_mob), `NoEvent`.
- L'application des attributs au spawn passe par le hook `finalize_spawn` (UnspawnedMobEdits) et la
  fonction de T1 ; l'équipement vient de T2.
- L'enregistrement auprès de la colonie appelle `src/manager_05/events.rs:363 register_entity` : si la
  réponse est `Discarded`, l'entité est retirée comme le fait Java (`Raider:404-409`).

CE QUI EXISTE (ne pas réécrire)
- LevelRef::spawn_mob (host/levels.rs:795-810) déjà utilisé en src/hire.rs:154-161 ;
- register_entity/unregister_entity/entity_died : src/manager_05/events.rs:363-380 ;
- le FakeHost sait spawner : src/harness/host.rs:313.

CE QUI MANQUE
- M-1 `colony_by_id` et M-2 `record_at` public (src/wiring.rs:249) : sans eux, sauve main_pos et lis
  le record par position ; nomme le manque dans MANQUANT.md avec la signature de §4.1, ne duplique pas
  la lecture du compound.

TESTS (harness)
- 6 raiders sur un point donné occupent les 6 positions de la spirale, dans l'ordre Java ;
- un raider sans événement est retiré (Call::Discard observé) ;
- l'attachement relu rend les mêmes 5 champs (aller-retour par le codec) ;
- un spawn refusé ne laisse aucune entité et rend un refus nommé, pas un unwrap.

CE QUI NE SE FAIT PAS
- Pas de `unwrap()` sur le compound relu : un codec qui échoue est un refus nommé.
- Ne touche pas à lib.rs pour déclarer le module : c'est l'orchestrateur.
```

### T4 — le raider vit, encaisse, meurt, se désenregistre

```
Tranche T4 : les deux classes mères (AbstractEntityMinecoloniesMonster 422 L + AbstractEntityMinecoloniesRaider
551 L) en règles pures : le tick, les dégâts, le despawn, la mort, l'enregistrement.

DIR : .../src/entity_mobs/   FICHIERS : life.rs, damage.rs
LIS D'ABORD : GAP_RAIDS.md §2.1, §4.0, §4.1 ; les deux fichiers Java en entier ; puis
  src/entity_ai/threat.rs:361-617 (ThreatTable déjà portée) et src/manager_05/events.rs:363-380

CONTRAT — le tick (AbstractEntityMinecoloniesRaider.java:266-350)
- invulnérabilité 40 ticks (:114, :275-282) ;
- compteur de collisions qui neutralise le push (:122-151) ;
- cadence `random.nextInt(20)+1` (:300) : horodatage du spawn, changement de chunk → pass-through de
  raid 1/20 (:307-314, :356-365), despawn à 30 min (:316-321), enregistrement (:323-326), aura du chef
  toutes les 120 ticks à 7 blocs (:328-343) ;
- `super.aiStep()` seulement une fois enregistré (:346-349).
CONTRAT — les dégâts (Raider:425-478 + Monster:287-313)
- dégâts d'environnement : immunité temporaire, cooldown 30 ticks, plancher de PV (T1) ;
- un coup de joueur : épines 1/5 au-dessus de 30, puis mise à l'échelle (T1) ;
- Monster: un mob qui frappe un monstre ne le blesse pas (:290-293), et le premier coup inscrit la
  menace chez **tous** les monstres à 20 blocs (:295-305) — appelle ThreatTable::add_threat.
CONTRAT — mort, retrait, relecture
- `die` → `events::EventBook::entity_died` (src/manager_05/events.rs:377) ;
- `remove` → `unregister_entity` (:372) ;
- rechargement sans colonie ou sans événement → l'entité est retirée (Raider:257-260) ;
- `changeDimension` → annule via entity_travel_to_dimension (Raider:236-241) ;
- despawn → `mob_despawn` (hooks/mob_despawn.rs:4-22) : `Allow` quand `now - spawn_time >= 36000`
  ou quand la colonie est absente et la zone chargée (Raider:202-205, :219-222).

CE QUI EXISTE (ne pas réécrire)
- ThreatTable entière (src/entity_ai/threat.rs:361-617) ; les états de raid (src/events/raid.rs:36-79) ;
  isRaided (src/citizens/needs.rs:68).

CE QUI MANQUE
- M-8a (les damage_type) pour que `hurt` soit accepté par le moteur ;
- M-1/M-2 si tu veux relire la colonie par son id plutôt que par main_pos.

TESTS
- 3 ticks de suite sans franchir la cadence : l'aura du chef ne part qu'au 120e tick ;
- un coup non-joueur sous le plancher de PV est refusé, un coup au-dessus passe (deux cas par difficulté) ;
- 1/5 des coups au-dessus de 30 renvoie exactement `damage * 0.5` ;
- à 35 999 ticks l'entité vit, à 36 000 elle meurt avec la source de despawn ;
- un rechargement sans event_id retire l'entité ;
- la mort appelle entity_died une fois et une seule.

CE QUI NE SE FAIT PAS
- Aucun renderer, aucun son : présentation refusée (§4.1, « deux non-manques »).
- Ne réimplémente pas la table de menace : src/entity_ai/threat.rs la porte déjà, avec 30 tests.
```

### T5 — frapper : corps à corps et tir

```
Tranche T5 : RaiderMeleeAI (97 L) et RaiderRangedAI (209 L) en règles, branchés sur la machine de
combat déjà portée.

DIR : .../src/entity_mobs/   FICHIERS : melee.rs, ranged.rs
LIS D'ABORD : GAP_RAIDS.md §2.3, §4.1 (M-7), §4.2 ; src/entity_ai/combat.rs:119-422 (Scene, machine,
  try_attack, move_step, melee_attack_delay) ; src/entity_ai/threat.rs:361-617 ; les deux IA Java

CONTRAT — mêlée (RaiderMeleeAI.java)
- dégâts = attribut mc_mob_damage (:42) et **source de dégâts nommée par famille** (:43-50) : c'est
  ce qui justifie les 18 damage_type de M-8a ;
- portée 2.5, ou 2.9 au-delà de 1.9 de difficulté (:57-60) ; délai 30 (:63-66) ;
- vitesse de combat 1.2 ou 1.44 au-delà de 2.3 (:69-77) ;
- cible valide : tag raider_targets non invisible, ou joueur non créatif/spectateur (:80-84) ;
- persécution 64 blocs (:87-90) ; recherche 0 (:92-96), la cible vient de la table de menace.
CONTRAT — tir (RaiderRangedAI.java)
- cadence 60 ticks, 10 sur cible volante (:38, :156-164) ; bras levé 40 ticks avant (:43, :167-175) ;
- portée 20*max(difficulty,2) (:150-153) ; dégâts = mc_mob_damage (:112) ;
- cible volante après 5 ticks : perce-armure + 10 s de feu + dégâts 10 (:80-98, :113-118) ;
- perce 2 au-delà de 3.0 de difficulté (:120-123) ; fluides pénétrés (:107-110, IRangedMobEntity:24) ;
- persécution 80 blocs (:204-208) ;
- `getAttackDelayModifier()` (IRangedMobEntity:15-18) s'applique au délai.

CE QUI EXISTE (ne pas réécrire)
- la machine de combat complète : src/entity_ai/combat.rs:159, :176, :209, :270, :291, :347, :366, :412 ;
- notifies_guards : src/entity_ai/combat.rs:590 ; la table de menace ; le tag raider_targets.

CE QUI MANQUE
- M-7 : tirer une flèche. `spawn_projectile_from_rotation` (host/projectiles.rs:33-40) énumère ses
  types acceptés et n'y met pas minecraft:arrow (content-mods.md:575-578). Écris la signature qui
  fermerait le trou dans MANQUANT.md et structure ranged.rs pour l'appeler ; en attendant, le calcul
  (cadence, portée, perce, cible volante) est testable seul, et c'est l'essentiel de la tranche.

TESTS
- la portée de mêlée vaut 2.5 à difficulté 1.89 et 2.9 à 1.9 (valeur frontière) ;
- un joueur créatif n'est jamais une cible, un joueur spectateur non plus, un raider invisible non plus ;
- la cadence de tir passe de 60 à 10 au 6e tick de vol (5 → 60, 6 → 10) ;
- le perce ne s'active qu'au-dessus de 3.0 strictement ;
- la persécution s'arrête à 64 (mêlée) et 80 (tir), au carré près.

CE QUI NE SE FAIT PAS
- Pas de son d'attaque ni de son de tir : présentation refusée (§4.1).
- Ne recalcule pas les dégâts du joueur : c'est src/items/enchant.rs:254 qui porte le facteur.
```

### T6 — marcher vers la colonie, ou errer dans le camp

```
Tranche T6 : RaiderWalkAI (147 L) + CampWalkAI (57 L) + les trois entrées manquantes (waypoints,
campfire, bâtiment au hasard), avec choose_waypoint_for (règle pure Java) portée pour de bon.

DIR : .../src/entity_mobs/   FICHIERS : walk.rs, waypoint.rs
LIS D'ABORD : GAP_RAIDS.md §2.3, §4.1 (M-3 à M-6) ; RaiderWalkAI.java ; CampWalkAI.java ;
  ShipBasedRaiderUtils.java:438-463 ; RaidManager.java:881-910 ; HordeRaidEvent.java:313-320, :549-552

CONTRAT
- waypoint.rs : `choose_waypoint_for(waypoints, start, target) -> [i32;3]`, traduction EXACTE de
  ShipBasedRaiderUtils.java:438-463 : le plus proche du départ à plus de 5 de distance en Manhattan,
  puis le second si `secondClosest.distManhattan(target) < closest.distManhattan(target)`, puis
  `target` si `closest.distManhattan(target) >= start.distManhattan(target)`.
- walk.rs : la machine de marche d'un raider (RaiderWalkAI:59-124) en trois états — PREPARING/CAMPFIRE,
  CHOIX DE CIBLE (240 s, :76-85), ERRANCE DANS LE BÂTIMENT (:86-99) — avec les vitesses 1.1 et 1.8
  (:83, :119) et la règle « waypoint à plus de 50 du premier → 1.8 » ;
- walk.rs : la marche du camp (CampWalkAI:46-56) : boîte de `spawnPos ± (10,5,10)`, toutes les 30 s.
- Les trois entrées manquantes arrivent comme PARAMÈTRES : `waypoints: &[[i32;3]]`,
  `campfire: Option<[i32;3]>`, `building: Option<[i32;3]>` — la tranche ne lit pas la colonie.

CE QUI EXISTE (ne pas réécrire)
- Status::Preparing (src/events/raid.rs:36-79) ; la liste des bâtiments (src/colony/colonie.rs:154) ;
  mob_move_to / mob_move_to_path (host/mobs.rs:293, :319) ; level_random (host/levels.rs:606).

CE QUI MANQUE, ET QUI DOIT ÊTRE DANS MANQUANT.md AVEC SA SIGNATURE
- M-3 `Raid::waypoints() -> &[[i32;3]]` ; M-4 `Raid::campfire(roll: u32) -> Option<[i32;3]>` ;
  M-5 le `Chooser` de bâtiment (compteur d'usage + `max(6, raiderAmount/3)`, RaidManager.java:884) ;
  M-6 `create_waypoints` (monde, ShipBasedRaiderUtils.java:332).
- NE CÈDE PAS à la tentation de remplacer un manque par une valeur inventée : un waypoint fabriqué
  ferait marcher le raider dans un mur, et le test ne le verrait pas.

TESTS (choose_waypoint_for en a au moins 8, c'est de la règle pure)
- un seul waypoint à 3 blocs du départ est ignoré (> 5) et on rend `target` ;
- le second waypoint gagne si sa distance à la cible est plus courte ;
- on rend `target` dès que le meilleur waypoint n'approche pas de la cible ;
- symétrie : inverser start et target change le résultat (à vérifier, ce n'est pas garanti) ;
- la marche du camp reste dans la boîte sur 100 tirages, y compris après un déplacement de l'entité.

CE QUI NE SE FAIT PAS
- Aucune lecture de colonie dans cette tranche : tout entre par paramètre.
- Pas de pathfinding maison : la navigation est celle du moteur (mob_move_to).
```

### T7 — portes et clôtures

```
Tranche T7 : EntityAIBreakDoor (159 L) — casser une porte selon la difficulté et le nombre de
congénères, ouvrir une clôture au dernier tick, alerter les gardes — plus la table d'IA du registre
(MobAIRegistry.java:46-58) qui décide qui reçoit quoi.

DIR : .../src/entity_mobs/   FICHIERS : doors.rs, registry.rs
LIS D'ABORD : GAP_RAIDS.md §2.3, §4.2 ; EntityAIBreakDoor.java ; MobAIRegistry.java:46-58 ;
  src/entity_ai/guard.rs:163, :540 ; src/research/progress.rs:428

CONTRAT
- doors.rs :
  * refus si difficulté < 2 ou `raidersbreakdoors` faux (:90-94) ;
  * `break_chance` = `max(1, hardness / (1 + nearby / (faster/2)))` avec `nearby` = nombre de raiders
    à 5 blocs et `faster` = 5 (+ force de MECHANIC_ENHANCED_GATES sur une clôture) (:97-114) ;
  * ouverture de la clôture au dernier tick (:148-155) — la décision, pas l'écriture de bloc ;
  * alerte des gardes : citoyens gardes à moins de 100 blocs, triés par distance, 4 premiers, point de
    patrouille à 3 blocs du côté de la colonie (:116-145) ;
  * `hardness = 1 + destroy_speed` (:68), et le compteur repart à 0 si la porte change (:63-67).
- registry.rs : la table prédicat → tâche → priorité de MobAIRegistry.java:48-57 (FloatGoal sauf noyés,
  interact-toggle, break-door, deux LookAtPlayer à 8 blocs, puis les quatre IA d'état), et l'ordre
  d'application état-d'abord / cibles / buts (:91-116).

CE QUI EXISTE (ne pas réécrire)
- temp_patrol_point et son écriture : src/entity_ai/guard.rs:163, :540 (c'est le
  `setTempNextPatrolPoint` de :143) ;
- getEffectStrength (0 si absent) : src/research/progress.rs:428 ;
- Change::Break : src/colony_world/intent.rs:15-62 ; les seuils de blocage : src/entity_pathfinding/stuck.rs.

CE QUI N'EST NI PRÉSENT NI UTILE
- `setCanBeStuck(false)` (:70-75, :77-85) : il ne protège que le navigateur du moteur, que le port ne
  possède pas. Écris-le dans MANQUANT.md §« non-manque » avec la raison, ne l'imite pas.

TESTS
- difficulté 1 : aucun tick de casse, difficulté 2 : la casse avance ;
- 10 raiders à 5 blocs cassent strictement plus vite qu'un seul (comparer les `break_chance`) ;
- la porte à 100 blocs d'un garde l'alerte, celle à 101 ne l'alerte pas (frontière) ;
- un point de patrouille est posé à 3 blocs du côté colonie, jamais dans la porte ;
- la table de registre : un archer ne reçoit PAS RaiderMeleeAI, un non-raider reçoit CampWalkAI.

CE QUI NE SE FAIT PAS
- L'écriture de bloc reste au moteur (Change::Break est une intention, pas un setBlock).
```

### T8 — les 18 camps

```
Tranche T8 : les 18 camps. Même famille, même squelette que le raid, AUTRE comportement — et deux
asymétries mesurées qu'il ne faut pas lisser.

DIR : .../src/entity_mobs/   FICHIERS : camps.rs (+ tests)
LIS D'ABORD : GAP_RAIDS.md §2.2, §2.4, §2.5 ; les 18 fichiers camp/** ; les 6 AbstractEntity* camp ;
  AbstractEntityMinecoloniesMonster.java:94-151 (équipement à la construction, collisions)

CONTRAT
- Une table de 18 camp (id, family, role, stat_variant) construite sur les types de T2, avec sa
  colonne « sans `initStatsFor` » quand c'est le cas ;
- la règle de camp : pas d'événement, pas de waypoint, pas de despawn de raid → CampWalkAI (T6) et
  `spawnPos` comme centre (Monster:398-400, :331-348) ;
- l'équipement posé à la construction (Monster:102) et non au spawn ;
- les asymétries, testées :
  * camp/norsemen/EntityShieldmaiden : PAS de réduction de PV ni d'armure 15 (le raid l'a, :31-32) ;
  * camp/norsemen/EntityNorsemenArcher : PAS de réduction de PV (le raid l'a, :30) ;
  * camp/barbarians/EntityBarbarian : pas de `MovementHandler` (les pirates/momies en posent un, :24).

CE QUI EXISTE
- tout T1/T2/T4 ; src/harness/host.rs:220-296 pour les tests.

CE QUI MANQUE
- Rien de neuf en API. Si T6 n'est pas encore livrée, la marche du camp peut être un paramètre.

TESTS
- les 18 lignes de camp existent et aucune n'est égale à sa jumelle de raid (comparaison de la table
  entière, pas d'un champ) ;
- un camp ne reçoit jamais RaiderWalkAI ni l'enregistrement d'événement ;
- `spawnPos` survit à un aller-retour d'attachement et la boîte de marche le suit.

CE QUI NE SE FAIT PAS
- Ne fusionne PAS camp et raid en une seule variante « sauf si » : les asymétries sont le fait, pas la
  exception.
```

### T9 — le mercenaire (optionnelle, dernière)

```
Tranche T9 : EntityMercenary (577 L) + EntityMercenaryAI (273 L). Hors du chemin d'un raid : à ne
lancer qu'une fois T1-T8 livrées.

DIR : .../src/entity_mobs/   FICHIERS : mercenary.rs, mercenary_ai.rs
CONTRAT : embauche, vol d'items dans les bâtiments (IItemHandler), poursuite à 50 blocs, blocage à 10
  tentatives, messages de vol (MESSAGE_INFO_COLONY_MERCENARY_STEAL_BUILDING), équipement.
CE QUI EXISTE : src/inventory (capacité ITEMS), src/entity_ai/combat.rs, src/colony_buildings.
CE QUI MANQUE : rien de nommé à ce jour — `a verifier` au démarrage de la tranche.
CE QUI NE SE FAIT PAS : ne le mets pas dans la même table que les raiders ; il ne partage avec eux que
  les constantes (T1) et l'équipement (T2).
```

---

## 6. Rapport

**Neuf tranches**, dont huit sur le chemin d'un raid et une hors chemin.

| | Tranche | L | Ce qu'elle débloque |
|---|---|---:|---|
| 1 | **T1 valeurs + statistiques** | 700 | rien pour le joueur, tout pour les autres tranches |
| 2 | T2 les 36 types + équipement | 700 | les identifiants et les `damage_type` |
| 3 | T3 apparaître | 600 | **un raider existe à l'écran** |
| 4 | T4 vivre / encaisser / mourir | 900 | un raider solide, qui s'enregistre et se désenregistre |
| 5 | T5 frapper | 800 | **le raid fait des dégâts** |
| 6 | T6 marcher | 650 | le raid atteint la colonie |
| 7 | T7 portes | 550 | le raid entre dans les bâtiments |
| 8 | T8 camps | 450 | les 18 camps |
| 9 | T9 mercenaire | 800 | hors raid |

**Première tranche à lancer : T1.** Trois raisons, dans cet ordre :

1. **Elle ne dépend de rien** et ne peut pas être bloquée : pas de hook, pas de host, pas de contenu,
   pas de primitive manquante (M-1 à M-8b ne la touchent pas). Un agent qui la prend peut la finir.
2. **Toutes les autres la lisent.** Les PV, l'armure, les dégâts et la vitesse sont l'entrée de T3
   (attributs au spawn), T4 (plancher d'environnement, mise à l'échelle), T5 (dégâts d'attaque) et T8
   (variantes de camp). L'écrire après T3 obligerait à repasser dans les quatre.
3. **C'est là que les erreurs sont aujourd'hui invisibles.** Le lot contient **sept** variantes de
   statistiques dans 18 fichiers (`§2.5`) : une inversion entre le `×1.5` du chef et le `×1.3` du
   capitaine pirate ne se voit nulle part à la lecture — elle se voit dans un test qui compare les
   deux. T1 en pose plus de quarante.

**Si T1 est livrée et qu'on veut le plus vite possible un raider visible**, l'ordre devient
**T2 → T3** (1 300 L de plus) : à ce point, un raider apparaît, porte son arme et meurt. C'est la
première image du poste 1.

**Ce que la mesure contredit, en une ligne chacun.**

- `GAP_CODE.md:662` : 5 366 L annoncées, **5 598** mesurées (écart 232 non expliqué) ;
- `GAP_CODE.md:733-736` : l'API d'enregistrement d'entité existe (4 voies, une déjà utilisée par
  `src/citizen.rs`) — l'absence des 12 paquets n'est pas un refus de l'API ;
- `GAP_CODE.md:662` toujours : « la seule chose qui empêche un raid d'exister » — il manque aussi
  **M-3, M-4, M-5, M-6** (waypoints, campfire, bâtiment au hasard, choix de waypoint), sans quoi un
  raider apparaît et ne va nulle part ;
- `src/entity_ai/threat/MANQUANT.md` §1 : un raider **peut** retenir un état sauvegardé, par
  `AttachmentType` + codec ; le manque porte sur l'état de *Part*, pas sur l'entité ;
- `src/lib.rs` : `entity_mobs` n'y est pas déclaré, et `src/entity_mobs/mod.rs:3` contient `pub mod ;` —
  le dossier est inerte, la première tranche a besoin que l'orchestrateur ouvre le module ;
- `data/minecolonies/tags/entity_types/raiders.json` : 18 identifiants déclarés pour 0 type existant.

*Mesures du 2026-11-17, dans `/workspace/minecolonies-src` et `/workspace/port-minecolonies`.
Aucune compilation lancée, aucun fichier écrit hors de `src/entity_mobs/GAP_RAIDS.md`.*

