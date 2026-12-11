# MANQUANT — ce que `src/ai_work_07` voulait faire et qui n'était pas possible

Écrit pour les trois buts de ce lot (mineur du Nether, apiculteur, composteur). Chaque
entrée dit **ce que je voulais faire**, **ce qui existe réellement** (avec la déclaration
lue), **ce que j'ai fait à la place**, et **ce que ça coûte**. Rien n'est contourné en
silence : le module ne compile que sur `core`, `crate::` et `crate::jobs`, il n'importe pas
`mod_api`.

Les déclarations citées sont dans
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/` (SDK épinglé `4dc6455d`).

---

## 0. Rien à demander au SDK, et c'est le résultat, pas un oubli

**Voulu.** Décider si ce lot a besoin d'une surface d'API neuve.

**Ce qui existe.** Rien de ce module ne touche `mod_api` : ni les trois tables, ni les
faits, ni les refus. Le module est un ensemble de fonctions pures sur des données, comme
`crate::ai` et `crate::ai_gather` avant lui. Les six hooks du crate (`block_entity`,
`right_click_block`, `register_commands`, `run_mod_command`, `entity_join_level` et aucun
tick) sont déclarés dans `src/lib.rs` et **aucun** ne permet de faire tourner une IA de
métier ; c'est pour ça que la décision est séparée de l'action.

**Fait à la place.** Aucune API inventée, aucune méthode supposée. Ce fichier n'a donc
aucune entrée « il me manque un type » — les entrées ci-dessous sont des **frontières de
décision**, pas des trous d'API, et c'est écrit pour qu'on ne les confonde pas.

**Coût.** Le jour où un hook de tick par entité arrivera, l'appelant de ce module sera
`crate::loops` (voir `src/loops/`) et rien ici ne changera.

---

## 1. La moitié « métier » de `WorldFacts` est un enum fermé

**Voulu.** Poser les faits du mineur du Nether et de l'apiculteur **dans** `WorldFacts`, à
côté de ceux du composteur et du constructeur, pour qu'un seul type décrive toutes les
scènes.

**Ce qui existe.** `crate::ai::facts::JobFacts` a exactement deux variantes, `Composter` et
`Builder`, plus `Unported` (`src/ai/facts.rs:778-788`). Ce fichier est hors de la frontière
d'écriture de cet agent (règle 1).

**Fait à la place.** `WorkScene` **enveloppe** `WorldFacts` au lieu de l'étendre :

```rust
pub struct WorkScene { pub facts: WorldFacts, pub job: WorkJob, pub memory: WorkMemory, pub refusal: … }
```

`facts` est la **même valeur** que celle que `crate::ai` consomme : un appelant qui fait
tourner les deux tables remplit `WorldFacts` une fois et le passe aux deux. Rien n'est
recopié. C'est le même choix que `src/ai_gather/facts.rs`, et le même coût.

**Coût.** Deux types de scène dans le crate (`Scene`, `GatherScene`, `WorkScene`). Le jour où
l'on voudra une scène unique, il suffira d'ajouter deux variantes à `JobFacts` — mais c'est
une modification de `src/ai/facts.rs`, donc une décision d'orchestrateur.

---

## 2. Le vocabulaire de blocs ne connaît pas le portail

**Voulu.** Réutiliser `crate::ai::facts::Block` et `Blocks` tels quels.

**Ce qui existe.** `Block` (`src/ai/facts.rs:89-102`) répond à cinq questions : air /
fluide / solide / barrel / indestructible. Ce sont celles du constructeur et du composteur.
Le mineur du Nether demande **`world.getBlockState(portal).is(Blocks.NETHER_PORTAL)`**
(`EntityAIWorkNether.java:271`, `:341`, `:634`, `:677`, `:695`), et un portail n'est ni de
l'air, ni un fluide, ni un bloc ordinaire, ni un barrel, ni un indestructible.

Un enum à cinq valeurs ne peut pas le porter, et `src/ai/facts.rs` est hors frontière.

**Fait à la place.** `WorkBlock` (trois variantes : `Air`, `Portal`, `Solid`) et
`WorkBlocks`, la même forme de carte que `Blocks` (position non rapportée = air, position
marquée non chargée ≠ air, `is_loaded` avant toute règle qui s'en soucie).

**Coût.** Un troisième vocabulaire de blocs dans le crate. Les trois répondent à des
questions différentes et ne se recouvrent pas ; un enum unique obligerait à fusionner des
règles qui n'ont rien en commun.

---

## 3. La ruche n'est pas un bloc, c'est un bloc entité

**Voulu.** Lire la ruche avec le vocabulaire de blocs.

**Ce qui existe.** `getHiveToHarvest` (`EntityAIWorkBeekeeper.java:314-333`) demande
`state.is(BlockTags.BEEHIVES)` (`:319`) **et**
`BeehiveBlockEntity.getHoneyLevel(world.getBlockState(pos)) >= 5` (`:321`), et
`getBeesInHives` lit `BeehiveBlockEntity.getOccupantCount()` (`:152`). Un niveau de miel et
un nombre d'occupants ne sont pas des propriétés de bloc : ils vivent dans le bloc entité,
que ce module ne peut pas lire.

**Fait à la place.** `Hive { at, valid, honey_level, occupants }` : le *tag* devient le
booléen `valid`, le niveau et les occupants arrivent comme des nombres. La suppression des
ruches invalides (`:328`) est un **écrit** du propriétaire de la ruche, donc le port la
signale plutôt que de la faire ([`beekeeper::invalid_hives`]).

**Coût.** L'appelant doit relire les ruches de la hutte à chaque tick ; le port ne peut pas
lui-même constater qu'une ruche a cessé d'en être une.

---

## 4. La moitié `crafting` n'est pas compilée

**Voulu.** Appeler `super.decide()` et `checkForItems(...)` comme le fait Java
(`EntityAIWorkNether.java:201`, `:297`).

**Ce qui existe.** `AbstractEntityAICrafting.decide` (`:271-291`) et `.checkForItems`
(`:462-504`) vivent dans `core/entity/ai/workers/crafting/`, portés dans `src/crafting/`.
Or **`src/crafting` n'est pas déclaré dans `lib.rs`** : le commentaire au-dessus de la
ligne dit qu'une erreur de type y reste à trancher (`crafter.rs:503` / `register.rs:37`), et
le module est laissé hors compilation pour que le dépôt compile.

**Fait à la place.** Deux faits, et un refus nommé :

- `NetherFacts::crafter_state` — `super.decide()` a répondu `IDLE` ou `START_WORKING`
  (`:203`, on continue), `INVENTORY_FULL` (`AbstractEntityAICrafting.java:308`, on y va
  comme Java) ou un état de crafting (`QUERY_ITEMS` `:313`, `GET_RECIPE` `:316`). Les deux
  premiers sont portés tels quels ; les deux états de crafting, que `WorkerState` ne
  connaît pas, sont nommés [`WorkRefusal::CraftingHalfOwnsIt`] et le mineur reste sur
  place — c'est le seul état de cette branche que le port ne sait pas exprimer.
- `NetherFacts::craft_check` — `checkForItems` répond exactement trois choses utiles ici
  (`GATHERING_REQUIRED_MATERIALS`, `GET_RECIPE`, `CRAFT`), et `decide` en distingue deux
  (`:299`, `:306`). Ces trois-là sont portées ([`CraftCheck`]) parce qu'elles décident.

**Coût.** `hasWorkToDo()` (`:147-150`, `super.hasWorkToDo() || building.isReadyForTrip()`)
n'est **pas** porté : sa première moitié appartient à la table de crafting, et c'est la
condition de la ligne `IDLE → START_WORKING` que le port enregistre sans condition. Un
appelant qui veut la règle complète la compose avec `crate::ai` une fois `src/crafting`
déclaré.

---

## 5. Le combat du Nether a besoin d'une entité, d'une source de dégâts et d'une table de butin

**Voulu.** Porter la boucle de combat de `stayInNether` (`:409-474`).

**Ce qui existe.** Elle crée un `LivingEntity` (`:402`), frappe avec
`worker.hurt(source, incomingDamage)` (`:449`), lit `mob.getLootTable()` et le fait rouler
par `world.getServer().getLootData()` (`:495-496`), et tire **deux**
`worker.getRandom().nextBoolean()` par round (`:417-418`). Aucune de ces quatre choses
n'existe à ce niveau du port, et les deux tirages sont le genre de décision qui ne se
rejoue pas — donc qui ne se teste pas.

**Fait à la place.** Les quatre nombres que la boucle calcule :

| Règle | Java | Fonction |
| --- | --- | --- |
| dégâts encaissés, réduits par la compétence | `:406-407` | [`nether::incoming_damage`] |
| dégâts infligés, épée et enchantement | `:414-432` | [`nether::attack_damage`] |
| soin par round | `:955-980` | [`nether::check_heal`] |
| saturation que le soin coûte | `:460-465` | [`nether::heal_saturation_cost`] |
| xp d'un minerai | `:599-626` | [`nether::xp_on_drop`] |
| temps d'absence au vault | `:176` | [`nether::vault_travel_ticks`] |

et **la comptabilité des files** ([`nether::stay_in_nether`]), qui est la partie qui décide
de l'état suivant. Le butin d'un mob arrive dans le token comme un fait
(`AdventureToken::loot`), rempli par l'appelant après le combat — même frontière que le
reste du crate : le port décide, l'appelant agit.

**Coût.** Un token d'aventure sans `loot` rend zéro objet même si le mob en lâche ; c'est à
l'appelant de remplir.

---

## 6. Les écritures que le port ne fait pas, et qui sont nommées

Aucune n'est une API manquante : ce sont des écritures de monde, que ce crate réserve à ses
hooks. Elles sont listées pour qu'on ne les cherche pas dans le module.

| Java | Écriture | Où elle est dite |
| --- | --- | --- |
| `EntityAIWorkNether.java:347` | `building.recordTrip()` | doc de [`nether::leave_for_nether`] |
| `:333`, `:350`, `:476`, `:499`, `:572`, `:593` | `ExpeditionLog.setStatus/setCitizen/addMob/addLoot` | idem |
| `:195-197` | `setNextRespawnPosition` sur la cible de voyage | `NetherFacts::travel_target` |
| `:845-934` | `checkAndRequestArmor` : les demandes d'armure | `nether::ARMOR_TIERS`, `nether::gear_for` |
| `:940-948` | `needsCurrently` pour la nourriture | doc de [`nether::check_and_request_food`] |
| `:479-490` | `InventoryUtils.clearItemHandler` | doc de [`nether::stay_in_nether`] |
| `EntityAIWorkBeekeeper.java:208`, `:216`, `:238` | `triggerInteraction` (message au joueur) | `WorkRefusal::asks_the_player` |
| `:461-467` | `createRequestAsync(new StackList(flowers…))` | `Breeding::FlowersRequested` |
| `:166`, `:531` | `checkForToolOrWeapon` (demande d'outil) | `WorkRefusal::MissingTool` |
| `:364`, `:428` | `walkToWorkPos` | `Decision::stay()` tant qu'on n'est pas arrivé |
| `:509`, `:541` | `CitizenItemUtils.applyMending(worker, montant)` : l'XP que le mineur gagne peut réparer son outil | seul le **montant** est payé : `stay_in_nether` ajoute `xp_dropped` et `count × xp_on_drop(ore, draw)` à `WorkMemory.experience`. L'effet mending n'est pas dans le SDK (vérifié le 11/12/2026 : `grep -rn applyMending .horizon/sdk` → 0 ligne) ; il reste à écrire ici tant qu'aucune surface ne le porte |
| `:578` | `addExperience(0.2)` par objet découvert, au transfert `processed → inventaire` (`:573-581`) | la constante `XP_PER_LOOT` est nommée dans `nether.rs`, mais le site (`:570-590`) est le transfert d'inventaire, que le port ne possède pas et traite comme celui de l'appelant : **rien n'est payé ici** |

---

## 7. Les deux bugs de `null` de Java, non reproduits

**Constaté.** `returnFromNether` (`:634`) et `closePortal` (`:692-695`) font
`world.getBlockState(building.getPortalLocation())` sans vérifier que la hutte a un tag
`portal`. `BuildingNetherWorker.getPortalLocation()` (`:243-251`) répond `null` quand le
tag manque : une hutte enregistrée sans son portail fait donc lever une `NullPointerException`
au premier retour de voyage.

**Fait à la place.** Un portail absent se lit « pas de bloc de portail » et la machine
continue (`return_from_nether`, `close_portal`, et un test nommé). Une `unwrap()` sur une
donnée venue d'un fichier est interdite par la règle 5 ; ici c'est la même interdiction
appliquée à une donnée venue du monde.

**Coût.** Un écart assumé avec Java, documenté ici et dans la note du module.

---

## 8. Deux divisions qui tueraient en Java

| Java | Risque | Port |
| --- | --- | --- |
| `EntityAIWorkBeekeeper.java:202` | `99 / getSecondarySkillLevel()` : `ArithmeticException` sur un diviseur nul, ou `NullPointerException` sur une compétence absente de la carte (`getLevel`, `CitizenSkillHandler.java:167-170`) | [`beekeeper::decide_delay`] plancher le diviseur à 1 |
| `EntityAIWorkNether.java:176` | `size() * 400` en `int` | [`nether::vault_travel_ticks`] sature au lieu de déborder |

**Correction du 18/11.** L'ancienne version de ce tableau disait qu'une compétence à zéro
était « permise par `CitizenSkillHandler.java:182` ». C'est faux : la ligne 182 est dans
`addXpToSkill` (valeur par défaut d'une entrée absente de la carte) et le constructeur
remplit **toutes** les compétences au niveau 1 (`:40-47`), `init` aussi (`:50-65`). Zéro
n'est donc pas atteignable, et le plancher est un garde-fou. Conséquence mesurée : pour une
compétence au-delà de 99, Java calcule `99 / skill - 1` = `-1` et pose **39**, pas 40 —
`decide_delay` suit maintenant Java (39) au lieu de saturer.

Le second n'est pas un bug Java sur une partie normale ; c'est une `unwrap`-libre par
prudence, et c'est écrit pour qu'on ne croie pas à une règle.

---

## 9. Le repas du tour impair décide, mais ne nourrit pas (T-0176)

**Voulu.** Porter la branche impaire du combat du Nether
(`EntityAIWorkNether.java:467-473`) : au tour impair, si
`worker.getCitizenData().getSaturation() < AVERAGE_SATURATION` (`:469`,
`CitizenConstants.java:43` — `10`, comparaison stricte), `attemptToEat()` (`:829-839`)
consomme un aliment de la liste des comestibles du mineur
(`ItemStackUtils.consumeFood(stack, worker, null)`, `:838`) et remonte la saturation
de la valeur nutritionnelle de cet aliment. Sans aliment : rien (`:835`).

**Ce qui existe.** La décision est portée dans `src/ai_work_07/nether.rs` :
`AVERAGE_SATURATION = 10.0` (`:123`, source `CitizenConstants.java:43`),
[`nether::attempt_to_eat`] (`:715`) et son `EatOutcome` (`Ate` / `NotHungry` / `NoFood`,
`:692`). Sous le seuil avec un aliment, un item est retiré de `food_in_inventory` ;
à 10.0 ou au-dessus, rien ; sous le seuil sans aliment, rien. Le test
`the_odd_round_eat_decision_is_strict_below_average_saturation_and_needs_food`
(`nether.rs:1402`) prouve les trois bornes (9.9 mange, 10.0 ne mange pas, 9.9 sans
aliment ne mange pas, avec le compteur `food_in_inventory` à l'appui).

**Ce qui manque, mesuré.** La table de nutrition qui donnerait le gain de saturation
n'existe pas dans le SDK épinglé. Symboles cherchés dans `.horizon/sdk` (vérifié le
11/12/2026, arbre du dossier de travail) :

```sh
grep -rn "consumeFood" .horizon/sdk --include="*.rs"     # 0 ligne
grep -rn "FoodProperties" .horizon/sdk --include="*.rs"  # 0 ligne
grep -rn "food_properties" .horizon/sdk --include="*.rs" # 0 ligne
```

Le SDK expose bien `player_feed` (`host/players.rs:1024`) et `PlayerFood`
(`host/players.rs:477`), mais ce sont les hunger vanilla d'un `PlayerRef`
(0–20), pas la saturation d'un citoyen du mod (seuils 6/10/60 de ce module) ni la
nutrition d'un item de la liste `getEdiblesList()` du mineur. Les utiliser serait
inventer la table.

**Fait à la place.** On modélise la décision, pas le gain : `attempt_to_eat` retire
l'aliment des faits et rend `EatOutcome::Ate` ; il ne touche pas à `saturation`.
Aucun montant n'est inventé — la valeur que `consumeFood` ajouterait en Java reste
à la charge de l'appelant, le jour où le SDK exposera la nutrition d'un comestible
de citoyen.

**Ce que la branche ne peut pas faire en jeu, et pourquoi.** Même portée, la
décision ne tournera pas dans la scène de production tant que celle-ci part de
`WorldFacts::default()` (`src/wire_tick/citizen.rs:518`) et que `situation()` rend
`Situation::worker([0, 0, 0])` (`src/wire_tick/citizen.rs:721`) : le manque d'API
est documenté en `src/wire_tick/citizen.rs:712-720` (le host d'un hook ne donne
aucun fait de monde — ni saturation ni inventaire du citoyen). Câbler le monde
est hors périmètre de ce ticket (`src/wire_tick/**` intouchable) et n'a pas été
tenté.
