# RAPPORT DE RELECTURE — `src/ai_work_07` contre le Java

**Mission** : relire la fidélité de `beekeeper.rs`, `composter.rs`, `nether.rs`, `facts.rs`,
`state.rs`, `tests.rs` contre `EntityAIWorkNether`, `EntityAIWorkBeekeeper`,
`EntityAIWorkComposter` et leurs classes partagées, et corriger là où une ligne Java
contredit le Rust. Aucun métier nouveau, aucune compilation (consigne), aucun commit.

---

## 0. Ce qui casse ailleurs, à lire en premier

Rien n'a été ajouté aux enums partagés de `crate::ai` : **aucun `match` d'un autre module ne
casse**. Trois changements de forme portent malgré tout sur des types publics **de ce
dossier**, et aucun d'eux n'est construit hors de `src/ai_work_07` (vérifié par
`grep -rn 'CraftedResult\|crafter_state\|NetherFacts\|ai_work_07' src/`) :

| Type | Changement | Conséquence pour un appelant |
| --- | --- | --- |
| `facts::NetherFacts` | champ `crafter_busy: bool` → **`crafter_state: CrafterState`** | un appelant qui posait `true` pose `CrafterState::Crafting` ; `FallsThrough` remplace `false` |
| `facts::NetherFacts` | nouveau champ **`worker_invisible: bool`** | `..Default::default()` continue de compiler |
| `facts::CraftedResult::Block` | nouveau champ **`loot: Vec<ProcessedItem>`** | un motif `Block { count, has_tool }` doit devenir `Block { count, has_tool, .. }` |

`WorkTrade::entry_rate()` est une méthode nouvelle (pas un variant), `mod.rs::at_work_pos`
est une fonction publique nouvelle, `nether::can_be_interrupted` aussi.

**Aucune compilation n'a été lancée** (consigne de l'orchestrateur). L'arbre est prêt à
être compilé ; les tests passent de 69 à **72** (3 ajoutés, 4 réécrits), et je n'affirme
pas qu'ils sont verts.

---

## 1. Méthode

Pour chaque règle :

1. j'ai ouvert le Java à la ligne citée par le Rust (`sed -n`, jamais un commentaire du
   Rust recopié) ;
2. j'ai **re-dérivé la règle depuis le Java d'abord** — borne, ordre, constante, cas vide —
   en écrivant la valeur attendue avant de lire le Rust ;
3. j'ai comparé, puis corrigé le Rust seulement là où une ligne Java le contredit, ou le
   **test** quand c'était l'attente qui était fausse (chaque fois, la ligne est citée ici).

Les chemins : la mission annonce les trois classes sous
`core/entity/ai/workers/crafting/`. **C'est faux** : les trois sont sous
`core/entity/ai/workers/production/` (le mineur du Nether) et
`.../production/agriculture/` (l'apiculteur, le composteur) ; `workers/crafting/` ne
contient que `AbstractEntityAICrafting` et les métiers d'établi. Trouvés par `find`, pas
devinés :

```
core/entity/ai/workers/production/EntityAIWorkNether.java                 981 lignes
core/entity/ai/workers/production/agriculture/EntityAIWorkBeekeeper.java  623
core/entity/ai/workers/production/agriculture/EntityAIWorkComposter.java  409
core/entity/ai/workers/crafting/AbstractEntityAICrafting.java             785
core/entity/ai/workers/AbstractEntityAIBasic.java                      1925
core/entity/pathfinding/navigation/EntityNavigationUtils.java         322
```

Fichiers Java ouverts pour cette relecture : les six ci-dessus, plus
`api/entity/ai/statemachine/states/AIWorkerState.java`, `AbstractAISkeleton.java`,
`api/entity/ai/workers/util/GuardGear.java`, `GuardGearBuilder.java`,
`api/util/constant/{EquipmentLevelConstants,GuardConstants,CitizenConstants,Constants}.java`,
`api/entity/ai/JobStatus.java`, `api/util/EntityUtils.java`, `api/util/BlockPosUtil.java`,
`core/colony/jobs/{JobNetherWorker,JobBeekeeper}.java`,
`core/colony/buildings/workerbuildings/{BuildingNetherWorker,BuildingBeekeeper}.java`,
`core/colony/buildings/modules/BuildingModules.java`,
`core/colony/buildings/modules/settings/StringSetting.java`,
`core/entity/citizen/citizenhandlers/CitizenSkillHandler.java`,
`core/tileentities/TileEntityBarrel.java`, `core/colony/CitizenData.java`,
`core/colony/citizens/…/CitizenSkillHandler` (chemin réel ci-dessus).

---

## 2. Le tableau

`fichier:ligne` du Rust = la ligne **après** correction. Verdict :
**fidèle** (rien à corriger), **corrigé** (divergence réelle), **partiel** (règle portée
mais incomplète, le manque est nommé), **absent** (règle laissée à l'appelant, déclarée).

### 2.1 Mineur du Nether — `nether.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | `nether.rs:701` `register` (5 cibles, `TICK_DELAY`) | `EntityAIWorkNether.java:102-106` | fidèle |
| 2 | `nether.rs:701` `START_WORKING → decide` à 5 | `AbstractEntityAICrafting.java:166` (`STANDARD_DELAY`) | fidèle |
| 3 | `mod.rs:302` `IDLE → START_WORKING` | `AbstractEntityAICrafting.java:164` (20 t) | **corrigé** (était 1) |
| 4 | `mod.rs:302` condition de cette ligne | `EntityAIWorkNether.java:147-150` `hasWorkToDo()` | absent, déclaré (`MANQUANT.md` §4) |
| 5 | `nether.rs:251` `decide` : voyage / `isInNether` | `:186-189` | fidèle |
| 6 | `nether.rs:251` `crafter_state` | `:201-206` + `AbstractEntityAICrafting.java:308`,`:313`,`:316` | **corrigé** (`INVENTORY_FULL` rendu tel quel) |
| 7 | `nether.rs:213` `check_and_request_food` | `:212-216`, `:936-950` | fidèle |
| 8 | `nether.rs:251` entrées de la recette → `IDLE` + 60 | `:219-236` | fidèle |
| 9 | `nether.rs:251` pas de portail → `IDLE` + 120 | `:238-244` | fidèle |
| 10 | `nether.rs:229` `first_missing_tool` | `:248-258` (cinq `checkForToolOrWeapon`) | fidèle (l'ordre de `Job::tools()`) |
| 11 | `nether.rs:251` pas de recette → stay / `NETHER_CLOSEPORTAL` | `:260-279` | **corrigé** (refus `NoRecipe` seulement si vraiment absente) |
| 12 | `nether.rs:251` `isReadyForTrip` faux → `IDLE` + 120 | `:282-287` | fidèle |
| 13 | `mod.rs:578` `at_hut` | `:288-291` → `EntityNavigationUtils.java:115-124` | **corrigé** (4 blocs, inclusif — c'était 7, strict) |
| 14 | `nether.rs:251` sac plein → `INVENTORY_FULL` | `:292-295` | fidèle |
| 15 | `nether.rs:251` `checkForItems` (3 sorties) | `:297-309` | fidèle |
| 16 | `nether.rs:362` `leave_for_nether` | `:317-370` | fidèle (sauf l'écriture `recordTrip`, §6) |
| 17 | `nether.rs:541` `arrived` (portail) | `:343`, `:663`, `:697` → `:800-808` | **corrigé** (7 inclusif) |
| 18 | `nether.rs:408` `stay_in_nether` : file `crafted` | `:380-566` | fidèle |
| 19 | `nether.rs:408` jeton avec combat → butin | `:384-512` | partiel, butin = fait (`AdventureToken::loot`) |
| 20 | `nether.rs:408` jeton sans combat : xp seulement | `:507-510` | partiel, l'xp est une écriture de l'appelant |
| 21 | `nether.rs:408` item bloc, outil présent | `:516-548`, `:528-531`, `:543` | **corrigé** (le butin n'est plus inventé) |
| 22 | `nether.rs:408` item bloc sans outil → 40 t | `:549-553` | fidèle |
| 23 | `nether.rs:408` autre item → `TICK_DELAY × count` | `:555-560` | fidèle |
| 24 | `nether.rs:408` `setDelay` par pile, pas après la boucle | `:561` | **corrigé** (une file de jetons ne pose plus de délai) |
| 25 | `nether.rs:408` mort → deux files vidées, `IDLE` | `:479-490` | fidèle |
| 26 | `nether.rs:408` file `processed` puis `NETHER_RETURN` | `:568-595` | fidèle |
| 27 | `nether.rs:615` `xp_on_drop` | `:599-626` (`nextInt(origin, bound)`) | fidèle |
| 28 | `nether.rs:472` `return_from_nether` | `:631-652` | fidèle |
| 29 | `nether.rs:498` `open_portal` | `:657-685` | fidèle |
| 30 | `nether.rs:521` `close_portal` | `:690-713` | fidèle |
| 31 | `nether.rs` note « deux bugs de `null` » | `:634`, `:692-695` (`getPortalLocation` → `null`, `:243-251`) | fidèle (écart assumé) |
| 32 | `nether.rs:554` `can_be_interrupted` | `:164-167` `!worker.isInvisible()` | **corrigé** (règle absente) |
| 33 | `nether.rs:651` `check_heal` | `:955-980` | fidèle |
| 34 | `nether.rs:666` `heal_saturation_cost` (soin × 0,25) | `:460-465` | fidèle |
| 35 | `nether.rs:624` `attack_damage`, `:638` `incoming_damage`, `ENCHANT_DAMAGE_DIVISOR` 2,5 | `:414-432`, `:406-407`, `:432` | fidèle |
| 36 | `nether.rs:680` `gear_for` + `ARMOR_TIERS` | `:110-114`, `:844-934`, `GuardGearBuilder.java:31-43` | partiel : 5 paliers × 4 pièces, demande d'armure = l'appelant |
| 37 | `nether.rs:58` `TICK_DELAY` 40, `:62` `SECONDARY_DAMAGE_REDUCTION` 0,005 | `:71`, `:76` | fidèle |
| 38 | `nether.rs:90` `MAX_PER_PERIOD` 1 | `BuildingNetherWorker.java:61`, `:257-260` | **corrigé** (commentaire « une recherche peut le changer » faux) |
| 39 | `nether.rs:85` `FOOD_STOCK` 16, `BASE_PHYSICAL_DAMAGE` 3, saturations 60/6/10 | `:938`, `GuardConstants.java:173`, `ICitizenData.java:30` | fidèle |
| 40 | `nether.rs:672` `vault_travel_ticks` = 400 × items | `:176` | fidèle |
| 41 | `nether.rs:242` `is_ready_for_trip` (`< 1`) | `BuildingNetherWorker.java:215-228` | fidèle |

### 2.2 Apiculteur — `beekeeper.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 42 | `beekeeper.rs:534` `register` (5 cibles, taux 20/1/1/1/20) | `EntityAIWorkBeekeeper.java:110-114` | fidèle |
| 43 | `mod.rs:302` `IDLE → START_WORKING` à 1 | `EntityAIWorkBeekeeper.java:109` | fidèle (le taux est devenu par-métier) |
| 44 | `beekeeper.rs:363` `start_working` | `:185-193` | **corrigé** (`setDelay(2)` manquait) |
| 45 | `beekeeper.rs:380` `prepare_for_herding` | `:161-178` | fidèle (40, cisailles puis bouteilles) |
| 46 | `beekeeper.rs:206` `decide_delay` | `:202` | **corrigé** (compétence > 99 → 39, pas 40) |
| 47 | `beekeeper.rs:394` `decide_what_to_do` : ruches vides | `:204-211` | fidèle (100) |
| 48 | `beekeeper.rs:394` liste de fleurs vide + élevage | `:213-219` | fidèle (100) |
| 49 | `beekeeper.rs:394` ruche pleine avant tout | `:221-226` | fidèle |
| 50 | `beekeeper.rs:342` compteur sans abeille, plafond 100 | `JobBeekeeper.java:16`, `:50-56`, `:71-74` | fidèle |
| 51 | `beekeeper.rs:394` élevage avant oisiveté | `:253-258` | fidèle |
| 52 | `beekeeper.rs:229` `hive_to_harvest` (niveau 5) | `:314-333` | fidèle (+ `invalid_hives`, l'écriture laissée à l'appelant) |
| 53 | `beekeeper.rs:250` `breeding_pair` | `:272-289` | fidèle (`!isBaby()` puis `getAge()==0`) |
| 54 | `beekeeper.rs:271` `is_ready_for_breeding` | `:441-475` | fidèle (deux `false` nommés, ordre de Java) |
| 55 | `beekeeper.rs:220` `has_max_animals` (`>=`, `level × 3`) | `:130-137` | fidèle |
| 56 | `beekeeper.rs:445` `breed_animals` | `:266-305` | fidèle |
| 57 | `beekeeper.rs:472` `harvest_honey` (outil, ruche, marche, produit) | `:341-416` | fidèle |
| 58 | `beekeeper.rs:319` `use_shears` (HONEYCOMB / BOTH alterné) | `:343`, `:382`, `:396` | fidèle |
| 59 | `beekeeper.rs:299` `harvest_products` (3 cires / 1 bouteille) | `:371-397`, `:603-611` | fidèle |
| 60 | `beekeeper.rs:330` `bees_get_angry` + durée 400..800 | `:399-412` | fidèle |
| 61 | `facts.rs:171` niveau de miel ≥ 5 | `:321` | fidèle |
| 62 | `facts.rs:219` `will_breed` = `age == 0` | `:287` | fidèle |
| 63 | `facts.rs:257` `needs_shears` / `needs_bottles` | `:164`, `:172` | fidèle |
| 64 | `facts.rs:487` `BeekeeperFacts` (levée du doute sur `:756`) | `:134`, `:527` | **corrigé** (citation) |
| 65 | `facts.rs:545` `max_bees`, `flower_count` | `:134`, `:456-457` | fidèle |
| 66 | `beekeeper.rs` `ACTIONS_UNTIL_DUMPING` 5 | `:118-122` | fidèle |
| 67 | `facts.rs:361` `HarvestType` défaut = cire | `BuildingBeekeeper.java:53-55`, `BuildingModules.java:162`, `StringSetting.java:56` | fidèle |

### 2.3 Composteur — `composter.rs` (couture) et `crate::ai::composter`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 68 | `composter.rs:126` `ai()` rend la table de `crate::ai::composter` | `:95-102` | fidèle (pas de duplication) |
| 69 | `composter.rs:104` `harvest_product` (podzol / terre / compost) | `:316-344` | fidèle (règle qui manquait à l'autre module) |
| 70 | `composter.rs:90` `compost_count` = `(int)(6 × m)` | `TileEntityBarrel.java:322` | fidèle |
| 71 | `composter.rs:132` `PROFILE` (dump après 1 action) | `:380-384` | fidèle |
| 72 | `crate::ai::composter` : ordre récolte → remplissage | `:215-241` | fidèle (vérifié, pas corrigé : hors frontière) |
| 73 | `crate::ai::composter` : `walkToWorkPos` en `< 7` strict | `EntityNavigationUtils.java:72` (`<= 7`) | **divergent, hors frontière** (§7) |

### 2.4 États et refus — `state.rs`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 74 | `state.rs:40` `WorkState` (7 états propres) | `AIWorkerState.java:357`, `:555-575`, `:638` | fidèle |
| 75 | `state.rs:117` `okay_to_eat` (HERDER_BREED `false`) | `AIWorkerState.java:357` | fidèle |
| 76 | `state.rs:149` `belongs_to` (5 au Nether, 4 à l'apiculteur) | `:102-106` vs `Beekeeper:111-114` | fidèle |
| 77 | `state.rs:187` `WorkRefusal` (22 refus nommés) | aucun type Java | invention déclarée, chaque variant cite sa ligne |
| 78 | `state.rs:314` `asks_the_player` | aucun type Java | invention déclarée |

---

## 3. Les corrections, avant / après

### 3.1 `at_hut` : quatre blocs, pas sept — et inclusif

La découverte la plus lourde de cette relecture, parce qu'elle change des transitions.

```rust
// AVANT — mod.rs
pub fn at_hut(facts: &WorldFacts) -> bool {
    facts.worker.at
        .is_living_at_site(facts.building.position, crate::ai::worker::WOKR_IN_BUILDING_DIST)
}
```

```rust
// APRÈS — mod.rs:578
pub const BUILDING_REACH_DIST: i32 = 4;
pub fn at_hut(facts: &WorldFacts) -> bool {
    let reach = BUILDING_REACH_DIST as i64;
    facts.worker.at.dist_sqr(facts.building.position) <= reach * reach
}
```

Java : `walkToBuilding()` (`AbstractEntityAIBasic.java:757-766`) délègue à
`EntityNavigationUtils.walkToBuilding` (`:115-124`) qui passe **`BUILDING_REACH_DIST` = 4**
(`:20`) ; l'arrivée est `BlockPosUtil.dist(pos, désiré) <= distToDesired` (`:72`), donc
**incluse**. Les sept sont `WOKR_IN_BUILDING_DIST` (`:25`), la portée de `walkToWorkPos`
(`:800-808`), une autre règle. Conséquences corrigées :

- `decide` (`:288-291`) et `return_from_nether` (`:639-642`) exigent maintenant 4 blocs ;
- `startWorkingAtOwnBuilding` (`:187`) aussi ;
- et `at_work_pos` (`mod.rs:587`, nouveau) porte le 7 **inclusif** pour le portail
  (`:343`, `:663`, `:697`) et la ruche (`:364`), qui étaient en `< 7` strict.

Test corrigé (l'attente était fausse) : `at_hut_is_the_same_seven_blocks_as_walk_to_building`
affirmait « six est dedans, sept est dehors » ; il s'appelle maintenant
`at_hut_is_the_same_four_blocks_as_walk_to_building` et vérifie 3 dedans, 4 dedans, 5
dehors, plus le 7 inclusif de `at_work_pos`.

### 3.2 `IDLE → START_WORKING` : le taux n'est pas le même pour les trois

```rust
// AVANT — mod.rs:302, une seule ligne pour les trois métiers
machine.add(Transition::goto(Idle, trade.entry(), "idleToEntry", trade.entry_java(), 1));
```

```rust
// APRÈS — mod.rs:197 (WorkTrade::entry_rate) et mod.rs:302
pub fn entry_rate(self) -> u32 {
    match self {
        WorkTrade::Nether => TICKS_SECOND, // AbstractEntityAICrafting.java:164
        WorkTrade::Beekeeper => 1,         // EntityAIWorkBeekeeper.java:109
        WorkTrade::Composter => 1,         // EntityAIWorkComposter.java:97
    }
}
```

`AbstractEntityAICrafting` enregistre `IDLE → START_WORKING` à `TICKS_SECOND` = 20
(`:164`) ; l'apiculteur et le composteur à `1` (`:109`, `:97`). Un mineur du Nether met
donc quatre ticks d'IA (`ENTITY_AI_TICKRATE` = 5) à ressortir de `IDLE`, les deux autres un.
Les tests ne changent pas : chaque transition est due à son **premier** regard
(`Transition::ticks_to_update` démarre à 0, `src/ai/state.rs:382`), donc la première sortie
d'`IDLE` reste immédiate.

### 3.3 `crafter_busy` → `crafter_state` : `INVENTORY_FULL` est rendu, pas avalé

```rust
// AVANT — nether.rs
if nether.crafter_busy {
    return Decision::refuse(WorkRefusal::CraftingHalfOwnsIt);
}
```

```rust
// APRÈS — nether.rs:251
match nether.crafter_state {
    CrafterState::FallsThrough => {}
    CrafterState::Base(state) => return Decision::go(Base(state)),
    CrafterState::Crafting => return Decision::refuse(WorkRefusal::CraftingHalfOwnsIt),
}
```

Java (`:201-206`) fait `if (crafterState != IDLE && crafterState != START_WORKING) return
crafterState;`. `AbstractEntityAICrafting.decide` peut répondre `INVENTORY_FULL`
(`:308`) — un état que ce port **nomme** —, plus `QUERY_ITEMS` (`:313`) et `GET_RECIPE`
(`:316`), qui sont des états de crafting. Le booléen ne distinguait pas les trois et le
mineur restait sur place dans le cas `INVENTORY_FULL`, où Java vide son sac. Le nouveau
`facts::CrafterState` garde les trois réponses : `FallsThrough`, `Base(WorkerState)`,
`Crafting`. Le refus `CraftingHalfOwnsIt` ne couvre plus que les deux états de crafting, ce
qui est la seule chose que `crate::ai::state` ne sait pas dire.

Test corrigé : `decide_walks_the_sixteen_branches_in_java_order` posait
`crafter_busy = true`; il pose `CrafterState::Crafting`. Test ajouté :
`the_crafting_halfs_own_state_is_returned_untouched` (le `INVENTORY_FULL` de `:308` est
rendu tel quel).

### 3.4 `stay_in_nether` : le butin d'un bloc n'est plus inventé

```rust
// AVANT — nether.rs, un `ProcessedItem { count: 1 }` par bloc miné
CraftedResult::Block { count, has_tool } => {
    if has_tool {
        for _ in 0..count { memory.nether.processed.push(ProcessedItem { count: 1 }); }
        delay = TICK_DELAY * count.max(1);
    } else { delay = TICK_DELAY; }
}
```

```rust
// APRÈS — nether.rs:408, le butin vient de l'appelant, comme celui d'un mob
CraftedResult::Block { count, has_tool, loot } => {
    if has_tool {
        memory.nether.processed.extend(loot);       // :531
        delay = Some(TICK_DELAY * count);            // :543
    } else { delay = Some(TICK_DELAY); }             // :552
}
```

Java (`:528-531`) fait rouler `block.getLootTable()` puis `addProcessedResultsList(mobLoot)`
— une table de butin que ce module ne peut pas rouler, exactement la frontière déjà admise
pour un mob (`AdventureToken::loot`). Le `ProcessedItem { count: 1 }` répété `count` fois
n'était pas du butin : c'était un compte de jets déguisé en objets, et il **doublait** la
file quand l'appelant y mettait le vrai butin. Test corrigé :
`one_block_item_costs_ticks_and_one_without_a_tool_costs_one` passe maintenant un `loot`
et vérifie que la file ne contient que lui.

### 3.5 `setDelay` d'un passage dans le Nether : par pile, pas après la boucle

```rust
// AVANT
let mut delay = 0;
for result in crafted { … delay = … }
memory.base.delay = delay as i32;      // 0 si la file n'avait que des jetons
```

```rust
// APRÈS — nether.rs:408
let mut delay: Option<u32> = None;
for result in crafted { … delay = Some(…) }
if let Some(delay) = delay { memory.base.delay = delay as i32; }
```

`setDelay(itemDelay)` est **dans** la branche « pile non-jeton » (`:513-562`), et
`itemDelay` est remis à zéro à chaque pile : une file de jetons d'aventure ne pose aucun
délai du tout, la valeur précédente reste. Le port forçait 0. Test étendu : la même
fonction vérifie qu'une file de jetons laisse le délai à 17.

### 3.6 `startWorkingAtOwnBuilding` : la pause de deux ticks

```rust
// AVANT — beekeeper.rs
pub fn start_working(facts: &WorldFacts) -> Decision {
    if !at_hut(facts) { return Decision::refuse(WorkRefusal::NotAtHut); }
    Decision::go(WorkState::Base(WorkerState::Preparing))
}
```

```rust
// APRÈS — beekeeper.rs:363
pub fn start_working(facts: &WorldFacts, memory: &mut WorkMemory) -> Decision {
    if !at_hut(facts) {
        memory.base.delay = START_WALK_DELAY as i32;   // :189
        return Decision::refuse(WorkRefusal::NotAtHut); // :190
    }
    Decision::go(WorkState::Base(WorkerState::Preparing)) // :192
}
```

Java (`:189-190`) : `if (!walkToBuilding()) { setDelay(2); return getState(); }`. Le `2`
n'existait nulle part dans le port. Test ajouté : `walking_home_waits_two_ticks_before_trying_again`.

### 3.7 `decide_delay` : Java ne sature pas, il soustrait

```rust
// AVANT — beekeeper.rs
DECIDING_DELAY + (99 / skill).saturating_sub(1)     // compétence 200 → 40
```

```rust
// APRÈS — beekeeper.rs:206
let extra = (99 / skill) - 1;
(DECIDING_DELAY as i32 + extra) as u32              // compétence 200 → 39
```

`setDelay(DECIDING_DELAY + (99 / getSecondarySkillLevel() - 1))` (`:202`) : division
entière puis `- 1`. Pour 200, `99/200 = 0` et `0 - 1 = -1`, donc **39**. Valeur
inatteignable (`MAX_CITIZEN_LEVEL = 99`, `CitizenConstants.java:181`) mais la formule est la
formule. Test corrigé (`decide_delay(200)` attendait 40).

En prime, la justification citée était fausse : `CitizenSkillHandler.java:182` est dans
`addXpToSkill` (valeur par défaut d'une entrée absente), pas une preuve qu'une compétence
peut valoir 0 — le constructeur remplit **toutes** les compétences au niveau 1 (`:40-47`) et
`init` aussi (`:50-65`). Le commentaire dit maintenant que le plancher est un garde-fou et
non une règle. `MANQUANT.md` §8 est corrigé de la même façon.

### 3.8 Le refus `NoRecipe` ne ment plus quand la recette vient d'être trouvée

```rust
// AVANT
return Decision::refuse(WorkRefusal::NoRecipe); // :278
// APRÈS
return if memory.nether.recipe_set {
    Decision::stay()
} else {
    Decision::refuse(WorkRefusal::NoRecipe)
};
```

Java répond `getState()` (`:278`) dans les deux cas : quand
`getFirstFulfillableRecipe` vient de rendre une recette (`:263`), le voyage est seulement
reporté d'un tick. Le port annonçait « pas de recette » au moment même où il en trouvait
une, ce qui aurait fait écrire au joueur un diagnostic faux.

### 3.9 `canBeInterrupted` du mineur du Nether : l'invisibilité

```rust
// APRÈS — nether.rs:554 (nouveau)
pub fn can_be_interrupted(nether: &NetherFacts) -> bool {
    !nether.worker_invisible // :167
}
```

`EntityAIWorkNether` **remplace** `canBeInterrupted()` (`:164-167`) par
`!worker.isInvisible()`, au lieu du drapeau d'état de `AbstractAISkeleton`
(`:126-131`), et `inventoryNeedsDump` le lit (`AbstractEntityAIBasic.java:411`). Le citoyen
est rendu invisible quand la colonie le réapparaît loin de chez lui
(`CitizenData.java:980`) et visible au retour (`:645`). Le port ne portait pas la règle
du tout ; il porte maintenant le fait et la fonction. Test ajouté :
`an_invisible_miner_cannot_be_interrupted`.

### 3.10 Citations corrigées (faux positifs de la relecture précédente)

| Avant | Après | Ce que dit le Java |
| --- | --- | --- |
| `citizenInNether` (`JobNetherWorker.java:40`) | `:25` (`setInNether` `:147-151`) | `:40` est `TAG_IN_NETHER`, un `String` |
| `building.getBuildingLevel()` (`:134`, `:756`) dans `BeekeeperFacts` | `:134` seul | `:756` est `setEquipSlot` du **mineur du Nether** |
| `NetherFacts::at` « pour les distances (`:407`) » | `:343`, `:663`, `:697`, `:520`, `:538` | `:407` est la réduction de dégâts, pas une distance |
| « une compétence à zéro permise par `CitizenSkillHandler.java:182` » | `:40-47`, `:50-65`, `:167-170` | toutes les compétences démarrent à 1 |
| « `MAX_PER_PERIOD` : une sortie par jour jusqu'à recherche » | `:257-260` rend la constante | `getMaxPerPeriod()` n'applique aucune recherche |
| `ArmorTier` : 5 paliers sans dire ce qu'ils couvrent | dit : 4 pièces par palier, `levelRange` non lue | `GuardGearBuilder.java:38-41`, `GuardGear.java:149-156` |
| `hives` « dans l'ordre de la hutte » | ordre de `HashSet`, non spécifié | `BuildingBeekeeper.java:65`, `:149-152` |
| `bees` « chaque abeille autour des ruches » | dit : une abeille dans deux boîtes est listée deux fois | `:593-600` |
| `NetherFacts::default` « pas d'outil » | « aucun outil manquant » | `missing_tools` est la liste des absents |

---

## 4. Ce que j'ai gardé, et pourquoi

1. **Le doublon `composter.rs` = couture, pas seconde table.** `crate::ai::composter`
   porte déjà les six cibles (`:95-102`) et le profil (`:380-384`) ; j'ai relu son ordre
   récolte → remplissage (`:215-241`) et son `getMaterials` (`:139-196`) : il est fidèle.
   Le réécrire ici aurait donné deux tables pour un métier. La seule règle qui manquait
   vraiment (le produit du baril, `:316-344`) reste dans mon dossier et n'est pas branchée
   — c'est une décision d'orchestrateur, pas une ligne à prendre en douce.
2. **Le refus nommé `CraftingHalfOwnsIt`** garde `QUERY_ITEMS`/`GET_RECIPE` hors du port :
   `crate::ai::state::WorkerState` ne les a pas, et les inventer aurait été de l'API fictive.
3. **Les cinq outils nommés** (`first_missing_tool`) : Java fait un OU de cinq booléens
   (`:253`) et ne peut pas dire lequel manque ; l'ordre est celui de `Job::NetherWorker
   .tools()` (`jobs/job.rs:115`), qui est l'ordre des cinq lignes.
4. **`is_ready_for_breeding` : deux `false` nommés.** Java écrit **un** booléen
   (`:453`) et ne distingue pas « colonie pleine » de « pas deux abeilles » ; le port les
   garde séparés, dans l'ordre où Java les évalue, uniquement pour le message. Documenté
   dans la fonction depuis cette relecture.
5. **Une seule liste d'abeilles par tick.** Java appelle `searchForAnimals` deux fois
   (`:228`, `:449`) ; le port réutilise le fait. Documenté.
6. **`worker_invisible` plutôt que `in_nether`** : Java teste `isInvisible()`, qui dépend
   du respawn de la colonie (`CitizenData.java:980`), pas du drapeau du job. Les deux
   coïncident en pratique, ils ne sont pas la même règle.
7. **Les écarts déjà assumés du `RAPPORT.md` §5** restent : pas d'action, pas de combat,
   pas de table de butin, deux `NullPointerException` évitées, cinq nombres du combat
   fournis à l'appelant. La relecture ne les a pas contredits.

---

## 5. Ce que je n'ai pas pu vérifier

1. **Rien n'a été compilé ni exécuté** (consigne). Les changements touchent des signatures
   (`start_working`, `crafted: Block { loot }`, `crafter_state`), donc je ne peux pas
   affirmer que l'arbre compile : il est **prêt à compiler**, et les 72 tests sont à faire
   tourner par l'orchestrateur.
2. **Le rendu de `Machine::step` sur un taux de 20.** J'ai lu `count_down`
   (`src/ai/state.rs:470-486`) et le départ à `ticks_to_update = 0` (donc premier regard =
   tir immédiat) : c'est ce qui fait que changer `entry_rate` ne casse pas les tests de
   marche. Je ne l'ai pas fait tourner.
3. **`src/crafting`** (`AbstractEntityAICrafting.decide` / `checkForItems`) n'est pas
   déclaré dans `lib.rs` : je n'ai vérifié que le Java et la façon dont le port le
   contourne, pas ce que le module Rust ferait s'il était compilé.
4. **`CitizenSkillHandler`** : je n'ai pas cherché toutes les écritures de niveau (objets,
   recherche). J'ai vérifié le constructeur (`:40-47`), `init` (`:50-65`), `getLevel`
   (`:167-170`), `incrementLevel` (`:173-177`, plafond `MAX_CITIZEN_LEVEL`) et
   `MAX_CITIZEN_LEVEL = 99` (`CitizenConstants.java:181`) : de quoi affirmer que 0 et > 99
   sont hors du domaine normal, pas de quoi prouver qu'aucun code exotique ne les écrit.
5. **Les 400 lignes de `EntityAIWorkNether` que je n'ai pas re-dérivées** : le rendu
   (`updateRenderMetaData` `:117-144`), `goToVault` (`:170-180`), `logAllEquipment`
   (`:787-814`), `attemptToEat` (`:829-838`) et `getEdiblesList` (`:819-824`) ne décident
   rien : je les ai lues mais elles sont hors du périmètre « décision », et les écarts
   éventuels y seraient sans effet sur une transition.
6. **`src/ai/composter.rs` n'est pas à moi.** Sa remise à `<= 7` pour `walkToWorkPos`
   (ligne 328 et 356, `is_living_at_site` strict) et le même 4-vs-7 sur son `at_hut`
   (ligne 263) sont de vraies divergences, mais hors de ma frontière d'écriture : elles
   sont listées au §7 pour l'orchestrateur.
7. **Le module `src/ai/worker.rs`** a le même 7-pour-`walkToBuilding` (lignes 1116 et
   1217) : signalé, non touché.

---

## 6. Ce que le port ne fait toujours pas (et qui reste nommé)

- `building.recordTrip()` (`:347`), `ExpeditionLog` (`:333`, `:350`, `:476`, `:499`,
  `:572`, `:593`), `setNextRespawnPosition` (`:195-197`), `checkAndRequestArmor`
  (`:844-934`), `needsCurrently` (`:946`), `clearItemHandler` (`:486`),
  `triggerInteraction` (`Beekeeper:208`, `:216`, `:238`), `createRequestAsync`
  (`:461-467`), `checkForToolOrWeapon` (`:166`, `:531`) : des écritures, `MANQUANT.md` §6.
- `hasWorkToDo()` du mineur (`:147-150`) et la condition de la ligne
  `IDLE → START_WORKING` : moitié `src/crafting`, `MANQUANT.md` §4.
- La boucle de combat (`:409-474`) et ses deux tirages par round : `MANQUANT.md` §5.
- Le produit du baril (`harvest_product`) n'est **pas** branché sur
  `crate::ai::composter::harvest_barrels` : une ligne chez son propriétaire.

---

## 7. À faire hors de ma frontière (fichier:ligne et correction exacte)

Je n'ai touché aucun de ces fichiers.

1. `src/ai/composter.rs:328` et `:356` — remplacer
   `facts.worker.at.is_living_at_site(target, WOKR_IN_BUILDING_DIST)`
   par `crate::ai_work_07::at_work_pos(facts.worker.at, target)` (ou, sans dépendance,
   `dist_sqr(target) <= (WOKR_IN_BUILDING_DIST as i64).pow(2)`), parce que
   `walkToWorkPos` arrive à `dist <= 7` inclusif (`EntityNavigationUtils.java:72`).
2. `src/ai/composter.rs:263` — même correction de portée : `at_hut` doit être
   `BUILDING_REACH_DIST` = 4 inclusif (`EntityNavigationUtils.java:20`, `:123`), pas
   `< 7`.
3. `src/ai/worker.rs:1116` et `:1217` — même question pour les deux `is_living_at_site(…,
   WOKR_IN_BUILDING_DIST)` qui servent de `walkToBuilding` ; la règle Java est 4 inclusif.
   À trancher une fois pour tout le crate plutôt que module par module.
4. `src/ai/worker.rs` — `JobProfile` n'a pas de champ pour `canBeInterrupted()` ; le jour
   où un second métier le remplace (le mineur du Nether est le premier), il faudra un
   champ, sinon chaque appelant devra se souvenir de `nether::can_be_interrupted`.
