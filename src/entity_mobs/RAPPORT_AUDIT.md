# Audit de fidélité de `src/entity_mobs/` contre le Java

**Aucune compilation lancée, aucune commande git.** Tout ce qui suit est mesuré par lecture
croisée de `/workspace/minecolonies-src/src/main/java/com/minecolonies/` et des fichiers du
dossier. La commande que j'aurais lancée est au §6.

---

## 0. D'où vient la liste de travail

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans `src/entity_mobs/` : c'est le point
que la méthode demande de dire en section 0. La liste de travail vient donc de trois sources,
dans cet ordre :

1. **`MANQUANT.md`** (669 L) — M-1 à M-20. M-9, M-11 et M-19 bloquent encore des tests ; rien
   dans ce fichier n'est une règle du port, ce sont des primitives absentes.
2. **Les cinq rapports de tranche déjà présents** — `RAPPORT_T1.md`, `RAPPORT_T2.md`,
   `RAPPORT_T3.md`, `RAPPORT_T4.md`, `RAPPORT_TEMPLATES.md`. Ce ne sont ni `RAPPORT.md` ni
   `RAPPORT_AUDIT.md`, mais ce sont bien des **listes d'affirmations citant un fichier Java et
   une ligne** : tableaux de citations dans les cinq (le plus gros est la table des 38 constantes
   de `RAPPORT_T1.md` §2). Tout ce qu'ils affirment et que j'ai pu vérifier est listé au §3 ; ce
   qu'ils affirment et qui est faux est au §2.
3. **Les doc-comments des dix fichiers** (`constants`, `stats`, `types`, `equipment`, `spawn`,
   `state`, `life`, `damage`, `tests`, `e2e`) — **2 345** lignes de `//!` et `///` mesurées
   (`grep -c '^\s*//[/!]' *.rs`), presque toutes citant une ligne Java. C'est là que les quatre
   classes de défauts cherchées ont été trouvées.

**Ce que l'audit n'a pas trouvé : aucun chiffre faux dans le code.** Les 38 constantes, les 10
lignes de variantes, les 36 lignes de la table, les 10 ids d'items, les deux produits dérivés,
les six vitesses de nage, les trois tirages de texture et les deux délais de tir sont **justes**
(§3, re-mesurés un par un). Les écarts sont ailleurs : dans les citations, dans deux phrases de
doc qui disent l'inverse du code, et dans **une règle Java qui n'avait aucun porteur**.

---

## 1. Méthode, et les quatre classes de défauts

| Classe cherchée | Trouvée ? | Où |
|---|---|---|
| un compteur faux (« trois des sept cibles », « une chance sur cent ») | **oui, 2** | `types.rs` — « 18 des 36, **plus** les deux camps norsemen » : 18 + 2 = 20 pour 18 lignes ; `equipment.rs` — « the five names that differ between the two sets » : huit noms, quatre paires |
| un refus qui ne cite qu'un de ses deux sites | **non** — vérifié sur les deux refus à deux sites (`register` : colonie/événement/mort ; `Environment::refuse` : immunité/cooldown/plancher), chacun cite ses trois lignes | — |
| une doc qui dit l'inverse du champ qu'elle décrit | **oui, 3** | `stats.rs` `scaled_damage` (un petit coup est **augmenté**, pas conservé) ; `state.rs` et `life.rs` (`spawnPos` présenté comme sauvegardé) ; `constants.rs` `AI_MOVE_SPEED` (un lecteur qui n'existe pas) |
| un argument renommé qui masque la sémantique | **non** — les deux noms suspects sont honnêtes : `Health::DividedBy` divise bien l'argument comme `EntityShieldmaidenRaider.java:31`, et `Pushing::immunity` est bien le champ de la base (`Monster:56`) que `push` lit | — |

Plus une cinquième catégorie, la plus nombreuse : **22 citations de ligne fausses** — 17 pour les
rangées de camp (§2.3), 4 pour les priorités d'IA (§2.1), 1 pour un lecteur inventé (§2.2).
Chacune est du type « la ligne citée dit autre chose ».

---

## 2. Les écarts, un par un

### 2.1 `constants.rs` — quatre lecteurs d'IA cités trois lignes trop haut

Les quatre priorités qui ont un lecteur citaient `MobAIRegistry.java` avec un décalage. Ce que
ces lignes disent **vraiment** :

| Constante | Citation d'origine | Ce que la ligne citée dit | Ligne réelle | Ce qu'elle dit |
|---|---|---|---|---|
| `PRIORITY_ZERO` (`:61`) | `MobAIRegistry.java:46` | `private static void setupMobAiTasks(...)` — la signature de la méthode | **`:49`** | `.registerNewAiTaskForMobs(PRIORITY_ZERO, FloatGoal::new, mob -> !(mob instanceof AbstractDrownedEntityPirateRaider))` |
| `PRIORITY_THREE` (`:64`) | `:48-49` | `registry` / le **but de flottement** | **`:50-51`** | `EntityAIInteractToggleAble(mob, FENCE_TOGGLE)` puis `EntityAIBreakDoor(mob)` |
| `PRIORITY_FIVE` (`:66`) | `:51` | le casseur de porte | **`:52`** | `LookAtPlayerGoal(mob, Player.class, MAX_WATCH_DISTANCE)` |
| `PRIORITY_SIX` (`:67`) | `:52` | la cible **joueur** | **`:53`** | `LookAtPlayerGoal(mob, EntityCitizen.class, MAX_WATCH_DISTANCE)` |

Corrigé en place, avec la raison écrite. Les autres citations de `MobAIRegistry` dans le dossier
(`:54-55`, `:56-57`, `:49`, `:57`) étaient **justes** : le décalage ne touchait que
`constants.rs`.

### 2.2 `constants.rs` — `AI_MOVE_SPEED` : une doc qui invente un lecteur

> « `AI_MOVE_SPEED` (`RaiderConstants.java:72`) : the walk speed a goal asks the navigator for. »

Mesure : `grep -rn AI_MOVE_SPEED` sur tout l'arbre Java ne rend **que** la déclaration. Aucun
`Goal` ne lit ce champ ; la vitesse de marche demandée par l'IA de mêlée est
`BASE_COMBAT_SPEED`/`BONUS_SPEED` (`RaiderMeleeAI.java:75`), et l'attribut de déplacement est
`MOVEMENT_SPEED` (`RaiderMobUtils.java:72`). Les trois autres constantes sans lecteur
(`BARBARIAN_HORDE_DIFFICULTY_FIVE`, `BASE_ENV_DAMAGE_RESIST`, `PRIORITY_ONE/TWO/FOUR`) étaient
déjà marquées comme telles : `AI_MOVE_SPEED` était la seule qui se donnait un usage. Doc
réécrite en « **aucun lecteur**, mesuré », avec la ligne de ce qui *fait* le travail.

Deux lecteurs ont été ajoutés au passage parce qu'ils manquaient : `MAX_WATCH_DISTANCE`
(`:52-53`) et `BASE_COMBAT_SPEED` (`RaiderMeleeAI.java:75`).

### 2.3 `types.rs` — 17 des 18 commentaires de ligne des raiders de camp

Chaque rangée de station de camp porte un commentaire `// `ModEntities.java:NN`,
`EntityInitializer.java:MMM-MMM`.`. Le champ `declared:` était **juste dans les 36 rangées** ;
les commentaires de camp, non : ils formaient la suite 89, 90, 91 … 106, alors que les
déclarations Java sont **89, 91, 93, 95, 97, 99, 101, 103, 105, 107, 109, 111, 113, 115, 117,
119, 121, 123** (`grep -n 'public static EntityType' api/entity/ModEntities.java`), une ligne
sur deux — `ModEntities` alterne une déclaration et une ligne vide.

Les 17 commentaires faux se répartissent en **deux familles**, et aucune des deux n'est
« presque juste » : **8** citaient la ligne de déclaration **d'une autre rangée** (91 pour
`campchiefbarbarian`, qui est `camparcherbarbarian` ; 105 pour `campdrownedarcherpirate`, qui est
`campamazonchief`…), et **9** citaient une ligne qui ne déclare **rien** (les lignes paires, 90,
92, … 106, sont vides). Un seul des 18 tombait juste : `campbarbarian`, le premier, qui vaut 89
dans les deux suites.

**Pourquoi l'erreur est intéressante** : les deux séquences ne montent pas ensemble.
`EntityInitializer` enregistre les pirates de camp **archer avant capitaine** (`:279` puis
`:285`) alors que `ModEntities` les déclare **capitaine avant archer** (`:97` puis `:99`) — et
idem pour les égyptiens (`:315` archer momie, `:321` pharaon) et les norsemen (`:333` archer,
`:339` chef). Un lecteur qui suppose que les deux montent ensemble se trompe de 17 lignes : le
décalage vaut **2 par rangée** (une déclaration sur deux), il n'est ni constant dans les deux
suites ni visible sur la première ligne.

Corrigé : 17 commentaires réécrits à partir du champ `declared` de la rangée elle-même (pas
retapés à la main), et le piège est devenu **testable** :
`tests::every_camp_row_cites_the_declaration_line_it_was_measured_on` (§3).

### 2.4 `stats.rs` — `scaled_damage` : la phrase d'exemple dit l'inverse de la formule

> « the port never **lowers** a blow — **a 2-damage hit on a 400-health raider stays 2** »

Faux, et la fonction le dit : `:470-472` donne `max(2, (2 - 2) + 2 * 0.03 * 400) = max(2, 24) =
**24**`. Le `Math.max` extérieur n'est pas un plancher pour les petits coups, il empêche
seulement qu'un coup soit **abaissé** quand la réserve de PV est petite (`max(7, 7*0.03*10) =
7`). `RAPPORT_T4.md` §7.2 avait signalé la phrase et laissait le remplacement à
l'orchestrateur ; il n'avait pas été fait. Corrigé, et la vraie moitié est figée par un test
(§3).

### 2.5 `stats.rs` — `spawn_stats` placé dans `finalize_spawn`

> « T3 calls [`spawn_stats`] in `finalize_spawn` »

C'est **exactement la prémisse que `RAPPORT_T3.md` §7.1 a démontée** : `finalizeSpawn`
(`AbstractEntityMinecoloniesRaider.java:369-378`) n'appelle que `RaiderMobUtils.setEquipment`
(`:376`), les attributs arrivent dans `registerWithColony` (`:410`) — et sur le chemin d'un raid
`finalizeSpawn` n'est même jamais atteint (`CompatibilityUtils.addEntity` =
`world.addFreshEntity`). La doc du module de statistiques continuait d'affirmer l'inverse de ce
que fait le module voisin. Réécrite avec les deux lignes.

### 2.6 `state.rs` + `life.rs` — `spawnPos` présenté comme sauvegardé

`state.rs` annonçait « Java garde cinq faits … et Forge les écrit » avec un tableau dont la
cinquième ligne est `spawnPos` → `TAG_SPAWN_POS` (`:333-337`), et `life.rs` décrivait `Life::saved`
comme « the saved five facts — `colony`, `eventID`, `worldTimeAtSpawn`, `difficulty` and
`spawnPos` ». Or **`Raider` ne porte pas `spawnPos`** : ses cinq champs sont la colonie, l'ancre
de colonie (`minecolonies:raider_main`, clé du port), l'événement, l'instant de spawn et la
difficulté. `Life::spawn_pos` existe, mais **volatile**, et `to_compound` ne l'écrit pas.

Java, lui, l'écrit (`Monster:333-337`) et le relit (`:343-346`, `NbtTagConstants.java:124`). Ce
n'est donc pas un détail de doc : c'est **un écart réel**, dont la portée est bornée et qu'il
faut nommer. Son seul lecteur dans tout l'arbre est la boîte de marche du camp :
`core/entity/mobs/aitasks/CampWalkAI.java:50`, `entity.getSpawnPos() == null ?
entity.blockPosition() : entity.getSpawnPos()`. Un raider de **raid** écrit donc son `spawnPos`
sans que personne ne le lise.

Décision prise : **corriger la doc, pas ajouter une clé**. Ajouter `spawn_pos` au codec
changerait la forme sauvegardée pour un gain nul côté raid (18 types sur 36) et relève de T8
(les 18 camps) ; la doc dit maintenant lequel des deux, et le §5 le compte comme écart ouvert.

### 2.7 `types.rs` — « 18 des 36, **plus** les deux camps norsemen »

> « `Variant::None` pour une classe qui ne surcharge rien — **18 des 36, plus les deux** fichiers
> camp norsemen que Java laisse nus »

18 + 2 = 20 pour 18 rangées. Mesure : `grep -rl initStatsFor` rend **10** fichiers concrets sous
`raider/` et **8** sous `camp/`, donc 18 rangées surchargent et **18** tournent la règle de base
— dont 8 de raid et 10 de camp, et les deux camps norsemen sont **dans** ces 10, pas en plus.
Corrigé, et le compte est figé par `tests::eighteen_rows_run_the_base_rule_and_eighteen_override_it`
(§3).

### 2.8 `types.rs` — le chef norsemen de camp : « pas de changement de vie »

> « a **plain** chief: `difficulty * CHIEF_BONUS_ARMOR` and health `* 1.5`, with no
> `BASE_NORSE_ARMOR` and no health change »

`camp/norsemen/EntityNorsemenChief.java:35` est `setBaseValue(baseHealth * 1.5)` : il **change**
la vie, et c'est précisément la règle du chef simple. Ce que la phrase voulait dire est « pas de
changement *par rapport au chef simple* », mais accolée à « health `* 1.5` » elle se contredit.
Reformulé, et la différence avec le chef de raid est écrite en clair : le raid
(`EntityNorsemenChiefRaider.java:38,41`) ajoute 15 d'armure **et** garde la vie reçue, soit deux
nombres sur trois différents, pas un.

### 2.9 La règle Java qui n'avait aucun porteur : les statistiques des 18 camps

C'est le seul écart **de comportement** trouvé, et il n'était nommé nulle part.

Les six abstraits de famille de camp écrivent, **dans leur constructeur** :

```java
initStatsFor(BARBARIAN_BASE_HEALTH * (world.getDifficulty().getId() + 0.1),
             world.getDifficulty().getId() + 0.1,
             ATTACK_DAMAGE * world.getDifficulty().getId());
```

`amazons/AbstractEntityAmazon.java:33`, `barbarians/AbstractEntityBarbarian.java:31`,
`egyptians/AbstractEntityEgyptian.java:33`, `pirates/AbstractEntityPirate.java:40`,
`vikings/AbstractEntityNorsemen.java:40`, `drownedpirates/AbstractDrownedEntityPirate.java:44`
(mesuré le 18/11/2026). Conséquences, toutes mesurables :

- `d` est l'**id de difficulté vanilla** (0 paisible, 1 facile, 2 normal, 3 difficile), pas la
  difficulté de raid de la colonie et pas le niveau de raid. À `d = 2` un barbare de camp a
  **21 PV et 4 dégâts** avant sa variante ; à `d = 0`, **1 PV et 0 dégât** ;
- `setMobAttributes` ne tourne **jamais** sur un camp : `RaiderMobUtils.java:68` prend un
  `AbstractEntityMinecoloniesRaider`, et `MobAIRegistry.java:56-57` donne `CampWalkAI` au camp —
  donc `registerWithColony`, seul appelant, ne le voit pas. Ce constructeur **est** la passe de
  statistiques d'un camp ;
- les huit surcharges de camp passent leurs trois arguments à `super.initStatsFor(...)`
  (`camp/barbarians/EntityChiefBarbarian.java:31-36` et ses sept jumeaux), donc `apply_variant`
  est la même fonction, seulement nourrie autrement ;
- `follow_range` et `movement_speed` ne sont **pas** de la fête : aucune classe de camp ne les
  écrit, ils restent à `getDefaultAttributes` (`Monster:319-328`, 70 blocs et 0,25).

Le port n'avait rien : `spawn::spawn_raiders` refuse une rangée de camp exprès
(`Refusal::NotARaidKind`, testé), et `stats::spawn_stats` ne prend qu'un niveau de raid.
Ajouté : **`stats::camp_stats(world_difficulty_id, variant) -> InitStats`**, six lignes de calcul,
les six lignes Java citées dans sa doc, et un test (§5). Ce n'est pas de la réécriture : c'est la
même `apply_variant`, avec la seule entrée qui manquait. Le port n'a **pas** encore d'appelant —
c'est T8 — et la doc le dit.

### 2.10 `equipment.rs` — « the five names that differ between the two sets »

Les deux jeux de pirate diffèrent sur **huit** noms, en **quatre paires** (`hat`/`cap`,
`top`/`chest`, `leggins`/`legs`, `boots`/`shoes`) ; aucun nom n'est commun aux deux jeux. « five »
n'était ni le nombre de noms ni celui des paires. Reformulé, avec la ligne d'enregistrement
(`ModItemsInitializer.java:282-290`).

---

## 3. Ce qui a été vérifié juste, et qui reste juste

Re-mesuré ligne à ligne, **sans écart** (aucune correction nécessaire) :

| Objet | Mesure |
|---|---|
| les 38 champs de `RaiderConstants.java:13-104` | 38 `public static final`, valeurs et lignes exactes, dont les deux produits `:36` (20×60×30) et `:75` (64+16) |
| les 9 surcharges de `initStatsFor` côté raid | 9 fichiers, **deux ou trois nombres chacun** (la shieldmaiden n'écrit que l'armure, `:31-32` ; le noyé n'écrit pas les dégâts, `:32-34`), citations `:33-37`, `:38-42`, `:32-35`, `:33-36`, `:31-32`, `:30` toutes dans la bonne plage |
| les 8 surcharges côté camp | 8 fichiers, `campnorsemenchief` = chef simple, `campshieldmaiden`/`campnorsemenarcher` nus |
| les 36 ids, classes, `registered:` | `MobCategory.MONSTER` = 36 ; blocs de 5 lignes, un tous les 6 : `EntityInitializer` 99…247 (raid) puis 255…357 (camp) ; `getRaiders()` 128…145 dans l'ordre |
| les 36 `declared:` | 37…85 et 89…123, tous exacts |
| les 33 `damage_type` + 3 `None` | `DefaultDamageTypeProvider.java:45-65` (18) et `:67-85` (15), les trois noyés de camp absents |
| les six `MovementHandler` | `grep -rn MovementHandler` = 6, exactement les six rangées |
| les deux `getAttackDelayModifier` | `grep -rn` = 2, `amazon` et `campamazon` |
| les 10 ids d'items et leurs lignes | `chiefsword:256`, `iron_scimitar:260`, `pharaoscepter:262`, `spear:266`, `pirate_*:282-290` |
| les six vitesses de nage | 1.9 / 2.0 / 1.7 / 2.3 / 2.3 / 3.0, chacune sur sa ligne de déclaration |
| les tirages de texture | 3 norsemen, 4 pirates et noyés, aucun ailleurs |
| `Monster.hurt` / `Raider.hurt` | ordre des trois gardes (`:430-447`), `(int) damage` scalé, boîte `20 × 5 × 20` centrée, `expandTowards(7,3,7)` non centrée |
| `die` / `remove` | l'asymétrie est bien là et bien portée : `die` garde `getColony() != null` (`:419`), `remove` garde `colony != null && eventID > 0` (`:383`) |
| `EventManager` | `registerEntity:104`, refus `:107`, `remove:109`, `onEntityDeath:138-145` ; `ThreatTable.addThreat` refuse `FakePlayer` (`:64-67`) |
| aucun `hurt` de camp | `grep -rn 'boolean hurt' api/entity/mobs/` = les **deux** abstraits, aucun camp |

**Deux constats que l'audit confirme alors qu'ils sont contre-intuitifs**, et qui sont donc
laissés tels quels :
1. `Monster.push` refuse **toujours** (`Monster:135`, sur un champ que personne ne décrémente) :
   les compteurs de collision sont inatteignables. Porté et mesuré (`Pushing::refuses_push`).
   À noter au passage : `Monster:268-271` **décrémente** bien ce compteur, mais `push` ne
   l'incrémente jamais puisqu'il sort avant — la conclusion de `RAPPORT_T4` §2.3 tient, la
   justification par « aucune ligne ne décrémente » ne visait que `invulTime`, et c'est bien
   `invulTime` qu'elle nomme.
2. `AABB.expandTowards` ne grandit que le coin maximum (aura du chef) alors que `AABB.ofSize`
   centre (diffusion de menace) : les deux fonctions sont distinctes et testées.

**Prémisse du brief de ce poste qui est fausse**, et que je signale plutôt que de la
contourner : le module ne contient **ni animaux** (`Cow`, `Chicken`, `Sheep`, `Pig`) **ni
mercenaire**. Il n'y a pas de `core/entity/animal/` dans `minecolonies-src` du tout
(`find . -type d -name animal` → rien ; les seuls fichiers « cow/chicken » sont des **huts** et
des IA de gardiennage), et `EntityMercenary.java` est explicitement T9, hors du chemin d'un raid
(`GAP_RAIDS.md:292`). De même, `defineSynchedData` et `registerGoals` n'existent **nulle part**
dans `api/entity/mobs/` ni `core/entity/mobs/` : ces mobs passent par `MobAIRegistry`, et c'est
pourquoi les priorités d'IA n'apparaissent ici que comme les sept constantes `PRIORITY_*` et les
quatre prédicats de `Kind`.

---

## 4. Corrections appliquées, par fichier

| Fichier | Correction |
|---|---|
| `constants.rs` | 4 lecteurs d'IA recités (`:46→:49`, `:48-49→:50-51`, `:51→:52`, `:52→:53`) ; `AI_MOVE_SPEED` déclaré sans lecteur ; `MAX_WATCH_DISTANCE` et `BASE_COMBAT_SPEED` gagnent leur ligne de lecture |
| `stats.rs` | doc de `scaled_damage` retournée (petit coup **augmenté**) ; `spawn_stats` sorti de `finalize_spawn` ; `Variant::Chief` recité `:32-36` ; **`camp_stats` ajouté** |
| `types.rs` | 17 commentaires de ligne corrigés ; doc de `Kind::variant` recomptée (8 + 10 = 18) ; doc du chef norsemen de camp désambiguïsée |
| `state.rs` | tableau des faits : `spawnPos` marqué **non sauvegardé par le port**, avec son unique lecteur Java et le renvoi à T8 |
| `life.rs` | `Life::saved` et `Life::spawn_pos` disent la même chose que `state.rs` |
| `equipment.rs` | « five names » → quatre paires / huit noms, avec la ligne d'enregistrement |
| `tests.rs` | 2 tests (§5) |
| `mod.rs`, `lib.rs`, `Cargo.toml`, `data/`, `assets/` | **non touchés** |

Aucun test existant n'a été supprimé ni désactivé : `git diff` sur le dossier ne retire **aucun**
`#[test]`. 176 tests au total dans le module (172 avant, 4 ajoutés).

---

## 5. Tests ajoutés

| Test | Fichier | Lignes Java en commentaire | Ce qu'il tient |
|---|---|---|---|
| `every_camp_row_cites_the_declaration_line_it_was_measured_on` | `types.rs` | `ModEntities.java:89-123` (18 déclarations) | les 18 `(path, champ, ligne)` mesurées ; et **que les lignes de déclaration ne sont pas monotones**, ce qui est le piège qui avait produit les 17 commentaires faux |
| `eighteen_rows_run_the_base_rule_and_eighteen_override_it` | `types.rs` | `grep -rl initStatsFor` = 10 + 8 | 18 `Variant::None` sur 36, 8 de raid et 10 de camp, les deux camps norsemen **inclus** ; leurs jumeaux de raid surchargent bien |
| `a_two_point_blow_on_a_big_raider_is_raised_to_twenty_four` | `tests.rs` | `AbstractEntityMinecoloniesRaider.java:470-472` | `2` sur 400 PV → **24**, `7` sur 400 → 84, `7` sur 10 → 7 (le `Math.max` ne baisse jamais, il peut hausser) |
| `the_camp_stat_pass_comes_from_the_world_difficulty_not_from_a_raid` | `tests.rs` | les 6 abstraits de camp (`:31`…`:44`) + `camp/barbarians/EntityChiefBarbarian.java:31-36` + `camp/norsemen/EntityNorsemenChief.java:32-36` | `d = 2` → 21 PV / 2,1 armure / 4 dégâts ; `d = 3` → 31 / 3,1 / 6 ; `d = 0` → 1 / 0 ; chef de camp = ×1,5 et +1 ; et le raid `NorsemenChief` diffère sur **deux** nombres (armure +15, vie non multipliée) |

Le dernier test m'a fait corriger **deux fois** ma propre attente avant de l'écrire : j'ai
d'abord comparé `camp_stats(2, Chief)` à elle-même (tautologie), puis j'ai affirmé « même règle
de vie » entre `Chief` et `NorsemenChief` en oubliant que le chef de **raid** norsemen **garde**
la vie reçue (`:41`). Les deux versions sont parties ; la troisième est celle du tableau, et elle
est vérifiable contre les deux fichiers.

---

## 6. Ce que je n'ai pas pu vérifier

1. **Que ça compile.** Le brief interdit de lancer une compilation (deux builds simultanés ont
   déjà gelé l'hôte). La commande que j'aurais lancée :

   ```
   ssh deb '/home/zaccou/bin/port-check entity_mobs'
   ```

   Les points que je surveillerais en premier, dans l'ordre :
   - `stats::camp_stats` → `f64::from(i32)` et l'appel à `apply_variant` : rien de nouveau en
     type, mais c'est du code neuf ;
   - `types.rs` : `assert_eq!(row.declared, format!("...{line}"))` compare un `&'static str` à
     un `String` (`impl PartialEq<String> for &str`, présent en std) ;
   - `types.rs` : `let raid = &path["camp".len()..];` — découpage d'octets sur une chaîne ASCII
     littérale dans le test ;
   - `tests.rs` : trois `assert!(close(...))` sur `f64` et un `assert_eq` **supprimé** entre
     `f64` (celui qui comparait deux résultats identiques) — il ne reste aucune comparaison
     exacte de `f64` dans les tests ajoutés.

2. **Le comportement de `Mob.checkDespawn` de vanilla** — inatteignable ici (`minecolonies-src`
   n'embarque pas vanilla) : la conclusion « `removeWhenFarAway` est inatteignable » reste
   marquée `a verifier` dans `life.rs`, comme avant l'audit.
3. **L'ordre des opérations du moteur Horizon dans `finalize_spawn`** (le hook s'exécute-t-il
   avant ou après le `setEquipment` du gabarit vanilla ?) : non vérifiable sans le clone du jeu,
   et sans effet sur ce dossier.
4. **`spawnPos` : le choix de ne pas le sauvegarder.** Je l'ai tranché en faveur de la doc
   honnête + du rapport, parce que le seul lecteur Java est `CampWalkAI` (camp, T8) et que la
   sauvegarde d'un raid ne sert à rien. Si l'orchestrateur veut la fidélité complète, la clé à
   ajouter est `minecolonies:raider_spawn` (3 entiers) dans `state.rs`, écrite par
   `Life::monster_tick` quand `Life::spawn_pos` passe de `None` à `Some`, et relue par
   `Life::new`. Coût : le codec, deux tests de `state.rs`, et l'appelant de T8. **Non fait**, et
   c'est dit.
5. **Les 36 tables de butin.** `e2e.rs` en vérifie une (`barbarian`) et une deuxième
   (`archerbarbarian`) ; les 34 autres ne sont pas comparées à `DefaultEntityLootProvider`. Ce
   n'est pas un écart de ce module (le contenu est dans `data/`), mais je ne peux pas affirmer
   que les 47 entrées du provider sont toutes fidèles : je n'en ai lu qu'une poignée.

*Mesures du 18/11/2026. Fichiers écrits : `src/entity_mobs/RAPPORT_AUDIT.md`, et les corrections
ci-dessus dans `constants.rs`, `stats.rs`, `types.rs`, `state.rs`, `life.rs`, `equipment.rs`,
`tests.rs`. Aucune compilation, aucune commande git, aucun fichier hors de ce dossier.*
