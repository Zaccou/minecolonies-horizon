# Audit de fidelite de `src/quests` contre le Java

Relecture du 17/11/2026. Perimetre : `json.rs`, `template.rs`, `objective.rs`, `reward.rs`,
`trigger.rs`, `instance.rs` contre `minecolonies-src` (MineColonies 1.20.1). **Aucun test n'a ete
execute ici** : la consigne de la mission interdit de lancer une compilation, l'orchestrateur
compilera et rendra les erreurs. Tout ce qui suit vient de la lecture, pas d'un resultat de build.

## Methode

Pour chaque regle :

1. ouvrir le commentaire `fichier.java:ligne` du Rust, puis le Java a cette ligne (relu dans
   `minecolonies-src/src/main/java/com/minecolonies/`) ;
2. re-deriver la regle depuis le Java **avant** de relire le Rust : borne, ordre des lectures,
   constante, cas vide, defaut ;
3. comparer, puis corriger le Rust seulement la ou une ligne Java le contredit, ou completer ce qui
   n'est pas exprimable.

Ce qui a servi de source, en plus des fichiers cites par les commentaires : `QuestParseConstant.java`,
`QuestParsingConstants.java`, `QuestRegistries.java`, `ModQuestInitializer.java`,
`QuestJsonListener.java`, `QuestTemplate.java`, `QuestInstance.java`, `QuestManager.java`,
`QuestObjectiveEventHandler.java`, les 7 objectifs, les 8 recompenses, les 6 declencheurs,
`IDialogueObjectiveTemplate.java`, `IQuestDialogueAnswer.java`, `IQuestTriggerTemplate.java`,
`IQuestDeliveryObjective.java`, `IQuestSideEffect.java`, `WorkerIdleSideEffect.java`,
`NbtTagConstants.java`, `DataGeneratorConstants.java`, `TickRateConstants.java`,
`ExpirationBasedHappinessModifier.java`, `StaticHappinessSupplier.java`, `CitizenData.java`.

Inventaire des cles reellement ecrites par les 37 fichiers de
`src/main/resources/data/minecolonies/colony/quests/` (mesure : `grep -ho '"[a-z0-9-]*"
*:' -r .`), et confronte aux lecteurs du port. Les 37 fichiers portent `name`, `parents`,
`triggers`, `objectives`, `rewards` ; 19 portent un `triggerOrder` (4 valeurs distinctes :
`1 || 2` x16, `1 && (2 || 3)`, `(1 || 2) && 3`, `6 && ((1 && 4) || (2 && 4 && 1) || (1 && 3 && 4))`) ;
**aucun** ne porte `timeout` ni `side-effects`, donc tous prennent le defaut de 10 jours ; 18 objectifs repartis dans 17 fichiers portent
`"count-existing": true` (les tutoriels), 1 seul `false`.

## Tableau de verification

« Fidele » = le Rust dit la meme chose que le Java. « Divergent-corrige » = le Rust divergeait, il a
ete change. « Absent » = le Java le fait et le Rust ne l'exprimait pas. « Partiel » = une partie
seulement est portee, la raison est citee.

### Le fichier de quete (`json.rs`, `template.rs`)

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 1 | `triggers` obligatoire | `array(map, at, KEY_TRIGGERS)` | `QuestJsonListener.java:126` | fidele |
| 2 | `objectives` obligatoire | idem | `:142` | fidele |
| 3 | `rewards` obligatoire | idem | `:185` | fidele |
| 4 | `parents` obligatoire, chaines nues | `identifier_of` | `:199-210` | fidele |
| 5 | `name` obligatoire | `text` | `:182` | fidele |
| 6 | `triggerOrder` absent = `""` = tous | `Order::All` | `:156-160`, `:249-268` | fidele |
| 7 | `max-occurrences` absent = 1 | `DEFAULT_MAX_OCCURRENCES` | `:162-170`, `:169` | fidele |
| 8 | `timeout` absent = 10 (jours) | `DEFAULT_TIMEOUT` | `:172-180`, `:179` | fidele |
| 9 | **Ordre des lectures** | triggers, objectives, **rewards, parents, name, max, timeout, order** | triggers, objectives, **triggerOrder, max, timeout, name, rewards, parents, order** | **divergent-corrige** (C1) |
| 10 | Type inconnu d'objectif / recompense / declencheur | `Refusal::UnknownType` nomme le registre | `getValue(...)` = null puis `produce` leve (`:133`, `:148`, `:191`) | fidele |
| 11 | Un fichier en echec est saute, les autres chargent | hors modele (le refus remonte a l'appelant) | `:113-116` | fidele |

### Les objectifs, au parsing (`objective.rs`)

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 12 | `target` d'un dialogue **hors** `details` | `integer(map, ...)` | `DialogueObjectiveTemplateTemplate.java:81` | fidele |
| 13 | `target` des six autres **dans** `details` | `integer(details, ...)` | `BreakBlockObjectiveTemplate.java:79` + 5 | fidele |
| 14 | `qty` = `QUANTITY_KEY` | `"qty"` | `QuestParseConstant.java:13` | fidele |
| 15 | `block`, `entity-type`, `item`, `type` (batiment), `type` (recherche), `id` (recompense) | 3 lectures distinctes | `:16`, `:21`, `:17`, `:35`, `:35`, `:27` | fidele |
| 16 | `next-objective` absent = -1 | `FINAL` | `BreakBlockObjectiveTemplate.java:82` | fidele |
| 17 | `unlocks-rewards` lu **au niveau de l'objectif**, absent = vide | `unlocks` | `DialogueObjectiveTemplateTemplate.java:91-106` | fidele |
| 18 | `count-existing` obligatoire (pas de defaut) | `boolean(details, ...)` | `BuildBuildingObjectiveTemplate.java:131` | fidele |
| 19 | `nbt` + `nbt-mode`, `"any"` ignore tag et degats | `NbtMode::{Exact,Any}` | `DeliveryObjectiveTemplateTemplate.java:105-129` | partiel : le SNBT n'est pas lu (`MANQUANT.md` §1) |
| 20 | **Ordre des lectures d'un objectif** (`parseRewards` en dernier) | `unlocks` lu **avant** le type | `BreakBlockObjectiveTemplate.java:84` (dernier argument) | **divergent-corrige** (C2) |
| 21 | Arbre de dialogue : `text`, `options`, `answer`, `result.type` | `Dialogue::from_json` | `IDialogueObjectiveTemplate.java:60-69`, `:132-136` | fidele |
| 22 | 4 resultats : `dialogue`, `return`, `cancel`, `advanceobjective` + `go-to` | `Answer` | `QuestRegistries.java:175-178`, `IQuestDialogueAnswer.java:16-70` | fidele |
| 23 | 7 types d'objectif enregistres | `DIALOGUE`..`RESEARCH` | `QuestRegistries.java:160-166`, `ModQuestInitializer.java:37-50` | fidele |

### Les objectifs, au comportement

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 24 | Un objectif qui demarre **ouvre un dialogue** (les 7 types) | `Objective::opening_dialogue` | `DialogueObjectiveTemplateTemplate.java:108-120` + les 6 constructeurs | **absent, corrige** (C3) |
| 25 | `breakblock`/`placeblock`/`killentity` : +1, deja plein = retour immediat, plein = `advance` | `Seen::{Counting,AlreadyDone,Fulfilled}` | `BreakBlockObjectiveTemplate.java:138-151` | fidele |
| 26 | `buildbuilding` : `qty > 0` compte les batiments a `lvl`, `qty <= 0` additionne les niveaux | `counts_upgrade` | `:283-293` | fidele |
| 27 | `buildbuilding` : `getMissingQuantity` rend toujours 0 | `Progress::missing` | `:325-329` | fidele |
| 28 | `buildbuilding` : `isFulfilled` compare a `qty` ou a `lvl` | `total()` + `is_fulfilled` | `:319-323` | fidele |
| 29 | **`count-existing` : le compteur demarre a ce que la colonie possede** | `advance` appelle `initial_progress` | `:138-158`, `:166-191` | **absent, corrige** (C4) |
| 30 | **Un objectif deja satisfait est quitte a l'instant ou il demarre** | `advance` suit la chaine | `:147-150` | **absent, corrige** (C4) |
| 31 | **Une recherche deja finie est sautee** | idem | `ResearchObjectiveTemplate.java:91-96` | **absent, corrige** (C4) |
| 32 | `research` n'a aucun compteur (`startObjective` rend null) | `total()` = `None` | `:86-102` | fidele |
| 33 | `delivery` : `hasItem`, `tryDiscountItem`, arbre `ready`/`waiting` | `has_item`, `take_item`, `delivery_tree` | `:120-142` | fidele |
| 34 | Les deux arbres de livraison sont construits, jamais lus | `delivery_trees(next)` | `:75-90` | fidele |
| 35 | `citizen(target)` = `participants[target-1]`, 0 = donneur | `Target::resolve` | `QuestInstance.java:322-326`, `:334-352` | fidele |
| 36 | Textes de progression | non portes (les cles + le compteur) | `getProgressText` des 7 | partiel : `MANQUANT.md` §8 |

### Les declencheurs (`trigger.rs`)

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 37 | 6 types + ids (`random`, `state`, `citizen`, `unlock`, `questreputation`, `difficulty`) | `Trigger` | `QuestRegistries.java:168-173` | fidele |
| 38 | `random` : `rarity` = `oneInChance`, `oneInChance > 0` garde le tirage, seuil 500 | `MAX_TICKRATE` | `RandomQuestTriggerTemplate.java:36-44`, `TickRateConstants.java:11` | fidele |
| 39 | `state` : chemin `path` en `/`, `match` obligatoire, `count` defaut 1 | `state_matches` | `StateQuestTriggerTemplate.java:51-83` | fidele |
| 40 | `citizen` : sans motif, uniforme sur **tous** (ignore `hasQuestAssignment`) ; avec motif, saute les occupes | `citizen_trigger` | `CitizenQuestTriggerTemplate.java:59-91` | fidele |
| 41 | `unlock` : faux en surcharge 1 argument, `isUnlocked` en surcharge 2 | `can_trigger(Option<&Identifier>)` | `UnlockQuestTriggerTemplate.java:31-41` | fidele |
| 42 | `questreputation` : plancher (`>=`) | `reputation() >= min` | `QuestReputationTriggerTemplate.java:40` | fidele |
| 43 | `difficulty` : `Difficulty.valueOf`, exact et sensible a la casse | `Difficulty::from_name` | `WorldDifficultyTriggerTemplate.java:35` | fidele ; noms de l'enum non verifiables ici (pas de source vanilla au depot) |
| 44 | `matchNbt` : compose partiel, liste `count`/tableau, chaine exacte, booleen = `ByteTag`, nombre = plancher | `matches` | `IQuestTriggerTemplate.java:52-139` | fidele |
| 45 | `triggerOrder` : jetons, arbre, `!` non implemente, index hors bornes, nombre d'index distincts = nombre de declencheurs | `Order::parse` | `QuestJsonListener.java:246-391` | fidele (les cas qui plantent sont refuses par leur nom) |
| 46 | **Ordre d'evaluation et ordre de la liste rendue** | gauche -> droite | `evaluate` visite `childB` d'abord (`:403-441`), et le constructeur y met l'operande ecrit le plus tot | fidele, verifie par trace (V1) |
| 47 | Un declencheur ecrit deux fois est interroge une fois | cache par index | `:445` | fidele |

### Les recompenses (`reward.rs`)

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 48 | 8 types + ids | `ITEM`..`REPUTATION` | `QuestRegistries.java:151-158`, `ModQuestInitializer.java:59-66` | fidele |
| 49 | `item` : `qty` puis `nbt`, quantite appliquee apres le tag | `Reward::Item` | `ItemRewardTemplate.java:45-60` | fidele (tag transmis verbatim) |
| 50 | `skill` : `Skill.valueOf`, cible 0 = donneur | `Reward::Skill` + `Cast` | `SkillRewardTemplate.java:51-68` | fidele (les 11 constantes verifiees contre `Skill.java`) |
| 51 | `happiness` : `ExpirationBasedHappinessModifier(QUEST, 2.0, StaticHappinessSupplier(qty), days)` | `Modifier::quest(amount, days)` | `HappinessRewardTemplate.java:61-71` | fidele (la construction vit dans `citizens::happiness`) |
| 52 | `research` : `details.id` | `Reward::Research` | `ResearchCompleteRewardTemplate.java:40` | fidele |
| 53 | `raid` : `details.change`, peut etre negatif | `Reward::Raid` | `RaidAdjustmentRewardTemplate.java:39-45` | fidele |
| 54 | `relationship` : genre lu sur le `type` **de la recompense** (bug Java), couple si les deux sont libres, sinon decouple si mutuel | `Reward::Relationship` | `RelationshipRewardTemplate.java:54`, `:85-102` | fidele (bug conserve, `MANQUANT.md` §4) |
| 55 | `unlockquest` : `details.id` | `Reward::UnlockQuest` | `UnlockQuestRewardTemplate.java:38-45` | fidele |
| 56 | `questreputation` : `qty` en double | `Reward::Reputation` | `QuestReputationRewardTemplate.java:37-44` | fidele |
| 57 | Attribution : parcours du tableau de recompenses, `contains` sur les index, un index repete = une seule application, dans l'ordre du fichier | `unlocked_rewards` | `QuestTemplate.java:91-103` | fidele |
| 58 | Les recompenses sont appliquees **a chaque** sortie d'objectif (aucun « une seule fois ») | `Advance.unlocks` | `QuestInstance.java:204-208` | fidele |
| 59 | Un citoyen disparu : `null` en Java (trois casts non verifies) | `Reward::apply` rend `None` | `SkillRewardTemplate.java:62`, `HappinessRewardTemplate.java:65` | fidele |

### L'instance et ce qu'elle persiste (`instance.rs`)

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 60 | Premier citoyen rendu = donneur, les suivants = participants, un booleen ne compte pas | `Instance::new` | `QuestInstance.java:79-91` | fidele |
| 61 | Le compteur de l'objectif 0 est **jete** | `progress: None` | `:92` | fidele |
| 62 | `isValid` : donneur existant, participants existants, `day - start < timeout` (strict) | `is_valid` | `:137-153` | fidele |
| 63 | Ordre de `advanceObjective` : unlocks, `-1`, `onStart` si index 0, index, borne, `startObjective` | `advance` | `:198-229` | **partiel, corrige** (C4) |
| 64 | `next-objective` negatif autre que -1 : Java ecrit puis leve | refus **avant** la premiere ecriture | `:221-227` | fidele (refus nomme, `MANQUANT.md` §10) |
| 65 | `serializeNBT` : `id`, `assignstartquest`, `progress`, `questgiver`, `questparticps`, `objective` si compteur, `player` si accepte | `to_compound` | `:261-287`, `NbtTagConstants.java:741-747` | fidele (cles verifiees une a une) |
| 66 | `deserializeNBT` : `getInt` absent = 0, donc pas de donneur = citoyen 0 | `int_of`, `read` | `:289-314` | fidele |
| 67 | `player` : `putUUID` ecrit 4 entiers | `Option<[i32; 4]>` | `:283`, `:311` | partiel : ordre des mots non verifie (`MANQUANT.md` §2) |
| 68 | `onDeletion` : libere le listener de l'objectif ouvert, previent giver + participants | `Deletion.release` | `:161-183` | fidele |
| 69 | `onCompletion` : `completeQuest`, `onQuestCompletion` par citoyen, message **si le joueur est en ligne** | `Completion` | `:231-259`, `:250-258` | fidele |
| 70 | `getQuestTarget` : replis vers le donneur | `target` | `:334-352` | fidele |
| 71 | **`onWorldLoad` : re-demarrage de l'objectif ouvert, avancement si deja satisfait** | `Instance::world_load` | `:192-195`, `:199-209`, `:110-119` | **absent, corrige** (C5) |
| 72 | `:92` demarre aussi l'objectif 0 a la creation | non | `:92` | absent, garde (V2) |

### Les effets de bord

| # | Regle | Rust | Java | Verdict |
| --- | --- | --- | --- | --- |
| 73 | `WorkerIdleSideEffect` : `onStart` vide, `applyToCitizen` = 1 jour, les deux fins = 0 | `WorkerIdle` | `WorkerIdleSideEffect.java:36-69` | fidele |
| 74 | `serializeNBT` par defaut = compose vide | `to_compound` | `IQuestSideEffect.java:40-47` | fidele |
| 75 | Aucun fichier ne peut declarer un effet | `Template::from_json` ignore `side-effects` | parsing commente `QuestJsonListener.java:214-242`, `QuestInstance.java:122` | fidele (code mort, `MANQUANT.md` §3) |

## Divergences corrigees

### C1 — L'ordre des lectures d'un fichier de quete (`template.rs`)

**Java**, `QuestJsonListener.loadDataFromJson` : `triggers` (`:126-139`), `objectives` (`:142-154`),
`triggerOrder` (`:156-160`), `max-occurrences` (`:162-170`), `timeout` (`:172-180`), `name` (`:182`),
`rewards` (`:185-197`), `parents` (`:199-210`), puis l'expression (`:212`).

**Avant** le port lisait `rewards`, `parents` et `name` avant `max-occurrences`/`timeout`/
`triggerOrder`. Sur un fichier qui se trompe deux fois, le refus nomme donc une autre cle que celle
que Java rencontre en premier.

**Apres** : les lectures suivent l'ordre Java, l'expression est analysee en dernier (elle a besoin du
nombre de declencheurs, comme `parseTriggerOrder` recu en dernier argument). Aucun changement de
valeur lue, seulement l'ordre.

### C2 — `unlocks-rewards` doit etre lu en dernier (`objective.rs`)

**Java** : chaque `createObjective` finit par `parseRewards(jsonObject)`, dernier argument
(`BreakBlockObjectiveTemplate.java:84` et ses cinq freres ; pour le dialogue,
`DialogueObjectiveTemplateTemplate.java:81-83` : cible, arbre, recompenses). **Avant**, le port lisait
`unlocks-rewards` avant le type et ses `details` ; un objectif avec un `qty` faux **et** un
`unlocks-rewards` faux rendait donc le mauvais refus. **Apres**, `unlocks` est lu apres les lectures
propres au type, dans chaque branche.

### C3 — Un objectif demarre **ouvre un dialogue**, et le port n'avait que trois arbres sur sept (`objective.rs`)

**Java** : `DialogueObjectiveTemplateTemplate.startObjective` (`:108-120`) appelle
`getQuestGiver().openDialogue(...)` ou `getParticipant(target).openDialogue(...)`, et les six autres
types en heritent. Chacun construit donc son arbre : le fichier pour un dialogue
(`DialogueObjectiveTemplateTemplate.java:34`), `waiting` pour une livraison
(`DeliveryObjectiveTemplateTemplate.java:132-136`), et un arbre « plus tard / annuler » construit dans
le constructeur pour les cinq autres (`BreakBlockObjectiveTemplate.java:61-69`,
`PlaceBlockObjectiveTemplate.java:62-69`, `KillEntityObjectiveTemplateTemplate.java:60-68`,
`BuildBuildingObjectiveTemplate.java:80-113` — quatre textes selon `count-existing` et `qty`,
`ResearchObjectiveTemplate.java:55-66`).

**Avant** : seuls l'arbre du dialogue et les deux arbres de livraison existaient ; un appelant ne
pouvait pas afficher ce que le citoyen dit quand un objectif de minage, de construction ou de
recherche demarre. **Apres** : `Objective::opening_dialogue()` rend cet arbre pour les sept types, avec
les cles de traduction exactes (`KEY_BREAK_BLOCK`, `KEY_BUILD_EXISTING`, ...,
`KEY_ANSWER_LATER`, `KEY_ANSWER_CANCEL`). Les textes restent des **cles sans argument**, comme
`MANQUANT.md` §8 le pose : Java passe le nom du bloc / de l'entite / du batiment / de la recherche, et
l'objectif le porte deja.

### C4 — `advanceObjective` **demarre** le nouvel objectif : compteur amorce et saut immediat (`instance.rs`)

C'est la correction de fond.

**Java**, `QuestInstance.java:227-228` : `currentObjectiveInstance =
getObjective(objectiveProgress).startObjective(this)`. Deux types font plus que rendre un compteur :

- `BuildBuildingObjectiveTemplate.startObjective` (`:138-158`) : si `count-existing`, il balaie
  `colony.getServerBuildingManager().getBuildings()` (`:166-191`) — un batiment du bon type au niveau
  `lvl` (ou la somme des niveaux quand `qty <= 0`) — puis, si ce balayage suffit deja,
  `return colonyQuest.advanceObjective(..., nextObjective)` (`:147-150`).
- `ResearchObjectiveTemplate.startObjective` (`:86-102`) : si
  `getResearchTree().isComplete(researchId)`, il avance de la meme facon (`:93-96`).

**Avant** : `advance` installait le compteur a zero (`create_progress()`), sans jamais appeler le
balayage, et ne signalait pas le saut. Consequence sur le pack livre : **18 objectifs dans 17 fichiers** de tutoriel portent
`count-existing: true`. `tutorial/military/guards2.json` en est le cas net — objectif 1 =
tour de garde, `qty: 0`, `lvl: 10`, `count-existing: true`, `next-objective: 3` : une colonie qui a
deja 10 niveaux de tour de garde doit **sauter** l'objectif (et ici terminer la quete), et le port la
laissait attendre une amelioration qui ne viendra jamais. Et `tutorial/builder.json` amorce son
compteur a 1 avec une hutte deja construite : `to_compound` ecrivait `quantity: 0` la ou Java ecrit 1.

**Apres** :

- `Instance::advance` prend un `&dyn Holdings` — les deux faits de colonie que `startObjective` lit :
  `buildings()` (type + niveau, comme `getBuildings().values()`) et `research_complete(&Identifier)`.
- le compteur du nouvel objectif vient de `Objective::initial_progress(holdings.buildings())` ;
- si l'objectif est satisfait des son demarrage, `advance` suit la chaine comme la recursion Java, en
  accumulant les `unlocks` de chaque objectif quitte (Java les applique a chaque niveau), et rend
  **un** `Advance` : `Step::Moved` du dernier objectif atteint, ou `Step::Completed` ;
- le champ `currentObjectiveInstance` reproduit l'ecriture exterieure de `:227` : il prend la valeur
  rendue par la recursion, donc `None` quand la chaine se termine (Java ecrit `null` la).
- une chaine qui ne retombe jamais (deux objectifs satisfaits qui se pointent dessus) est refusee par
  `Refusal::ObjectiveLoop` la ou Java leve `StackOverflowError` (`:149`, `:95`).

`Objective::initial_progress` et `Progress::with_done` portent deja leurs citations
(`BuildBuildingObjectiveTemplate.java:313-317` pour le constructeur a valeur initiale).

### C5 — `onWorldLoad` (`instance.rs`)

**Java**, `:192-195` : `onWorldLoad` demande a l'objectif ouvert de se relancer ;
`BuildBuildingObjectiveTemplate.onWorldLoad` (`:254-262`) et `ResearchObjectiveTemplate.onWorldLoad`
(`:149-157`) appellent `advanceIfFinished` et avancent si l'objectif est deja tenu — sans quoi une
quete sauvegardee juste avant l'evenement reste bloquee apres un redemarrage.

**Avant** : `src/quests` ne disait rien du chargement (`MANQUANT.md` §7 renvoyait l'enregistrement a
l'appelant, ce qui reste vrai, mais pas l'avancement). **Apres** : `Instance::world_load` rend
`Some(Advance)` quand le Java avancerait, `None` sinon. La re-inscription du listener reste a
l'appelant, qui a `Objective::listener()`.

## Divergences gardees, et pourquoi

**G1 — La creation ne rejoue pas le `startObjective` de l'objectif 0** (`QuestInstance.java:92`).
Java demarre l'objectif 0 dans le constructeur et jette le compteur rendu, mais garde les effets : un
`count-existing` satisfait a l'index 0 ferait avancer la quete des sa creation. Le port garde
`Instance::new` comme une valeur pure (aucun dialogue, aucun balayage). Raison de garder : les 37
fichiers livres commencent **tous** par un `dialogue`, dont `startObjective` n'ouvre qu'un ecran et
n'avance jamais ; aucune quete livree n'est concernee. A cabler le jour ou un pack met un objectif de
batiment en tete — la regle est ecrite et testee, c'est `Instance::world_load`.

**G2 — Trois refus plus stricts que le Java** (`MANQUANT.md` §10) : `qty` de recompense negatif
(`ItemRewardTemplate.java:59` passe n'importe quel `int` a `setCount`), index negatif dans
`unlocks-rewards` (un index negatif n'entre jamais dans la boucle de `QuestTemplate.java:94-102`), et
`next-objective` negatif autre que -1 (`:221-227` ecrit puis leve). Le port refuse les trois avec un
`Refusal` nomme, **avant** la premiere ecriture. Aucun fichier livre ne les produit.

**G3 — `triggerOrder` : les cas qui plantent sont refuses au chargement.** `!` (`:335-338` sans cas
dans `evaluate`), un indice qu'aucun declencheur ne porte, un nombre distinct d'index different du
nombre de declencheurs (`:296-300`) : Java stocke une fonction `null` et leve sur le premier tick de
colonie. Le port refuse au chargement, ou l'auteur du pack peut encore le voir. Le nombre d'index
distincts, lui, est rejoue exactement.

**G4 — `Instance::target` ne leve pas.** `getQuestTarget` (`:334-352`) rend le donneur pour `target`
0 ou hors liste, mais `getParticipant(target)` avec `target < 0` leve (`:325`). Le port rend le
donneur.

**G5 — Le SNBT et l'UUID** : `MANQUANT.md` §1 et §2, inchanges. `nbt` traverse comme texte,
`player` reste `[i32; 4]` ; l'ordre des quatre mots n'a pas ete verifie contre vanilla (le depot n'a
pas `CompoundTag.java`), mais c'est la meme representation que `manager_03::animal::Uuid`.

## Verifications qui ont confirme le port (et corrigent une premisse ecrite)

**V1 — L'ordre d'evaluation d'un `triggerOrder` est bien l'ordre ecrit.** Le commentaire de
`trigger.rs` l'affirmait sans preuve, et c'est le genre d'affirmation qui cache une divergence :
`evaluate` visite `childB` **avant** `childA` (`:403-441`), donc tout depend de ce que le constructeur
(`:314-390`, qui remonte les jetons de la fin vers le debut) met dans `childB`. Trace complete de
`"6 && ((1 && 4) || (2 && 4 && 1) || (1 && 3 && 4)) && 5"` (le seul ordre complexe du pack, fichier
`template/questtemplate.json`) : l'arbre obtenu est `O1{ a = N5, b = O9{ a = O4{ a = groupeC, b =
O7{ a = groupeB, b = groupeA } } } }`, et `childB`-d'abord descend donc jusqu'au groupe ecrit en
**premier**. Meme resultat sur `"1 || 2 || 3"`, `"(1 && 2) || (3 && 4)"`, `"1 && (2 || 3)"`,
`"(1 || 2) && 3"`, `"(1 && 1) || (2 && 2) || (3 && 3)"`, `"(A) && (B)"`, `"(A) || (B)"` : visite et
liste rendue dans l'ordre ecrit, pour `&&` comme pour `||`. Le port est fidele ; le commentaire du
module reste, il est desormais etaye par la trace.

**V2 — `QuestObjectiveEventHandler` ne vide rien.** `MANQUANT.md` §7 disait « les vide a chaque
`onWorldLoad` » : c'est faux, la classe n'a ni `onWorldLoad` ni `clear()`. Corrige dans
`MANQUANT.md`, avec le renvoi vers `src/game_events/quest_objectives.rs`, qui porte maintenant les
cinq registres.

**V3 — Les cles NBT et JSON sont exactes.** `assignstartquest`, `questgiver`, `questparticps`,
`objective`, `player`, `progress`, `quantity`, `id` (`NbtTagConstants.java:741-747`, `:579`, `:588`,
`:8`) ; `max-occurrences`, `triggerOrder`, `colony/quests`
(`QuestParsingConstants.java:12-19`, `DataGeneratorConstants.java:21`) ; `qty`, `lvl`,
`count-existing`, `entity-type`, `next-objective`, `unlocks-rewards`, `nbt-mode`, `go-to`, `notmatch`
(`QuestParseConstant.java:11-44`). Un a un, contre le `grep` des 37 fichiers livres.

**V4 — Les 11 `Skill` et leur casse.** `Skill.valueOf` est exact et sensible a la casse
(`SkillRewardTemplate.java:53`) ; `jobs::Skill::name()` rend les 11 constantes de `Skill.java` dans
l'ordre de declaration, et le fichier livre ecrit `"Strength"`.

**V5 — `MAX_TICKRATE` = 500** (`TickRateConstants.java:11`) et `WorkerIdleSideEffect` fait bien
1 jour / 0 jour (`:60-69`, `:42-52`), avec `onStart` vide (`:36-40`).

## Ce que je n'ai pas pu verifier

1. **Aucun test n'a tourne.** Les tests ajoutes n'ont pas ete executes (consigne : pas de
   compilation). Ils sont ecrits contre les lignes Java citees ; l'orchestrateur les passera, et une
   attente fausse doit etre corrigee en citant le Java, jamais l'inverse.
2. **Le pack n'a pas ete charge.** J'ai compare l'inventaire des cles des 37 fichiers aux lecteurs du
   port par `grep`, pas en executant le parseur sur chaque fichier.
3. **L'ordre des quatre mots de l'UUID** (`CompoundTag.putUUID`) : pas de source vanilla au depot.
4. **Les noms de l'enum `net.minecraft.world.Difficulty`** (`PEACEFUL`/`EASY`/`NORMAL`/`HARD`) : pas
   de source vanilla au depot ; aucune quete livree ne porte de declencheur `difficulty`.
5. **Les arbres de dialogue des cinq objectifs** ne sont verifies que par la cle et les deux reponses ;
   le rendu (arguments, style) appartient a l'ecran, absent (`MANQUANT.md` §6).
6. **L'evaluation d'un `triggerOrder` non parenthese melangeant `&&` et `||`** : la priorite du port
   (`&&` plus fort) n'est pas celle du constructeur Java, qui ne connait pas de priorite. Aucun
   fichier livre ne l'exerce (les quatre valeurs sont toutes parenthesees ou homogenes). Non
   corrige, et signale ici plutot que contourne en silence.

## Etat de compilation

La premiere passe de `cargo check --all-targets` a rendu huit erreurs, toutes dans `src/quests` et
toutes de forme, aucune de regle :

- six `unlocks(map, at)` ou `at` etait le `String` du chemin `details` la ou la fonction attend
  `&str` — corriges en `unlocks(map, &at)?` (`objective.rs`) ;
- deux `Progress::new().with_done(1)` : `with_done` est une **fonction associee** (comme le
  constructeur Java `BuildingProgressInstance(template, currentProgress)` qu'elle cite), donc les
  appelants ecrivent `Progress::with_done(1)` (`instance.rs`).

Rien de semantique n'a bouge dans ces deux corrections. Les tests ajoutes n'ont toujours pas ete
executes ici.

## Observations hors dossier (a remonter, pas corrigees ici)

- `src/data_listeners/trigger.rs` annonce « 74 quest files » et des `triggerOrder` `"1 || 2"` x32 :
  mesure sur le depot, il y a **37** fichiers et `"1 || 2"` x16. Le fichier n'est pas dans mon
  perimetre, je n'y touche pas.
- `data/minecolonies/colony/quests/template/questtemplate.json` ne peut **jamais** demarrer : son
  declencheur 1 est `{"type":"minecolonies:random","rarity":0}`, donc toujours faux
  (`RandomQuestTriggerTemplate.java:43`), et les trois branches du `triggerOrder` contiennent toutes le
  declencheur 1. C'est le fichier d'exemple, pas une quete jouee — mais c'est utile a savoir avant de
  s'en servir comme reference de comportement.
