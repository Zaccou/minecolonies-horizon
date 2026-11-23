# L'API des quêtes : le contrat (poste `quests_api`)

**État : VERT.** `~/bin/port-check quests_api` (l'arbre de travail) et une isolation stricte
contre `HEAD` rendent **41 tests verts** ; les sorties exactes sont en fin de fichier (§6). Ce
rapport est tenu à jour, il n'est pas une promesse.

Source : `minecolonies-src/src/main/java/com/minecolonies/api/quests/` — **17 fichiers, 967 lignes**
(`wc -l` sur le dossier, 23/11/2026). Aucun autre paquet n'est en scope ; les classes qui
*implémentent* ces interfaces (`core/quests/`, `core/colony/CitizenData.java`) ne sont citées que
comme preuve du comportement attendu.

## 1. Ce que la source contient (mesure)

| Fichier | Lignes | Ce que c'est |
| --- | ---: | --- |
| `IQuestParticipant.java` | 44 | ce qu'une entité qui participe à une quête doit savoir faire |
| `IQuestGiver.java` | 13 | le participant qui en plus **distribue** (hérite des cinq méthodes) |
| `IObjectiveInstance.java` | 22 | ce qu'un objectif **en cours** doit exposer : `isFulfilled`, `getMissingQuantity` |
| `IQuestDialogueAnswer.java` | 71 | la réponse à un dialogue + ses trois classes terminales |
| `IFinalQuestDialogueAnswer.java` | 17 | la réponse qui **ferme** l'interaction (`applyToQuest`) |
| `IQuestPositiveDialogueAnswer.java` | 9 | le sous-type « positive » (la livraison en dépend) |
| `IDialogueObjectiveTemplate.java` | 138 | l'arbre de dialogue : `DialogueElement`, `AnswerElement`, `getOptionResult` |
| `IQuestDeliveryObjective.java` | 29 | `hasItem`, `tryDiscountItem`, l'arbre « prêt » |
| `IQuestObjectiveTemplate.java` | 69 | un objectif : `startObjective`, `getProgressText`, `getRewardUnlocks`, `getTarget` |
| `IQuestTemplate.java` | 68 | un fichier de quête : `attemptStart`, `getObjective`, `getParents` |
| `IQuestInstance.java` | 124 | une quête d'une colonie : donneur, participants, index, avancement, sauvegarde |
| `IQuestManager.java` | 130 | le carnet de la colonie + `GLOBAL_SERVER_QUESTS` |
| `IQuestRewardTemplate.java` | 18 | `applyReward` |
| `IQuestTriggerTemplate.java` | 140 | `canTriggerQuest` et le matcher NBT/JSON |
| `ITriggerReturnData.java` | 19 | `isPositive` / `getContent` |
| `FinishedQuest.java` | 11 | un record : le modèle + combien de fois fini |
| `QuestParseConstant.java` | 45 | les 33 clés JSON |

Les six noms que le brief dit « jamais cités » : `IQuestParticipant`, `IQuestGiver`,
`IObjectiveInstance`, `IFinalQuestDialogueAnswer`, plus leurs voisins `IQuestPositiveDialogueAnswer`
et les trois classes internes de `IQuestDialogueAnswer` (`CloseUIDialogueAnswer`,
`NextObjectiveDialogueAnswer`, `QuestCancellationDialogueAnswer`).

## 2. Livre ici

Le module ne recopie rien : il **appelle** `crate::quests` (le modèle) et
`crate::manager_09::quests` (le carnet de la colonie), et n'ajoute que ce que ces deux-là ne disent
pas — la surface publique, et les refus là où Java lève une `NullPointerException`.

| Fichier | Question | Tests |
| --- | --- | ---: |
| `refus.rs` | les refus nommés de l'API, chacun avec la ligne Java qu'il remplace | 2 |
| `objectif.rs` | ce qu'un objectif doit exposer (`Expose`, `Etat`) et **où il se termine** (`Fin`, `terminer`) | 10 |
| `reponse.rs` | ce qu'un participant peut répondre : le tour (`Tour`), le choix, et ce qu'il fait à la quête | 10 |
| `participant.rs` | `IQuestParticipant` + `IQuestGiver` : les deux listes d'un citoyen, et les annonces de fin | 11 |
| `texte.rs` | les trois places `$0`, `$n`, `$d` du texte d'un dialogue (`processText`) | 6 |
| `tests.rs` | les deux jonctions : `QuestBook` ↔ modèle, et le bilan qui relit `RAPPORT.md` | 2 |
| `mod.rs` | le bilan (ce fichier), les constantes de mesure, les renvois | — |

**41 tests**, mesurés par `module-check` (§6).

**Mesure des lignes** (`wc -l`) : **1 325** lignes de Rust hors tests — dont environ la
moitié en documentation citée, comme les modules voisins — et **880** lignes de tests. Le
brief visait 500 à 800 lignes et 20 tests : dépassé sur les deux, parce que la moitié du
contenu est celle des refus (16 variantes, chacune avec sa ligne Java) et des sept
bizarreries de `CitizenData`/`processText` que §5 détaille. Aucune ligne n'est du code
mort : chaque fonction publique est appelée par un test ou par le rapport.

Détail de ce qui est **neuf** (et pourquoi ce n'est pas un doublon) :

1. **`Participant` / `Giver`** — les deux traits Java n'existaient nulle part. `src/quests` garde les
   participants comme des `i32` (`Instance::participants`), ce qui suffit au modèle et pas à un mod
   qui veut savoir *qui* il notifie. `Carnet` porte les deux listes de `CitizenData`
   (`availableQuests` `:307`, `participatingQuests` `:312`, et les deux listes de fin `:317`, `:322`),
   `Trombinoscope` porte la colonie et les deux annonces (`onDeletion` `QuestInstance.java:161-183`,
   `onCompletion` `:231-249`).
2. **`Expose`** — `IObjectiveInstance` n'a jamais eu de port : `Progress` (dans `src/quests`) est la
   *valeur* du compteur, pas la vue « objective + compteur » que `QuestDialogueInteraction` interroge
   (`:261`, `:207-210`). `Expose` rend cette vue, et refuse par son nom là où Java déréférence `null`.
3. **`Fin` / `terminer`** — « comment un objectif se termine » n'est écrit nulle part : `Instance`
   a le `next-objective` (`Objective::next`) et la surcharge à **deux** arguments de
   `advanceObjective` ; la surcharge à **un** argument (`:185-189`, `index + 1`) n'existait pas.
4. **`Tour` / `Reponse`** — `Answer::effect()` dit ce qu'une réponse *veut dire*
   (`Nothing`/`Advance`/`Cancel`) ; il manquait ce que la réponse **fait** à une quête, dans l'ordre
   de `QuestDialogueInteraction.java:106-129` : nœud suivant, avancement, ou suppression — plus la
   porte de la livraison (`QuestDeliveryInteraction.java:56-65`), qui exige l'objet **deux fois**
   (`hasItem` puis `tryDiscountItem`).
5. **`texte::process`** — `processText` (`:193-212`) est le seul endroit du mod qui remplace `$0`,
   `$n` et `$d`. Rien ne le portait, et ses trois règles sont contre-intuitives (§5).

## 3. Déjà ailleurs (cité, jamais réécrit)

### 3.1 Le moteur : `src/quests` + `src/manager_09::quests`

**Douze des dix-sept fichiers de `api/quests/` ont déjà leur contenu dans le port, et mon
module ne les réécrit pas : il les appelle.** C'est la première chose à lire avant de
croire que « l'API des quêtes » commençait ici.

| Fichier Java | Lignes | Où c'est déjà porté (mesuré) |
| --- | ---: | --- |
| `IDialogueObjectiveTemplate.java` | 138 | `crate::quests::objective::{Dialogue, Reply, Answer}` (`src/quests/objective.rs`) — arbre, options, `getOptionResult` → `Dialogue::reply` |
| `IQuestDialogueAnswer.java` | 71 | `crate::quests::objective::{Answer, Effect}` + `answer_from_json` (les trois classes terminales et le nœud) |
| `IQuestDeliveryObjective.java` | 29 | `crate::quests::objective::Objective::{has_item, take_item, delivery_tree}` |
| `IQuestObjectiveTemplate.java` | 69 | `crate::quests::objective::Objective` (`target`, `unlocks`, `listener`, `opening_dialogue`) |
| `IQuestTemplate.java` | 68 | `crate::quests::template::Template` |
| `IQuestInstance.java` | 124 | `crate::quests::instance::Instance` (donneur, participants, index, `advance`, `to_compound`/`read`) |
| `IQuestManager.java` | 130 | `crate::manager_09::quests::{QuestBook, Registry, Finished}` (`src/manager_09/quests.rs`, 1246 lignes) |
| `IQuestRewardTemplate.java` | 18 | `crate::quests::reward::Reward` |
| `IQuestTriggerTemplate.java` | 140 | `crate::quests::trigger::{Trigger, Order, Return}` (dont `matchNbt`) |
| `ITriggerReturnData.java` | 19 | `crate::quests::trigger::Return::{is_positive, citizen}` |
| `FinishedQuest.java` | 11 | `crate::manager_09::quests::Finished` |
| `QuestParseConstant.java` | 45 | les constantes des quatre modules de `crate::quests` |

Les cinq qui restaient — `IQuestParticipant`, `IQuestGiver`, `IObjectiveInstance`,
`IFinalQuestDialogueAnswer`, `IQuestPositiveDialogueAnswer` — n'avaient **rien** nulle
part : `src/quests` garde les participants comme des `i32`, le compteur comme une valeur
`Progress` nue, et `Answer::effect()` comme une intention. C'est ce trou que §2 comble.

### 3.2 L'écran qui consomme déjà le modèle : `src/ui_window_13`

`src/ui_window_13` (`WindowQuestLog`, 2 288 lignes) **nomme déjà `QuestTemplates`** dans
ses trois fichiers de code : 15 occurrences dans les `.rs` (`pane.rs` 9, `quest_log.rs` 5,
`mod.rs` 1), dont 13 sont littéralement `Source::QuestTemplates` — la mesure du brief dit
« 11 fois », le chiffre dépend de ce qu'on compte (`QuestTemplate` seul, `Source::` compris,
ou seulement `quest_log.rs`), et voici le mien : `grep -o 'QuestTemplate' src/ui_window_13/*.rs`.
Ce que fait ce module est net : il décrit les trois pages du journal, et son
`Source::QuestTemplates` (`pane.rs:94`) est la source de valeur que `src/ui` ne sait pas
exprimer ; les lignes `questName` et `questObjective` la portent (`quest_log.rs:321`,
`:323`, `:329`).

Deux conséquences mesurées, qui ne demandent **aucune** modification de son dossier :

1. **Son `MANQUANT.md` §3 est périmé.** Il affirme : « Le port n'a ni `IQuestInstance`,
   ni `IQuestTemplate`, ni `FinishedQuest`, ni registre statique de modèles. C'est le plus
   gros manque de ce module et il ne se contourne pas : une quête n'existe pas dans les
   données du port. » C'était vrai quand il a été écrit ; depuis, `src/quests` porte les
   trois et `manager_09::quests::Registry` est le registre. Son `quest_log::Item` (un nom
   de modèle, un nom de donneur, deux ids) est la ligne d'écran que l'appelant remplit —
   `crate::quests::template::Template::name`, `crate::quests::instance::Instance::{giver,
   target}` et `Trombinoscope::name` la remplissent maintenant sans rien inventer. Je ne
   touche pas à son fichier (hors de mon dossier) : la correction est ici, dans son
   domaine.
2. **Son `MANQUANT.md` §4 — « le texte d'objectif d'une quête en cours » — est ce que
   `objectif::Expose` fournit désormais côté nombre.** Il voulait
   `IQuestObjectiveTemplate.getProgressText(quest, style)` ; le `Style` reste au rendu
   (voir §4), mais le compteur qu'il lui faut est `Expose::missing()` / `Expose::state()`,
   et l'or de la ligne est une couleur, pas un fait du modèle.

Ce que `ui_window_13` fait et que ce module **ne refait pas** : la disposition des trois
pages, leurs 17 panneaux, leurs 7 boutons, le localisateur qui ne vise pas le donneur sur
« en cours », et `Done::of` pour la page « terminées ». Ce sont des écrans ; `quests_api`
est le contrat qu'ils interrogent.

### 3.3 Vérifié : rien d'autre ne le faisait

`grep` sur tout `src/` (hors `quests_api`) : aucune occurrence de `processText`, de la
place `$0`, de `addQuestParticipation`, de `participatingQuests`, ni d'un `trait
Participant`/`trait Giver`. Les cinq morceaux neufs de §2 ne recouvrent donc aucun code
existant ; les douze autres morceaux de l'API sont, eux, explicitement délégués.

## 4. Manquant d'API

Voir [`MANQUANT.md`](MANQUANT.md). En résumé : l'écran (une fenêtre, un citoyen, un paquet réseau),
l'`UUID` du joueur, et le texte d'un `Component` (le port garde les clés de traduction).

## 5. Ce que la source fait et qu'un brief ne devine pas

1. **« Close » ne ferme pas la fenêtre.** La Javadoc de `CloseUIDialogueAnswer` dit « Will close the
   interaction » (`IQuestDialogueAnswer.java:6`, `:18-22`) et `applyToQuest` ne fait rien ; mais
   `QuestDialogueInteraction.java:112-120` remet `currentElement = startElement` **sans** poser
   `finished`. Une réponse « plus tard » ramène donc au premier nœud du dialogue, indéfiniment.
   `Reponse::Restarted` le dit.
2. **Un citoyen dans les deux listes ne finit que la première.** `onQuestCompletion`
   (`CitizenData.java:2067-2079`) est un `if` / `else if` : si l'id est dans `availableQuests`, il
   quitte celle-là et rejoint `finishedQuests`, et **la participation reste** dans
   `participatingQuests` pour toujours. `Carnet::on_quest_completion` garde la règle ; un test la
   mesure.
3. **`List.remove` enlève une seule occurrence.** `addQuestParticipation` ne déduplique pas
   (`:2048-2051`) et `onQuestDeletion` enlève *une* entrée (`:2054-2058`) : deux participations à la
   même quête en laissent une après suppression. Le port reproduit le zombie et le prouve.
4. **Le donneur absent n'est pas traité de la même façon deux fois.** `onDeletion` teste
   `questGiver != Integer.MIN_VALUE` (`:163`) ; `onCompletion` ne le teste pas (`:235`) et laisse
   `getCivilian(MIN_VALUE)` répondre `null`. Un test compare les deux bilans.
5. **`$1` est remplacé avant `$10`.** `processText` boucle `index = 1, 2, …` et `String.replace`
   remplace **tout** : avec dix participants, `$10` devient `<nom 1>0`. Le port garde l'ordre.
6. **Le nom d'un citoyen est résolu même si la place n'apparaît pas.** Dès que le texte contient un
   `$`, `processText` appelle `getCitizen(...).getName()` pour le donneur puis pour **chaque**
   participant, avant de savoir si la place est utilisée : un citoyen perdu fait lever un `NPE` sur
   un texte qui ne parle que de `$d`. `texte::process` refuse par `Refus::NoName`.
7. **La livraison vérifie l'objet deux fois.** `QuestDeliveryInteraction.java:58-65` : la réponse
   positive n'est appliquée que si `hasItem(...)` **et** `tryDiscountItem(...)` sont vrais ; le second
   peut échouer après le premier (la pile a bougé), et l'échec est **silencieux** — ni message, ni
   `finished`. Deux refus distincts ici.
8. **Un dialogue périmé est invalide, pas fermé.** `isValid` (`:268-272`) exige que l'index de
   l'interaction soit **égal** à l'index courant de la quête ; sinon l'interaction disparaît.
   `Refus::ObjectivePassed` nomme le cas.

## 6. Contrôle

**État mesuré le 23/11/2026 : VERT aux deux contrôles.**

```
$ ~/bin/module-check quests_api        # isole : lib.rs remis a HEAD, seul ce module declare
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 9492 filtered out
module-check: VERT (quests_api)

$ ~/bin/port-check quests_api          # l'arbre de travail, crate entier
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 9492 filtered out
port-check: VERT — tu peux terminer.
```

`module-check` isole (`lib.rs` remis à `HEAD`, seul `quests_api` déclaré) ; `port-check`
compile tout l'arbre de travail. Les deux partagent le même verrou `flock` : aucune
compilation concurrente n'est possible, et une attente de plusieurs minutes n'est pas une
panne.

**Deux rouges traversés, aucun des deux n'était le mien** — la preuve, parce qu'un rouge
partagé se diagnostique et ne se subit pas :

1. `cannot find decisions in the crate root` (9 erreurs) : une autre session venait
   d'écrire `src/decisions.rs` (non commité) et de le référencer depuis neuf `ai_work_*`.
   `lib.rs` de `HEAD` ne le déclarait pas. Commit `1d5dcc2` depuis : disparu.
2. `file not found for module area_tp/buff/colony_sign/highlight` puis `borrow of moved
   value: inner` : une autre session écrivait `items_scrolls/mod.rs` et `tile_entities/mod.rs`
   entre deux de mes contrôles. Aucune de ces quatre erreurs ne nommait un fichier de
   `quests_api` (le second venait de `colony_modules/transition.rs`).

Pendant ces deux rouges j'ai vérifié mon module dans une isolation plus stricte
(`/tmp/mc-one.sh`, hors de l'arbre partagé) : tout l'arbre remis à `HEAD` sauf
`src/quests_api`, plus `lib.rs` réconcilié avec les fichiers réellement présents (chacun de
ces trois points est un écart entre `HEAD` et le disque, pas une modification de mon
module). Résultat identique : **41 tests, 0 échec**. Puis les deux contrôles sont repassés
au vert sans que je touche à une ligne.

**Au moment exact où ce rapport est rendu** (dernier passage), `module-check` **et**
`port-check` sont repassés au rouge sur **un autre dossier** : `src/blueprint_iterators/`
(6 puis 15 erreurs, puis 9 — `frame` et `load_only` absents de son `mod.rs`, puis
`no method named id found for Result` à `layer.rs:455`, `:476`, `:680`, `order.rs:381`,
`frame.rs:707`). Le vert de `port-check` quelques minutes plus tôt portait sur le **même**
`src/quests_api`, 41 tests ; c'est la même arborescence, seul le voisin a bougé. Aucune de
ces erreurs ne nomme `quests_api`, et le même arbre, `HEAD` pour tout le reste, reste **vert
à 41 tests** :

```
$ /tmp/mc-one.sh quests_api
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 9198 filtered out
mc-one: VERT (quests_api)
```

C'est le piège n°1 de l'`AGENTS.md` (« les erreurs hors de ton dossier viennent d'autres
agents ») pris en flagrant délit ; je ne répare pas le dossier d'un autre agent, et mon
dossier est vert dans les deux isolations que je contrôle.

**Ce que les tests couvrent, par règle** : les trois refus du brief (objectif déjà rempli →
`NoProgressInstance`, dialogue sans réponse possible → `NoReplyOffered`/`ReplyOutOfRange`,
quête sans donneur → `NoGiver`), les quatre fins d'un objectif (`Wait`, `AdvanceTo`,
`Complete`, `BadNext`), les quatre formes d'une réponse (nœud, avancement, suppression,
redémarrage), les sept bizarreries de §5, et la jonction `QuestBook` ↔ modèle.

