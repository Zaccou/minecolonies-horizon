# RAPPORT_AUDIT — relecture de fidélité de `src/ai_work_12` contre le Java

Périmètre : `enchanter.rs`, `healer.rs`, `undertaker.rs`, `facts.rs`, `state.rs`, `tests.rs`
(et `mod.rs`, qui porte les tables et les ordres). Sources lues :
`core/entity/ai/workers/service/EntityAIWork{Enchanter,Healer,Undertaker}.java`,
`core/entity/ai/workers/AbstractEntityAIBasic.java`,
`core/entity/ai/workers/crafting/AbstractEntityAICrafting.java`,
`api/entity/ai/statemachine/states/AIWorkerState.java`,
`api/util/constant/UndertakerConstants.java`, `api/util/constant/CitizenConstants.java`,
`api/util/constant/Constants.java`, `core/entity/ai/workers/util/Patient.java`,
`core/datalistener/model/Disease.java`, `core/colony/jobs/JobEnchanter.java`,
`core/colony/buildings/modules/EnchanterStationsModule.java`,
`core/colony/buildings/modules/BuildingModules.java`,
`core/colony/buildings/workerbuildings/BuildingHospital.java`.

**Aucune compilation n'a été lancée** (consigne de la mission) : ce rapport ne prétend pas
que le module est vert. Tout ce qui suit vient de la lecture, pas d'un `cargo test`.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le commentaire `fichier.java:ligne` du Rust et aller au Java à cette ligne ;
2. **re-dériver la règle depuis le Java avant de relire le Rust** : la borne, l'ordre des
   branches, la constante, le cas vide, et qui est comparé à quoi ;
3. comparer, puis corriger le Rust **seulement** là où une ligne Java le contredit ;
4. quand un test encodait l'ancienne attente, corriger **le test** et citer la ligne Java
   (règle de la mission) — jamais l'inverse.

Trois vérifications de contexte ont été nécessaires, parce que le port les cite sans les
porter : les **compétences** de chaque métier (`BuildingModules.java`), les **délais** de la
classe de base (`AbstractEntityAIBasic.java:100`, `:105`) et le `TICKS_SECOND`
(`Constants.java:21`).

Constantes vérifiées une par une (elles tombent toutes juste) :

| Constante | Java | Valeur |
| --- | --- | ---: |
| `TICKS_SECOND` | `Constants.java:21` | 20 |
| `STANDARD_DELAY` | `AbstractEntityAIBasic.java:100` | 5 |
| `REQUEST_DELAY` | `AbstractEntityAIBasic.java:105` | 60 |
| `ACTIONS_UNTIL_DUMP` | `CitizenConstants.java:166` | 32 |
| `BASE_XP_GAIN` | `EntityAIWorkHealer.java:43` | 2 |
| `REQUEST_COUNT` | `EntityAIWorkHealer.java:48` | 16 |
| `MAX_PROGRESS_TICKS` (guérisseur) | `EntityAIWorkHealer.java:63` | 30 |
| `MIN_DISTANCE_TO_DRAIN` | `EntityAIWorkEnchanter.java:68` | 10 |
| `MAX_PROGRESS_TICKS` (enchanteur) | `EntityAIWorkEnchanter.java:73` | 60 |
| `MAX_ENCHANTMENT_TICKS` | `EntityAIWorkEnchanter.java:78` | 300 |
| `MANA_REQ_PER_LEVEL` | `EntityAIWorkEnchanter.java:83` | 10 |
| `XP_PER_DRAIN` | `EntityAIWorkEnchanter.java:88` | 10 |
| `XP_PER_DIG` | `UndertakerConstants.java:16` | 7,5 |
| `RESURRECT_BUILDING_LVL_WEIGHT` | `UndertakerConstants.java:26` | 0,005 |
| `RESURRECT_WORKER_MANA_LVL_WEIGHT` | `UndertakerConstants.java:31` | 0,00125 |
| `MAX_RESURRECTION_CHANCE` | `UndertakerConstants.java:36` | 0,025 |
| `…_MYSTICAL_LVL_BONUS` | `UndertakerConstants.java:41` | 0,005 |
| `SINGLE_TOTEM_…` / `MULTIPLE_TOTEMS_…` | `UndertakerConstants.java:46`, `:51` | 0,05 / 0,075 |
| `TOTEM_BREAK_CHANCE` | `UndertakerConstants.java:56` | 0,01 |
| `EFFORT_EMPTY_GRAVE` / `EFFORT_BURY` / `EFFORT_RESURRECT` | `UndertakerConstants.java:61`, `:66`, `:71` | 100 / 400 / 400 |

Les lignes `AIWorkerState.java` citées par `state.rs` (`:169`, `:174`, `:179`, `:184`,
`:599`, `:604`, `:609`, `:611`, `:613`, `:615`, `:617`) sont exactes, drapeaux compris.

---

## 2. Tableau des verdicts

Verdicts : **fidèle** (aucun écart), **divergent-corrigé** (le Rust contredisait une ligne
Java, corrigé ici), **corrigé-doc** (le code était juste, la citation ou la prémisse ne
l'était pas), **partiel** (une partie de la règle Java n'est pas représentable et est
nommée). Aucune règle de ces trois métiers n'est **absente** : les 90 entrées ci-dessous en
couvrent le corps, et ce qui n'est pas porté est soit un effet (`MANQUANT.md` §5), soit une
table d'une autre tranche (`crate::ai_build::crafter`, `crate::ai::worker`).

### Enchanteur — `EntityAIWorkEnchanter.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | ordre `marche → atelier → vidage → seuil de mana → tome → ENCHANT` | `:120-205` | fidèle |
| 2 | `Effect::EmptyMainHand` avant tout | `:123` | fidèle |
| 3 | `!walkToBuilding()` → reste, refus `NotAtHut` | `:124-127` | fidèle |
| 4 | garde d'atelier `craftState != START_WORKING && !isPastTime(6000)` | `:129-133` | fidèle (garde morte de Java, cf. `RAPPORT.md` §3.3) |
| 5 | vidage : **`wantInventoryDumped()` seule** | `:135-139` + `AbstractEntityAIBasic.java:434-438` | **divergent-corrigé** (cf. §3.1) |
| 6 | `getPrimarySkillLevel() < niveau × 10` → drainer | `:141` | fidèle |
| 7 | aucune station → message + `IDLE` | `:145-153` | fidèle |
| 8 | livre : poche → hutte → requête de 1 → `IDLE` | `:155-166` | fidèle |
| 9 | station nulle → **`IDLE`** | `:168-172` | **divergent-corrigé** (cf. §3.2) |
| 10 | `setBuildingToDrainFrom` puis `ENCHANTER_DRAIN` | `:173-174` | fidèle |
| 11 | tome : recette désactivée, poche, hutte, requête, `IDLE` | `:177-202` | fidèle |
| 12 | `return ENCHANT` | `:204` | fidèle |
| 13 | `hasWorkToDo()` toujours vrai | `:207-212` | fidèle |
| 14 | `getActionsDoneUntilDumping()` = 1 | `:214-218` | fidèle |
| 15 | recette nulle → `progressTicks = 0`, `START_WORKING` | `:228-233` | fidèle |
| 16 | `progressTicks++ < 300 / niveau` (post-incrément) | `:235` | fidèle |
| 17 | paiement sous `if (loot != null)` | `:271-282` | **divergent-corrigé** (cf. §3.3) |
| 18 | `incrementLevel(Mana, -niveau)` | `:279` | fidèle (`Effect::Enchanted`) |
| 19 | `incrementActionsDoneAndDecSaturation()` | `:281` | **divergent-corrigé** (§3.3) |
| 20 | fin : `progressTicks = 0` puis `IDLE` | `:285-287` | fidèle |
| 21 | `getPosToDrainFrom() == null` → `IDLE` | `:308-311` | fidèle |
| 22 | `!walkToBuilding(buildingWorker)` → reste | `:314-317` | fidèle |
| 23 | bâtiment disparu → reset + station retirée + `IDLE` | `:319-324` | fidèle (sous réserve du fait, §4.1) |
| 24 | choix du citoyen : tirage si > 1, premier sinon, vide → abandon | `:326-352` | **corrigé-doc** (la liste n'est pas la station, §5.3) |
| 25 | citoyen sans entité → oublié, reste | `:354-358` | fidèle |
| 26 | trop loin → `incrementWaitingTicks`, abandon après 60 | `:360-372` + `JobEnchanter.java:110-118` | fidèle |
| 27 | drain 60 ticks | `:374-406` | fidèle |
| 28 | paiement : livre, `Mana +1`, `XP_PER_DRAIN`, statistique | `:408-430` | **partiel** (l'enchantement de l'objet n'est pas modélisé, §4.2) |
| 29 | pas de livre → drain terminé sans paie | `:408-430` | fidèle |
| 30 | `resetDraining` : station marquée, oublis, action comptée | `:438-446` | fidèle (garde sur cible nulle documentée) |
| 31 | cadences `START_WORKING` 5, `ENCHANTER_DRAIN` 10, `ENCHANT` 20, `IDLE` 20 | `AbstractEntityAICrafting.java:164`, `:166` + `EntityAIWorkEnchanter.java:109`, `:110` | fidèle |

### Guérisseur — `EntityAIWorkHealer.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 32 | cadences : `IDLE` 1, `START_WORKING` 1, cinq états 20 | `:86-93` | fidèle |
| 33 | `!walkToBuilding()` → `DECIDE` | `:106-109` | fidèle |
| 34 | un dossier par citoyen malade dans le bâtiment | `:112-116` | fidèle (`checkOrCreatePatientFile` est idempotent, `BuildingHospital.java:230-236`) |
| 35 | dossier mort retiré, boucle continuée | `:118-125` | fidèle |
| 36 | dossier `NEW` → `REQUEST_CURE` | `:129-133` | fidèle |
| 37 | `REQUESTED` + `disease == null` → `CURE` | `:137-141` | fidèle |
| 38 | tirage de guérison magique → `FREE_CURE` | `:143-147`, `:513-516` | fidèle au seuil ; **partiel** (un tirage pour tous les patients, §4.3) |
| 39 | inventaire du patient plein → message, boucle continuée | `:195-198` | fidèle |
| 40 | remède en poche **ou** dans la hutte → `CURE` | `:151-156` | fidèle |
| 41 | remède seulement dans la hutte → `GATHERING_REQUIRED_MATERIALS` (montant du remède) | `:164-169` | fidèle |
| 42 | aucune requête → dossier `NEW` + `break` | `:187-191` | fidèle |
| 43 | requête déjà ouverte/servie → pas de doublon | `:170-186` | fidèle |
| 44 | `TREATED` + `disease == null` → `CURE` | `:203-207` | fidèle |
| 45 | `TREATED` sans les remèdes → `NEW` + `DECIDE` | `:209-213` | fidèle |
| 46 | joueur : `health < max − 10 − 2×niveau` → `CURE_PLAYER` | `:217-224` | fidèle |
| 47 | citoyen lointain : `health < 10` **et** `distance2D < niveau×40` → `WANDER` | `:226-232` | fidèle |
| 48 | aucun des trois → `DECIDE` | `:233` | fidèle |
| 49 | `requestCure` : marche, `disease == null`, requêtes de 16, dossier `REQUESTED` | `:241-304` | fidèle |
| 50 | `cure` sans maladie : **`citizen.heal(10)` + XP** | `:332-338` | **divergent-corrigé** (§3.4) |
| 51 | `cure` : remède manquant en poche mais présent en hutte → cueillette de 1 | `:340-355` | fidèle |
| 52 | `cure` : transfert au patient, plein → message + abandon | `:357-376` | fidèle |
| 53 | `cure` : statistiques, XP, dossier `TREATED` | `:378-382` | fidèle (statistiques hors périmètre, dit) |
| 54 | `freeCure` : 30 ticks, remise à zéro en cas de marche ratée | `:390-438` | fidèle |
| 55 | `curePlayer` : hors de 50 blocs → oublié ; soin `max − health − 5 − niveau` ; `playerToHeal` **non** remis à zéro | `:445-467` | fidèle |
| 56 | `getStateAfterPickUp` → `CURE` | `:470-473` | fidèle |
| 57 | `wander` : soin `max − health − 5 − niveau`, retour `START_WORKING` | `:480-506` | fidèle |
| 58 | `hasCureInInventory` : **tous** les remèdes, au compte | `:525-535` | fidèle |
| 59 | cadence des six états de travail | `:88-93` | fidèle |

### Croque-mort — `EntityAIWorkUndertaker.java`

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 60 | cadences : `IDLE` 60, six états 5 | `:90-96` | fidèle |
| 61 | inhumation en attente reprise d'abord | `:121-125` | fidèle |
| 62 | tombe courante : marche, `instanceof`, sinon `ClearCurrentGrave` + `WANDER` | `:127-144` | fidèle |
| 63 | `wander` : flânerie de 10 si dans le bâtiment, sinon retour | `:153-168` | fidèle |
| 64 | `emptyGrave` : pelle, tombe, marche (3 blocs) | `:176-195` | fidèle |
| 65 | tombe vide → `TRY_RESURRECT` | `:200-203` | fidèle |
| 66 | inventaire plein → `INVENTORY_FULL` | `:205-208` | fidèle |
| 67 | effort de 100 points, `+= compétence primaire` | `:210-215`, `UndertakerConstants.java:61` | fidèle |
| 68 | transfert réussi → `TRY_RESURRECT` ; sinon `IDLE` | `:219-225` | **corrigé-doc** (§5.2) |
| 69 | `digGrave` : pelle, tombe, marche, `instanceof` | `:233-256` | fidèle |
| 70 | `digIfAble` faux → reste | `:264-267` | fidèle |
| 71 | cassure : XP au primaire, `ClearCurrentGrave`, `setLastGraveData` | `:269-273`, `:292-297` | fidèle |
| 72 | `digGrave` **ne touche pas** `effortCounter` | `:233-277` (aucune écriture) | **divergent-corrigé** (§3.5) |
| 73 | effort de 400 points de **mana**, `+= secondaire` | `:337-346`, `UndertakerConstants.java:71` | fidèle |
| 74 | drapeau de vidage posé **avant** le tirage | `:348` | fidèle |
| 75 | chance `niveau×0,005 + mana×0,00125 + recherche + totem`, plafonnée | `:387-403` | fidèle |
| 76 | bris de totem `nextDouble() <= 0,01`, bonus acquis | `:351-355`, `:410-432` | fidèle |
| 77 | succès → `INVENTORY_FULL`, donnée oubliée, bloc retiré | `:357-374` | fidèle |
| 78 | échec → `DIG_GRAVE` | `:378` | fidèle |
| 79 | `buryCitizen` : pelle, donnée de tombe, place libre, marche (4 blocs) | `:440-473` | fidèle |
| 80 | cimetière plein → message, donnée oubliée, `INVENTORY_FULL` | `:456-468` | fidèle |
| 81 | effort de 400 points, `+= primaire` | `:475-481`, `UndertakerConstants.java:66` | fidèle |
| 82 | `buryCitizenHere` faux → place oubliée, reste | `:485-489` | fidèle |
| 83 | succès → `INVENTORY_FULL`, donnée oubliée, vidage | `:494-498` | fidèle |
| 84 | `wantInventoryDumped()` consommé une fois | `:507-515` | fidèle |

### Commun

| # | Règle (Rust) | Java | Verdict |
| ---: | --- | --- | --- |
| 85 | onze états, noms Java, drapeaux `isOkayToEat` | `AIWorkerState.java:169`, `:174`, `:179`, `:184`, `:599`, `:604`, `:609`, `:611`, `:613`, `:615`, `:617` | fidèle |
| 86 | trois états de dossier `NEW` / `REQUESTED` / `TREATED` | `Patient.java:16-21` | fidèle |
| 87 | remèdes = liste d'objets avec compte | `Disease.java:24` | **partiel** (§4.4) |
| 88 | compétence **secondaire** de l'enchanteur et du guérisseur | `BuildingModules.java:481-483`, `:606-607` | **corrigé-doc** (§5.1) |
| 89 | compétence primaire / secondaire du croque-mort | `BuildingModules.java:614-616` | fidèle |
| 90 | 45 refus nommés, chacun avec sa ligne et sa clé | absence de type en Java | fidèle (extension assumée) |

Aucun `unwrap()`, `expect()`, `panic!`, `todo!` ni `unimplemented!` dans les sept fichiers
(vérifié par recherche) : conforme à la règle 5.

---

## 3. Divergences corrigées

### 3.1 Le vidage de l'enchanteur confondait deux méthodes (`:135`)

Java :

```java
if (wantInventoryDumped())            // EntityAIWorkEnchanter.java:135
{
    return getState();                // :138
}
```

et la classe de base :

```java
protected boolean wantInventoryDumped() { return false; }                       // :434-438
protected boolean inventoryNeedsDump()                                          // :409-416
{
    return getState() != INVENTORY_FULL && canBeInterrupted() &&
             (…isInventoryFull()
                || job.getActionsDone() >= getActionsDoneUntilDumping()
                || wantInventoryDumped())
             && !(job instanceof JobDeliveryman);
}
```

**Avant** (`enchanter.rs`) : `if dump_due(facts, trade)`, où `dump_due` réunissait
`inventory.full || actions_done >= 1 || want_inventory_dumped`. Avec un seuil d'**une**
action (`:214-218`), toute action comptée faisait refuser l'atelier, le drain et
l'enchantement ; c'est exactement le contraire de « la branche est morte en Java », que
`RAPPORT.md` §4.1 affirmait déjà. Deux méthodes distinctes étaient fusionnées.

**Après** : `if trade.want_inventory_dumped` — `wantInventoryDumped()` seule. Le
`inventoryNeedsDump` reste porté **une** fois, pour les trois métiers, par
`mod::dump_due`, qui l'expose à un appelant ; la table de base, elle, garde sa copie privée
sur sa propre `Scene` (`crate::ai::worker::inventory_needs_dump`). La copie locale
`enchanter::dump_due`, qui dupliquait la règle une troisième fois, est supprimée (règle 6).

**Test corrigé** : `decide_walks_the_walk_the_dump_the_station_and_the_book_in_java_s_order`
affirmait `dump_due(&facts, ..)` faux à zéro action puis vrai à une action — donc que `:135`
lisait le compteur. Remplacé par une assertion inverse : avec `actions_done = 1`, `decide`
rend `NoAncientTome` et **pas** `DumpDue`.

### 3.2 Toutes les stations drainées rendait `START_WORKING` au lieu d'`IDLE` (`:171`)

```java
final BlockPos posToDrainFrom = module.getRandomBuildingToDrainFrom();   // :168
if (posToDrainFrom == null)
{
    return IDLE;                                                        // :171
}
```

**Avant** : `None => decision.because(ServiceRefusal::NoGatherableBuilding)` — `next: None`,
c'est-à-dire « rester dans l'état courant », donc `START_WORKING` puisque `decide` y est
appelée. Le test l'asservissait (`assert_eq!(decision.next, None, "reste dans START_WORKING")`).

**Après** : `.going(ServiceState::Base(WorkerState::Idle))`, et le test attend `IDLE` en
citant `:171`. La différence est réelle : un enchanteur qui reste en `START_WORKING` repasse
`decide` tous les 5 ticks (`AbstractEntityAICrafting.java:166`), un enchanteur en `IDLE`
attend 20 (`:164`) et laisse la table de base faire son vidage.

### 3.3 L'enchantement payait sans butin (`:271-282`)

```java
final List<ItemStack> loot = currentRecipeStorage.fullfillRecipeAndCopy(getLootContext(), building.getHandlers(), true);
if (loot != null)                                                       // :272
{
    final int enchantmentLevel = loot.stream()…max().orElse(0);
    data.getCitizenSkillHandler().incrementLevel(Skill.Mana, -enchantmentLevel);  // :279
    recordEnchantmentStats(loot);                                       // :280
    incrementActionsDoneAndDecSaturation();                             // :281
}
```

**Avant** : `Effect::Enchanted` puis `Effect::ActionsDone` étaient émis inconditionnellement.

**Après** : un fait `EnchanterFacts::loot_obtained` (`:271-272`) porte la garde ; sans butin
la passe rend `IDLE` avec **zéro** ordre, comme Java (`:285-287`). Le test
`enchanting_runs_three_hundred_ticks…` porte `loot_obtained: true` et vérifie la liste
exacte `[Enchanted, ActionsDone]`, plus un cas sans butin où la liste est vide.

### 3.4 `cure()` sans maladie ne disait pas de rendre dix points de vie (`:335`)

```java
if (disease == null)
{
    currentPatient = null;
    citizen.heal(10);                                       // :335
    worker.getCitizenExperienceHandler().addExperience(BASE_XP_GAIN);   // :336
    return DECIDE;
}
```

**Avant** : ce chemin émettait `Effect::Treated { patient, xp }`, le **même** variant que le
chemin « maladie soignée » (`:378-380`), qui lui ne rend aucun point de vie et enregistre une
statistique. Un appelant ne pouvait pas distinguer les deux, et `MANQUANT.md` §5 documentait
même `citizen.heal(10)` comme rendu par `Effect::Treated`.

**Après** : `Effect::HealedTen { patient }` (`:335`) puis `Effect::Treated { patient, xp }`
pour l'XP (`:336`) ; `Treated` reste réservé aux chemins `:378-379` et `:432-433`, et sa
documentation dit désormais « l'XP seulement » (les statistiques `recordTreatmentStats` sont
hors périmètre, comme toutes les statistiques). Test
`a_patient_without_a_disease_receives_ten_hit_points_and_no_item` corrigé en conséquence.

### 3.5 `digGrave` remettait `effortCounter` à zéro

Java ne lit ni n'écrit `effortCounter` dans `digGrave` (`:233-277`) : le compteur appartient
aux trois gestes à effort (`:213`, `:343`, `:479`). **Avant**, le Rust faisait
`memory.undertaker.effort_counter = 0;` avant de rendre `BURY_CITIZEN` — ce qui effaçait
l'effort d'un geste interrompu que Java, lui, aurait conservé. **Après** : la ligne est
retirée, la mémoire n'est plus touchée par cette passe, et le paramètre est nommé `_memory`
avec la raison en commentaire.

---

## 4. Divergences gardées, et pourquoi

### 4.1 `walkToBuilding(bâtiment nul)` rend **vrai** — et le fait doit le dire

```java
protected final boolean walkToBuilding(final IBuilding building)
{
    if (building == null) { return true; }          // AbstractEntityAIBasic.java:815-820
    return EntityNavigationUtils.walkToBuilding(worker, building);
}
```

Dans `gatherAndDrain`, Java appelle `walkToBuilding(buildingWorker)` **avant** de tester
`buildingWorker == null` (`:314` puis `:319`). Sur un bâtiment disparu, la marche rend donc
vrai et la branche atteinte est `:319-324` (`DrainBuildingGone`), pas `:314-317`. Le port ne
peut pas reproduire cette inversion puisqu'il lit deux faits ; **gardé**, mais
`EnchanterFacts::at_drain_building` documente maintenant qu'un bâtiment absent compte comme
« arrivé » — sinon un appelant qui pose `false` obtiendrait `NotAtHut` à l'infini.

### 4.2 L'enchantement du drain n'est pas modélisé (`:414-423`)

```java
final int attempts = (int) (getSecondarySkillLevel() / 5.0);
for (int i = 0; i < attempts; i++) { … EnchantmentHelper.enchantItem(…); break; }
```

Le port paie le livre, la mana et l'XP (`Effect::Drained`) mais n'a aucun moyen de dire
« enchanter cet objet de l'inventaire du citoyen » : ni les `ItemStack`, ni la table
d'enchantement ne sont exposés. **Gardé** et déclaré dans `MANQUANT.md` §5 ; c'est une perte
réelle pour l'appelant, pas une divergence de décision.

### 4.3 Un seul tirage de guérison pour tous les patients

Java appelle `testRandomCureChance()` **par patient** `REQUESTED` (`:143`), donc chaque
patient a sa chance. Le port lit un unique `HealerFacts::cure_roll` pour le tick, donc le
premier patient `REQUESTED` non nul gagne ou perd pour tous. **Gardé** : un fait scalaire est
rejouable, un vecteur de tirages ne l'est pas davantage et alourdirait la scène ; la limite
est écrite dans `healer.rs` (en-tête) et `MANQUANT.md` §6.

### 4.4 Les remèdes sont des couples `(objet, compte)`

`Disease.isCureItem` compare `new ItemStorage(stack)` au remède (`Disease.java:44-47`) :
identité d'objet **et** NBT. Le port compare `(identifiant, compte)`. **Gardé** : les
`ItemStack` n'existent pas dans cette couche ; signalé comme partiel.

### 4.5 Le dossier du citoyen lointain est réidentifié

`wander` compare l'identifiant mémorisé à celui du fait (`remote.id != id` → `DECIDE`), là où
Java garde une poignée d'entité (`remotePatient`, `:68`). C'est une conséquence du choix
« la mémoire ne contient pas d'entité » ; les deux réponses coïncident tant que l'appelant
fournit le citoyen mémorisé.

---

## 5. Prémisses fausses, dites plutôt que contournées

### 5.1 « La compétence secondaire est la mana » — faux pour deux métiers sur trois

| Métier | Primaire | Secondaire | Déclaration |
| --- | --- | --- | --- |
| Enchanteur | `Skill.Mana` | `Skill.Knowledge` | `BuildingModules.java:606-607` |
| Guérisseur | `Skill.Mana` | `Skill.Knowledge` | `BuildingModules.java:481-483` |
| Croque-mort | `Skill.Strength` | `Skill.Mana` | `BuildingModules.java:614-616` |

`EnchanterFacts::mana_level` et `HealerFacts::mana_level` étaient donc mal nommés et
documentés comme « = `Skill.Mana` » : le champ reçoit la **secondaire**, qui est Knowledge
pour ces deux métiers. Renommés `secondary_skill`, constante `MANA_PER_ROLL` renommée
`SECONDARY_PER_ROLL`, et les trois citations ajoutées. Le comportement ne change pas (la
valeur attendue est la même), mais un appelant qui aurait lu le commentaire et passé la mana
aurait donné au guérisseur la compétence **primaire** — un bug silencieux.

`UndertakerFacts::primary_skill` citait `:213`, `:343`, `:479` : `:343` est une lecture de la
**secondaire** ; la citation est corrigée en `:213`, `:479`.

### 5.2 « Le croque-mort vide la tombe » : le refus `NotAGrave` couvre deux cas

`emptyGrave` tombe sur le même `return IDLE` (`:225`) quand le bloc n'est pas un
`TileEntityGrave` **et** quand `transferAllItemHandler` échoue. Java ne distingue pas les
deux ; le port non plus, mais le nom du refus ne décrivait que le premier. Documentation des
deux corrigée (`state.rs`), comportement inchangé.

### 5.3 « Refus quand la cible n'est pas enchanteresse » : ce refus n'existe pas

Ni `decide` ni `gatherAndDrain` ne testent le métier du citoyen drainé. La seule restriction
est **de fait** :

```java
for (final Optional<AbstractEntityCitizen> citizen : getModuleForJob().getAssignedEntities())  // :329-330
```

et

```java
protected WorkerBuildingModule getModuleForJob() { return (WorkerBuildingModule) job.getWorkModule(); }  // AbstractEntityAIBasic.java:670-673
```

`job.getWorkModule()` est le module qui **emploie** le citoyen (`AbstractJob.java:148-152`),
c'est-à-dire la hutte de l'enchanteur — alors que la marche, elle, va à la station tirée
(`:313-317`). Java ne peut donc tirer que parmi les affectés de la hutte de l'enchanteur (un
seul, `(b) -> 1`). Le port garde la règle et laisse l'appelant fournir la liste ; la
documentation de `DrainWorker` dit maintenant cela au lieu de « les citoyens du bâtiment
drainé », qui était faux. **Savoir si MineColonies voulait l'autre bâtiment reste
`a verifier`** : aucune ligne ne le dit, et je ne peux pas lire un ticket upstream depuis ce
conteneur.

---

## 6. Ce que je n'ai pas pu vérifier

1. **Que ça compile et que les tests passent.** Aucune compilation lancée (consigne). Les
   modifications sont locales et typées, mais un `cargo test` de l'orchestrateur tranchera.
2. **`crate::ai_build::crafter::next_crafting_state`** (le corps de `getNextCraftingState`,
   `AbstractEntityAICrafting.java:298-317`) : hors de ma zone d'écriture. J'ai seulement
   vérifié que ses quatre sorties (`IDLE` `:302`, `INVENTORY_FULL` `:308`, `QUERY_ITEMS`
   `:313`, `GET_RECIPE` `:316`) ne contiennent jamais `START_WORKING`, ce dont dépend la
   garde de `:130`.
3. **`crate::ai::worker`** : les constantes (`STANDARD_DELAY` 5, `REQUEST_DELAY` 60,
   `ACTIONS_UNTIL_DUMP` 32, `WOKR_IN_BUILDING_DIST` 7) sont justes ; le comportement de
   `JobAi` (le `waitingForSomething` qui dépense `delay`) n'a pas été audité ici.
4. **Les deux autres maladies** (`MEASLES`, `SMALLPOX`) : seul `INFLUENZA` a été comparé au
   fichier `colony/diseases/influenza.json` (carotte 1 + pomme de terre 1, exact). Les deux
   autres appartiennent à `crate::citizens::happiness::disease`, hors périmètre.
5. **`GraveData`, `resurrectCivilianData`, `buryCitizenHere`, `getRandomFreeVisualGravePos`** :
   lus comme des faits ; leur implémentation n'est pas dans cette tranche.
6. **`BuildingHospital.getPatients()`** : l'ordre d'itération n'est pas garanti en Java (map) ;
   le port itère `HealerFacts.patients` dans l'ordre du vecteur. La règle « le premier dossier
   qui demande quelque chose gagne » est fidèle, l'ordre exact ne l'est pas — et ne peut pas
   l'être sans imposer une structure à l'appelant.
7. **L'intention derrière `getModuleForJob()`** (§5.3) : `a verifier` côté upstream.

---

## 7. Fichiers touchés

| Fichier | Ce qui change |
| --- | --- |
| `enchanter.rs` | §3.1 (`:135`), §3.2 (`:171`), §3.3 (garde du butin), suppression de `dump_due` dupliquée, 3 tests corrigés |
| `healer.rs` | §3.4 (`HealedTen`), §5.1 (`SECONDARY_PER_ROLL`, `secondary_skill`), 2 tests corrigés |
| `undertaker.rs` | §3.5 (plus de remise à zéro de l'effort), §5.2 (commentaire), 1 commentaire de test corrigé |
| `facts.rs` | `secondary_skill` (enchanteur, guérisseur), `loot_obtained`, docs de `DrainWorker` / `workers` / `at_drain_building`, citations de compétences |
| `state.rs` | documentation de `NotAGrave` (§5.2) |
| `mod.rs` | `Effect::HealedTen`, documentation de `Treated`, citation `inventoryNeedsDump` |
| `MANQUANT.md` | §5 (`heal(10)`, enchantement du drain, gestes d'animation), §6 (tirages partiels) |
| `RAPPORT.md` | un compteur : 31 → 32 `Effect` |

Le module n'importe toujours pas `mod_api`, aucun `unwrap()` n'a été introduit, et aucun
fichier hors de `src/ai_work_12` n'a été modifié.
