# Le registre des interactions de colon : qui répond, et à qui

Périmètre : `src/interaction_registry/` seul (`mod.rs`, `data.rs`, `validators.rs`,
`dispatch.rs` + ces deux fichiers). **Aucune compilation lancée**, aucun commit, rien
touché hors du dossier. `lib.rs:174` déclarait déjà `pub mod interaction_registry;`.

Mesure du code écrit : **675 lignes de code de production** (dans la fourchette
demandée), **607 lignes de tests** (33, dont un par refus nommé et trois de
nettoyage) et 460 lignes de documentation citée — 1 978 au total sur les quatre
fichiers. Le dépassement du total vient des 33 tests et de la table des 54
enregistrements, une ligne par enregistrement avec sa source.

## 1. La mesure de départ, corrigée

La mission dit « 0 occurrence du registre dans `src/` ». C'est vrai du paquet
`registry/` (les 66 lignes), faux du domaine : **quatre ports partiels existaient
déjà** et je ne les ai pas refaits.

| Déjà là | Fichier | Ce qu'il porte |
| --- | --- | --- |
| les sept types, le chemin nu, `simplenotification` | `src/manager_03/interaction.rs` (519 l.) | `createFrom` comme lecteur : `Kind`, `KindRefusal`, `StateLost`, `NoProducer` |
| les sept entrées, `DuplicateType`, `create_from` | `src/colony_modules/interaction.rs` (450 l.) | la table de registre et ses refus |
| l'ordre, l'horloge, `triggerInteraction` | `src/misc_api/book.rs` | `Book`, `Chat`, le tri par priorité, les délais |
| la fenêtre de dialogue, `ChatPriority` | `src/ui_window_05/interaction.rs` | le curseur, les identifiants de boutons |
| les deux messages | `src/network/citizens.rs` | `InteractionResponse`, `InteractionClose` (codec) |

Ce qui manquait, et que ce module ajoute : **la charge utile de chaque type**
(`data`), **les trois tables de validateurs et leurs 54 enregistrements**
(`validators`), **la résolution d'un clic et le balayage du tick** (`dispatch`).

## 2. Chaque règle de la source et son sort

`fichier.java:ligne` → ce que le port en fait.

| Règle | Source | Sort |
| --- | --- | --- |
| `getInstance()` rend le registre Forge | `registry/IInteractionResponseHandlerRegistry.java:9-12` | **déjà porté** `colony_modules::interaction::Registry` |
| le type est un chemin dans `minecolonies` | `registry/InteractionResponseHandlerManager.java:24-27` | **déjà porté** `manager_03::interaction::kind_named` |
| sans `handlertype`, c'est `standard` | `:24-27` | **déjà porté** + **testé** ici (`data::priority`, table) |
| type inconnu = NPE au `getValue` | `:28` | **déjà porté** (`KindRefusal::Unknown`, `Refusal::UnknownType`) |
| producteur qui rend `null` | `:28-45` | **déjà porté** (`Refusal::NoProducer`) |
| `deserializeNBT` qui lève = état perdu | `:31-40` + `CitizenData.java:1504-1507` | **déjà porté** (`Refusal::StateLost`) |
| `Validate.notNull(producer)` / `(name)` | `registry/InteractionResponseHandlerEntry.java:60-61` | **déjà porté** (`MissingProducer`, `MissingName`) |
| les cinq clés communes, écrites puis relues | `api/.../AbstractInteractionResponseHandler.java:104-119`, `:127-136` | **nouveau** `data::COMMON` + `data::read_*` + `data::priority` |
| les quatre clés serveur | `ServerCitizenInteraction.java:38-41`, `:183-207` | **nouveau** `data::SERVER` |
| `parents` relu depuis le **mauvais** compound | `:202-206` contre `:186-190` | **nouveau** `data::read_parents` + test du bug |
| validateur absent ⇒ `null` ⇒ `isValid` faux | `:104-107`, `:214-217` | **nouveau** `validators::map_for`, `Living::verdict`, test de nettoyage |
| `pos` écrit/lu | `PosBasedInteraction.java:28`, `:114-126` | **nouveau** `data::read_pos` (zéros, jamais `null`) |
| branche « chunk non chargé » de `isValid` | `PosBasedInteraction.java:102-108` | **non porté**, sans primitive — `MANQUANT.md` M-2 |
| `token` écrit/lu, `null` si le factory échoue | `RequestBasedInteraction.java:33`, `:118-130` + `StandardFactoryController.java:307-311` | **nouveau** table `data::REQUEST` (chargé, meurt au tick suivant) |
| clés de quête + `new ResourceLocation("")` qui lève | `QuestDialogueInteraction.java:227-245` | **nouveau** `data::QUEST` + `data::fatal` |
| `isValid` de quête (4 conditions) | `:268-272` | **non porté** (gestionnaire de quêtes) — `MANQUANT.md` M-3 |
| `finishedquests` en booléen dans l'interaction, en liste sur le citoyen | `:232`, `:244` contre `NbtTagConstants.java:116`, `:740` | **nouveau** `data::KEY_FINISHED` (nom partagé, compounds différents) |
| trois tables `map`/`posMap`/`tokenMap` | `InteractionValidatorRegistry.java:22-32` | **nouveau** `validators::Registry` |
| `put` sans contrôle de doublon | `:75`, `:85`, `:95` | **nouveau** `Registry::install` rend la valeur remplacée ; **mesuré** : 54 enregistrements, 52 clés, 2 doublons (`DUPLICATES`) |
| `hasValidator` = union des trois tables | `:106-109` | **nouveau** `Registry::has` ; appelant cité (`CitizenHappinessHandler.java:124`, `:128`) |
| `loadValidator` par classe (standard / pos / token) | `ServerCitizenInteraction.java:214-217`, `PosBasedInteraction.java:129-132`, `RequestBasedInteraction.java:191-194` | **nouveau** `validators::map_for` + test par type |
| `QuestDialogueInteraction` consulte la table standard et ignore la réponse | `:208` puis `:268-272` | **nouveau** `map_for` + doc |
| les 54 enregistrements | `InteractionValidatorInitializer.java:52-375` | **nouveau** `validators::REGISTRATIONS` (clé, table, faits lus, ligne) ; 6 prédicats portés, 48 classés |
| `ChatPriority` = ordinal | `ChatPriority.java:8-23` | **déjà porté** (`ui_window_05`), cité |
| le tri d'affichage et les trois seuils | `CitizenDataView.java:378-379`, `:464-520` | **déjà porté** (`misc_api::book`) ; **testé** ici : la priorité ne répond jamais |
| colonie par (dimension, id), sinon message | `AbstractColonyServerMessage.java:119-121`, `:145-148` | **nouveau** `Served::respond` + `NO_COLONY_MESSAGE` |
| permission `MANAGE_HUTS`, sinon message | `:60-64`, `:122-131` | **nouveau** `GATE`, `DENY_MESSAGE`, test de refus |
| civil puis visiteur, même id | `InteractionResponse.java:92-96` + `VisitorManager.java:300` | **nouveau** `Served::respond` + test de l'ombre portée |
| `containsKey(key)` puis `onServerResponseTriggered` | `CitizenData.java:367-375` | **nouveau** `NoOption` (silencieux en Java) |
| `getPossibleResponses().get(int)` qui lève | `ServerCitizenInteraction.java:132` | **déjà porté** (`book::Chat::answer`) + **nouveau** `NegativeAnswer` pour l'index négatif |
| le tick retire l'invalide **et** celui qui lève | `CitizenData.java:1672-1691` | **nouveau** `Record::sweep` + `Verdict::Panicked` |
| `markDirty(20 * 10)` seulement s'il y a des retraits | `:1694-1697` | **nouveau** `Sweep::dirty_delay` + test |
| détachement du parent chez l'enfant | `:1697-1700` | **nouveau**, prouvé **inatteignable** (test) : `getResponseResult` rend toujours `null` (`AbstractInteractionResponseHandler.java:78-82`) et `genChildInteractions` est vide partout |
| `addParent` | `ServerCitizenInteraction.java:114-117` | **mesuré** : zéro appelant dans tout l'arbre — la liste est toujours vide |
| `triggerInteraction` (valide + pas de doublon) | `CitizenData.java:1713-1724` | **déjà porté** (`book::Book::trigger`), cité |
| une option de quête est clefée par l'id de quête littéral | `QuestDialogueInteraction.java:145`, `:171-175` | **nouveau** `dispatch::to_text` + test (texte ≠ clef) |
| `onInteractionClosed` | `CitizenData.java:2088-2095` | **non porté** (hors registre) — `MANQUANT.md` M-5 |
| les sept `onServerResponseTriggered` | les sept classes | **non portés** — `MANQUANT.md` M-4 (dont deux déjà ailleurs : `book::Chat::snooze`, `visitors::enlist`) |

## 3. Les prémisses de la mission, vérifiées

1. **« la résolution … selon l'entité, le métier, le bâtiment et la distance — avec
   l'ordre de priorité explicite que la source donne »** — **faux pour le registre**.
   Le registre ne résout que par **clé** (`InteractionResponse.java:92-101`,
   `CitizenData.java:370-375`). Métier, bâtiment et distance sont lus par les 54
   prédicats (`InteractionValidatorInitializer.java`), dont un seul porte une
   distance (`:184-189`, douze blocs, `EntityAIWorkFisherman.java:80`). La priorité
   est un champ posé par le créateur, et son ordre n'est que le tri **client**
   (`CitizenDataView.java:378-379`) : un clic nomme son option, donc la priorité ne
   décide jamais qui répond. Test : `priority_decides_no_answer_only_the_window_order`.
2. **« ce qui est refusé : doublon »** — refusé pour le registre Forge (hors arbre, pas
   de ligne à citer), **remplacé** pour les validateurs (`:75`), et le mod le fait
   deux fois : `FURNACE_USER_NO_FUEL` en `:54` et `:190`,
   `BAKER_HAS_NO_FURNACES_MESSAGE` en `:57` et `:221`. 54 enregistrements, 52 clés,
   le second corps gagne — `validators::DUPLICATES`, testé.
3. **« gestionnaire sans entité compatible »** — **cette règle n'existe pas**. Le
   constructeur d'entrée ne vérifie que deux `null` (`:60-61`) et le producteur est
   un `Function<ICitizen, IInteractionResponseHandler>` (`:17`) : n'importe quelle
   entrée accepte n'importe quel citoyen. Je ne l'ai donc pas inventée ; le refus
   correspondant (`MissingProducer`, `MissingName`) était déjà porté.
4. **« le nettoyage : ce qui disparaît quand une entité s'en va »** — deux choses
   différentes, et une seule est du code vivant : (a) le `CitizenData` et sa map
   disparaissent avec l'objet — `Served::remove` et son test ; (b) le tick retire les
   options invalides (`:1672-1701`), et c'est là que la mécanique parent/enfant est
   **du code mort** : `addParent` n'a aucun appelant, `genChildInteractions` rend une
   liste vide dans les sept classes, `getResponseResult` rend `null` pour toutes les
   réponses. Le port garde (b) et prouve l'inatteignable au lieu de le simuler.

## 4. Tests (33)

- `data` (8) : les 9 clés de tout type et les 12 d'une quête ; un `questid` absent est
  le seul échec de restauration ; `pos` perdu = origine ; `parents` relu depuis le
  mauvais compound ; validateur absent = aucun ; priorité absente = `HIDDEN`, hors
  bornes = refus nommé ; chaque ligne de la table nomme son défaut et sa source.
- `validators` (10) : 54/52/2 doublons avec les deux lignes de chacun ; 50/3/1 par
  table ; le second enregistrement remplace le premier ; une clé **avec arguments**
  ne trouve rien ; `has` = union des trois ; la table consultée par type ; les six
  prédicats portés ; la distance de douze blocs inclusive ; l'absence de bâtiment.
- `dispatch` (15) : la porte est `MANAGE_HUTS` et les deux messages sont les bons ;
  pas de colonie / mauvaise dimension / mauvais id ; refus de permission avec la
  raison ; citoyen inconnu et option inconnue ; un visiteur répond ; le civil ombre le
  visiteur ; la priorité ne répond pas ; la clef d'une quête est son id littéral ;
  index négatif et hors bornes ; un second livre remplace le premier ; **rien ne
  survit au citoyen** (livre retiré, puis `NoOption`, puis `NoCitizen`) ; le tick
  retire un validateur non enregistré et salit la colonie ; il garde un validé et un
  « parenté » et retire celui qui lève ; un balayage vide ne salit pas ; la boucle de
  détachement ne peut pas se déclencher.

## 5. Ce dont je ne suis pas sûr, et ce qui reste à faire

- **Aucune compilation lancée**, comme demandé : le premier `port-check` dira si les
  signatures (`Book::trigger`, `Component::with_argument`, `colony::Refusal`) sont
  bien celles que j'ai lues. Je les ai lues une par une dans `src/`, pas devinées.
- `record.book` se reconstruit par `Book::new()` + `trigger` à chaque balayage qui
  retire quelque chose : c'est O(n²) sur une poignée d'options, et c'est le prix de
  l'absence de `Book::remove` dans `misc_api` (que je n'ai pas le droit de modifier).
- Les 48 prédicats classés sont la vraie suite : chacun demande un accesseur à un
  autre module, tous listés dans `MANQUANT.md` M-3.
