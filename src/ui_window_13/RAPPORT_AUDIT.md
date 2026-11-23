# Audit de fidélité — `src/ui_window_13/` contre le Java de MineColonies

Périmètre : les 6 fichiers Rust du module (`mod.rs`, `pane.rs`, `select_request.rs`,
`stats.rs`, `quest_log.rs`, `refusal.rs`), 2 285 lignes, 29 tests.
Java de référence, lu en entier :

| Fichier Java | Lignes |
| --- | --- |
| `core/client/gui/modules/building/WindowSelectRequest.java` | 207 |
| `core/client/gui/modules/building/WindowStatsModule.java` | 240 |
| `core/client/gui/questlog/WindowQuestLog.java` | 164 |
| `core/client/gui/questlog/WindowQuestLogAvailableQuestModule.java` | 85 |
| `.../WindowQuestLogInProgressQuestQuestModule.java`, `.../WindowQuestLogFinishedQuestModule.java` | 99 / 66 |
| `.../WindowQuestLogQuestModule.java` (interface), `.../questlog/Constants.java` | 38 / 53 |
| `AbstractWindowSkeleton.java`, `AbstractModuleWindow.java`, `AbstractBuildingWindow.java` | — |
| `core/colony/buildings/moduleviews/BuildingStatisticsModuleView.java`, `BuildingModules.java:62-68` | — |
| `core/colony/managers/StatisticsManager.java`, `api/quests/{IQuestInstance,IQuestManager,IQuestTemplate,FinishedQuest}.java` | — |
| les 3 XML : `layoutselectrequest.xml` (24), `layoutstatsmodule.xml` (26), `windowquestlog.xml` (54) | — |
| `WindowConstants.java` (:187, :417, :447, :477, :560-561, :872, :877, :902, :912, :922), `TranslationConstants.java:752`, `GuiTranslationConstants.java:43-51` | — |

**Il n'y avait ni `RAPPORT.md` ni `RAPPORT_AUDIT.md`** dans le dossier : les affirmations à
vérifier étaient les doc-commentaires du code et `MANQUANT.md`. Chacune est citée ci-dessous
avec la ligne Java qui la juge.

Une passe automatique a relu **toutes** les références `Fichier.java:ligne` du module
(101 occurrences distinctes, code et notes) : aucune ne sort de son fichier. Le contenu de
chacune a ensuite été ouvert et comparé à la main — c'est là que les écarts ci-dessous sont
apparus.

---

## 1. Écarts de fait (le code ou la doc dit autre chose que le Java)

### 1.1 « une ligne peut nommer un citoyen et en surligner un autre » — faux

`quest_log.rs` (en-tête, fait n° 1) affirmait que le localisateur et la ligne pouvaient
désigner deux citoyens différents. Le Java dit l'inverse :

- « disponible » : la ligne `questGiver` est écrite avec `getQuestGiverName(...)`
  (`WindowQuestLogAvailableQuestModule.java:38`), qui lit `getQuestGiverId()` (`:77`) ; le
  localisateur surligne `getQuestGiverId()` (`:44`). **Même citoyen.**
- « en cours » : la ligne est écrite par le même appel (`:38`) mais l'implémentation de
  `getQuestGiverName` de ce module lit **`getQuestTarget()`**
  (`WindowQuestLogInProgressQuestQuestModule.java:92`) ; le localisateur surligne
  `getQuestTarget()` (`:59`). **Même citoyen aussi.**

Le vrai fait — plus interessant — est donc : **chaque page est cohérente avec elle-même, mais
la ligne `questGiver` de « en cours » nomme la cible, pas le donneur.** Le port ne pouvait pas
le dire : `Item.giver` était documenté « le nom du donneur », et rien ne distinguait les deux
pages.

Correction appliquée :

- nouvelle règle `quest_log::named(page, item)` qui rend **l'id du citoyen écrit dans
  `questGiver`** : donneur sur « disponible » (`:38`→`:77`), cible sur « en cours »
  (`:38`→`:92`), rien sur « terminées » (`windowquestlog.xml:46-50` ne dessine pas le
  panneau) ;
- `Item.giver` et `Item.target` redocumentés ; l'en-tête du module dit maintenant que les deux
  règles se rejoignent ;
- test `the_giver_line_names_the_target_on_the_in_progress_page`, qui vérifie aussi que
  `named == tracked` sur les deux pages (le fait vérifié, pas l'hypothèse).

### 1.2 `getQuestTarget()` n'a pas un seul lecteur, il en a deux

`Item.target` disait « lu par le **seul** localisateur de la page « en cours » ». Faux :
`WindowQuestLogInProgressQuestQuestModule.java:59` (surlignage) **et** `:92` (ligne
`questGiver`). Défaut déjà payé sur ce port (un refus qui ne cite qu'un de ses deux sites).
Doc corrigée avec les deux lignes, et le test ci-dessus lit les deux.

### 1.3 La page « terminées » ne lit pas le registre de modèles

`FINISHED_PANES` marquait le panneau `questName` comme `Source::QuestTemplates`, c.-à-d.
`IQuestManager.GLOBAL_SERVER_QUESTS` (`IQuestManager.java:22`). Or
`WindowQuestLogFinishedQuestModule.java:31` écrit `quest.template().getName()` sur la
`FinishedQuest` rendue par `getFinishedQuests()` (`:25`) — le modèle est **dans
l'enregistrement** (`FinishedQuest.java:9`, record `(template, finishedCount)`), le registre
n'est jamais touché.

Conséquences réelles, pas cosmétiques :

- `Pane::to_ui()` rendait `None` (donc le panneau n'était pas convertible vers `src/ui`) pour
  une valeur qui **est** une donnée de colonie ;
- le refus `UnknownTemplate` était présenté comme valable partout, alors qu'il ne décrit que
  les deux pages du registre — sur « terminées » un modèle absent n'est pas un état de Java.

Correction : `Source::Quests` sur ce panneau (donc `to_ui() == Some(Source::Colony)`), doc du
const, de `Source::QuestTemplates`, de `Source::Citizen` et de `name_line` corrigées, test
`the_finished_page_reads_its_name_from_the_record_not_the_client_registry`.

### 1.4 `updateStats()` a trois déclencheurs, pas deux

`stats.rs` (en-tête, fait n° 1) : « un nouvel `updateStats()`, que **seuls le bouton et la liste
déroulante** déclenchent ». `grep -n "updateStats()"` sur `WindowStatsModule.java` donne
`:96` (dans `onOpened`), `:213` (liste déroulante) et `:238` (bouton des zéros). Compteur faux.
Corrigé avec les trois lignes.

### 1.5 « c'est la seule divergence » — il y en a deux

`View::visible` affirmait que l'ordre trié était la seule divergence avec Java. Java **fige**
l'ensemble des ids dans l'initialiseur du fournisseur (`:108-136`) et ne relit que le nombre
par ligne (`:156-161`) ; `visible` recalcule les deux à chaque appel. C'est justement à ça que
sert `View::pick` (faux quand Java ne refait rien, `:210-214`). Doc réécrite avec les deux
divergences, et test `the_rows_are_a_photo_and_the_filter_is_not_the_count` qui matérialise le
coût d'un appel de trop (à `today = 12`, le filtre recalculé jette deux lignes que Java
afficherait à 0).

### 1.6 `LABEL_QUEST_NAME` est écrite par trois moteurs, pas deux

`WindowQuestLogAvailableQuestModule.java:37`, `WindowQuestLogInProgressQuestQuestModule.java:37`,
`WindowQuestLogFinishedQuestModule.java:31`. Le test existant
(`pages_with(LABEL_QUEST_NAME).len() == 3`) avait raison, la doc tort. Corrigé.

### 1.7 `LABEL_QUEST_GIVER` sur « en cours » est écrite ligne 38, pas 37

La doc citait `WindowQuestLogInProgressQuestQuestModule.java:37` — c'est la ligne du **nom**.
La ligne du donneur est `:38`. Corrigé, avec la mention que « terminées » ne l'écrit pas du
tout (`windowquestlog.xml:46-50`).

### 1.8 `UnknownTemplate` : deux sites, un cité

Le refus ne citait que `WindowQuestLogAvailableQuestModule.java:35-37`. Le module « en cours »
a le code identique à `:35-37` (`IQuestTemplate questTemplate = GLOBAL_SERVER_QUESTS.get(...)`).
Corrigé avec les deux, plus la note que « terminées » n'est pas concerné.

### 1.9 `BrokenStatId` contredisait sa propre doc

`refusal.rs` disait que `"a';b"` donnait « un morceau vide ». Java : `split(";")` →
`["a'", "b"]`, puis `split[1].split("'")` sur `"b"` → `["b"]`, et `split2[1]` lève
(`WindowStatsModule.java:167`, `:171`). Les trois cas sont des **tableaux trop courts**, pas un
morceau vide — c'est ce que dit `stats.rs::label`, donc les deux fichiers se contredisaient.
Corrigé dans `refusal.rs`.

### 1.10 Le libellé du bouton des zéros n'est pas un libellé de bouton

`HIDE_ZERO_LABEL_KEY` était présenté comme « le libellé du bouton des zéros
(`layoutstatsmodule.xml:21`) ». Le XML le déclare dans un `text` **sans id** (`:20-21`), à côté
d'un `<button id="hidezero">` (`:22-24`) qui n'a aucun attribut `label`. Donc Java ne peut pas
le réécrire. La clé reste rattachée au bouton (même convention que `Field::label`), mais la doc
dit maintenant que c'est un panneau voisin.

### 1.11 `sends_message` disait l'inverse de ce que fait le cadre

`Button::sends_message` : « Vrai quand le clic envoie un message au serveur — faux partout
ici ». Or `AbstractWindowSkeleton.java:196` envoie un `ClickGuiButtonTriggerMessage` à
**chaque** clic enregistré, quel que soit le bouton. La propriété est bien fausse pour *ce que
le bouton demande*, mais la formulation laissait croire qu'aucun paquet ne part. Reformulé :
« le clic de **ce bouton** », avec le renvoi vers `GENERIC_TRIGGERS`.

### 1.12 `Returns::Request` vs la course de `select`

`Returns::Request` disait « la requête de la ligne cliquée (`:136`) », alors que
`select_request.rs` documente (fait n° 1) que l'indice cliqué est résolu dans une **collecte
fraîche** (`:132`) qui peut différer de la liste dessinée (`:150-154`). Les deux docs du même
module se contredisaient. Reformulé avec `:132-136` et le renvoi vers `select_request::chosen`.

### 1.13 `requester_name` : Java compose deux morceaux, pas un

La doc disait « le nom du bâtiment ». `AbstractBuildingView.java:592` écrit le nom personnalisé
ou la clé du type, puis `:609-610` ajoute `": "` + le nom du citoyen quand la requête en porte
un. Le port n'a que la nature du bâtiment : la doc le dit maintenant, avec les quatre lignes
(chaîne vérifiée `BuildingBasedRequester.java:99` → `AbstractBuildingView.java:587-618`).

### 1.14 `UnknownButton` : un refus sans site

Le refus existait dans l'énumération mais **aucune fonction ne le produisait** — un refus
nommé qui ne sert à rien. Java a pourtant l'état : sur « terminées », `questLocator` n'est pas
dessiné, `rowPane.findPaneOfTypeByID(...)` rend `null` et
`WindowQuestLog.java:133-134` saute l'infobulle. `Page::button(id)` le produit maintenant, et
le test `the_finished_page_has_no_locator_and_asking_for_one_is_a_named_refusal` le tient.

---

## 2. Citations fausses ou incomplètes (aucun changement de comportement)

| Où | Avant | Java |
| --- | --- | --- |
| `stats.rs` `TITLE_KEY`, `select_request.rs` `TITLE_KEY` | `AbstractModuleWindow.java:63-69` | Le fichier fait 66 lignes : `:50` (appel) et `:58-64` (`setHeader` écrit `desc` en `:60`) |
| `quest_log.rs` `TRACK_HIGHLIGHT_KEY` | `questlog/Constants.HIGHLIGHT_QUEST_LOG_TRACKER_KEY` | `questlog/Constants.java:13` |
| `quest_log.rs` `tracked` | « `:44` contre `:58` » | `:44` contre **`:59`** (`:58` est l'accolade de `trackQuest`) |
| `pane.rs` `Source::Citizen` | `:77` seul | `:77` **et** `WindowQuestLogInProgressQuestQuestModule.java:92` |
| `quest_log.rs` `tooltip` | `WindowQuestLogAvailableQuestModule.java:59` | la même ligne est recopiée en `:74` et `:57` ; les trois sont citées |
| `quest_log.rs` `giver_line` | `:82` | `:82` **et** `:97` (`Component.empty()` des deux pages) |
| `mod.rs` `Opened::Button` | `WindowCrafting.java:176-186` | `:181-186` (le `ImageButton` sans id s'ouvre à `:181`) |
| `stats.rs` `ROW_DESC` | « écrite à `:163` » | `:163` est la **recherche** du panneau ; les écritures sont `:172`, `:176`, `:181` |
| `mod.rs` en-tête | « 17 panneaux » | 17 panneaux **de valeur** ; la liste déroulante est décrite par `Interval::ALL`, et `WindowStatsModule.java:89` ne lie que `hidezero` |
| `MANQUANT.md` §6 | « `setText` des deux moteurs » | trois copies : `:54-66`, `:69-81`, `:52-64` |
| `MANQUANT.md` §3 | le nom vient de `GLOBAL_SERVER_QUESTS` | vrai pour deux pages sur trois (voir §1.3) |
| `MANQUANT.md` §9 | `tracked` seul | `named` ajouté pour la ligne, qui suit la même règle |

---

## 3. Tests ajoutés (4)

Aucun test supprimé ni désactivé ; aucune attente réécrite pour faire passer un test.

1. `quest_log::the_giver_line_names_the_target_on_the_in_progress_page` — `named` sur les
   trois pages + `named == tracked` (`:38`/`:77` contre `:44` ; `:38`/`:92` contre `:59`).
2. `quest_log::the_finished_page_reads_its_name_from_the_record_not_the_client_registry` —
   source du panneau `questName` par page (`WindowQuestLogFinishedQuestModule.java:31` contre
   `:35`), et la conséquence sur `to_ui()`.
3. `quest_log::the_finished_page_has_no_locator_and_asking_for_one_is_a_named_refusal` —
   `UnknownButton` est enfin produit (`windowquestlog.xml:46-50`,
   `WindowQuestLog.java:133-134`, `WindowQuestLogQuestModule.java:37`).
4. `stats::the_rows_are_a_photo_and_the_filter_is_not_the_count` — la photo d'ids
   (`:108-136`) contre le compte relu (`:156-161`), matérialisée par un `today` qui vide la
   période.

Et une assertion ajoutée au test existant `three_pages_ten_panes_and_one_list_id_in_three_scopes`
(aucune attente existante modifiée) : `LABEL_QUEST_GIVER` n'est présente que sur « en cours »
et « disponible ».

Les quatre portent leurs lignes Java en commentaire.

---

## 4. Ce que je n'ai **pas** pu vérifier

1. **`BlockUI` n'est pas dans l'arbre.** L'affirmation de `select_request.rs` (« BlockUI
   réutilise les panneaux de ligne, donc `requester` et `shortDetail` gardent le texte de la
   ligne précédente ») reste une **inférence** : ce qui est prouvé, c'est que Java n'écrit pas
   ces deux panneaux dans ces branches (`:174-180` et `:192-199`). Le recyclage des lignes est
   une propriété de `ScrollingList`, non lue ici. Je ne l'ai pas changée ; elle est signalée.
2. **`findPaneOfTypeByID` descend-il dans les enfants d'une `ScrollingList` ?** Si oui,
   `AbstractModuleWindow.setHeader` (`:58-64`) écrit dans le `desc` d'une **ligne** de
   `layoutstatsmodule.xml:18` ; si non, il n'écrit nulle part. Dans les deux cas le titre
   (un `text` sans id) reste non écrit, ce qui est tout ce que le port affirme — mais le
   détail de qui reçoit le texte du header n'est pas tranché.
3. **Quelle implémentation de `IRequester` le client tient.** J'ai lu la chaîne
   `BuildingBasedRequester.java:99` → `AbstractBuildingView.java:587-618` et le `AbstractBuilding`
   serveur (`:2028-2040`). Le choix effectif dépend de la synchro des requêtes, non exercée.
4. **Aucune compilation.** Règle absolue n° 2 : `cargo` n'a pas été lancé (deux compilations
   simultanées ont déjà gelé l'hôte) et il n'y a pas de toolchain dans ce conteneur. Commande
   que j'aurais lancée :

   ```sh
   ssh deb '/home/zaccou/bin/port-check ui_window_13'
   # équivalent direct :
   ssh deb 'cd ~/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 ui_window_13'
   ```

   Points à surveiller au premier build : `Page::button` (nouvelle méthode sur `Page`, type de
   retour `Result<Button, Refusal>`), `named` (utilisée par les tests), et les deux nouveaux
   `assert_eq!` de `stats.rs` qui comparent un `Vec<(&str, i32)>` à un tableau (forme déjà
   employée par les tests existants du même fichier).
5. **Les valeurs de traduction** (`EMPTY_KEY`, `HIDE_ZERO_LABEL_KEY`, `SELECT_LABEL_KEY`,
   `TRACK_CITIZEN_KEY`, …) sont vérifiées dans le Java et le XML, **pas** dans les fichiers
   `lang` : je n'ai pas confirmé qu'une clé existe dans chaque langue.
6. **Prix/comportement du jeu** : rien de tel ici ; les quatre classes de défauts déjà payées
   sur ce port (compteur faux, refus à un seul site cité, doc inversée, argument renommé) ont
   été cherchées ; trois ont été trouvées (§1.1, §1.4, §1.6/§1.9), la quatrième
   (argument renommé) n'a **pas** été trouvée : aucun paramètre ne masque une sémantique
   différente (`collect`, `chosen`, `icon_index`, `checked_row`, `label`, `visible` portent des
   noms qui disent ce qu'ils lisent).

---

## 5. Prémisses du brief que la source contredit

1. **`core/client/gui/buildings/` n'existe pas.** Les fenêtres de hutte sont dans
   `core/client/gui/huts/` (4 fichiers : `WindowBarracksBuilding`, `WindowHutBuilderModule`,
   `WindowHutLiving`, `WindowHutWorkerModulePlaceholder`) et les fenêtres de module dans
   `core/client/gui/modules/`. Un `grep` sur `hidezero|questLocator|WindowSelectRequest|
   WindowStatsModule` ne rend **que** les fichiers déjà traités : aucune fenêtre de hutte ne
   duplique ces règles.
2. **« les fenêtres de hut » ne décrivent pas ces trois fenêtres.** Deux sont des
   `AbstractModuleWindow` (onglet de bâtiment) et la troisième une `AbstractWindowSkeleton`
   ouverte par un item : aucun des sept boutons n'embauche, ne renvoie ni ne priorise (ce sont
   les actions de `src/ui::action`, déjà portées). L'en-tête de `mod.rs` le disait déjà et
   c'est confirmé.
3. **`WindowQuestLogAvailableQuestModule` n'est pas une fenêtre** (ni XML, ni titre, ni
   bouton) : c'est un `WindowQuestLogQuestModule<IQuestInstance>` — l'interface est
   `WindowQuestLogQuestModule.java:13`, la classe l'implémente en
   `WindowQuestLogAvailableQuestModule.java:24`. Le port la traite comme `Page::Available`,
   et `window_by_java` la refuse.
