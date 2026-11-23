# Audit de fidélité — `src/ui_window_16/` contre le Java de MineColonies

Périmètre : les 6 fichiers Rust du module (`mod.rs`, `pane.rs`, `refusal.rs`, `settings.rs`,
`stats.rs`, `founding.rs`), 3 074 lignes et 35 tests au départ, 3 363 lignes et 42 tests à
l'arrivée. Java de référence, lu en entier :

| Fichier Java | Lignes |
| --- | --- |
| `core/client/gui/townhall/WindowSettings.java` | 70 |
| `core/client/gui/townhall/WindowStatsPage.java` | 298 |
| `core/client/gui/townhall/WindowTownHallColonyManage.java` | 87 |
| `core/client/gui/townhall/WindowTownHallCantCreateColony.java` | 52 |
| `core/client/gui/townhall/AbstractWindowTownHall.java` | **61** (le module en annonçait 70) |
| `core/client/gui/townhall/WindowTownHallColonyReactivate.java` | 62 |
| les 4 XML : `layoutsettings.xml` (32), `layoutstats.xml` (26), `windowcolonymanagement.xml` (27), `windowcantfoundcolony.xml` (13) + `windowtownhall.xml` (71) | — |
| `WindowConstants.java` (:27, :32, :37, :42, :47, :52, :62, :237, :332, :447, :555, :559, :594, :1144, :1149) | — |
| `TranslationConstants.java` (:70, :72, :216, :218, :222, :224, :226, :228, :456, :544-550, :566, :574, :660, :666, :752) | — |
| `api/colony/buildings/modules/settings/ISetting.java` (186), `core/…/settings/BoolSetting.java` (123) | — |
| `core/colony/buildings/moduleviews/{SettingsModuleView,CombinedHiringLimitModuleView,ColonyConnectionModuleView,WorkerBuildingModuleView}.java` | — |
| `core/colony/buildings/workerbuildings/BuildingTownHall.java`, `core/colony/buildings/modules/BuildingModules.java` (:491, :508, :526-532, :549-585, :633) | — |
| les 5 messages : `GetColonyInfoMessage` (127), `CreateColonyMessage` (202), `PickUpTownhallMessage` (92), `OpenColonyFoundingCovenantMessage`, `OpenCantFoundColonyWarningMessage` | — |
| `AbstractBuildingMainWindow.java` (:53, :54, :135, :171), `AbstractWindowSkeleton.java` (:119, :130) | — |
| `api/configuration/ServerConfiguration.java` (:129), `api/util/constant/CitizenConstants.java` (:13), `api/research/util/ResearchConstants.java` (:107) | — |
| `assets/minecolonies/lang/manual_en_us.json` — **toutes** les clés du module, une par une | — |

Une passe a relu **toutes** les références `Fichier.java:ligne` et `fichier.xml:ligne` du
module (125 références Java distinctes, 31 XML). Chacune a ensuite été ouverte et comparée au
texte qu'elle prétend citer : c'est là que les écarts de la §3 sont apparus.

**Il y avait déjà un `RAPPORT.md` et un `MANQUANT.md`** : leurs affirmations sont traitées
comme celles du code, et corrigées ici quand le Java les contredit.

---

## 1. Les quatre axes du brief, répondus un par un

### 1.1 « Un libellé qui ne correspond pas à sa clé de `lang` » — aucun

Les clés de `lang` du module ont été ouvertes dans `manual_en_us.json`, une par une : les
cinq libellés de réglage (:800-809), les cinq infobulles de ligne (`:801`, `:803`, `:805`, `:807`,
`:809`), les sept onglets (:2035-2043), `totalcitizens` (:560), `count` (:561), `each` (:565),
`childs` (:567), `unemployed` (:566), les trois avertissements (:562-564), `retrieveon`/`off`
(:680-681), `defaultname` (:547), `interval.*` (:2631-2634), `settlementcovenant*`
(:2707-2712), `founding.pickup` (:2718), `colony.create` (:1240), `configsetting` (:2713) et
les huit clés de refus. **Aucune ne désigne un autre texte que celui que le port annonce.**

Deux pièges vérifiés, tous deux déjà documentés par le module, donc rien à changer :

- `gui.hiring.off` vaut **« Automatic »** (:610), pas « Off » ; `gui.townhall.off` vaut
  « Off » (:1105). Le port distingue bien les deux (`Row::xml_label_key`), et le test
  `render_rewrites_the_five_views_in_the_class_order` le tient.
- `townhalltab.actions` s'affiche **« Home »** (:2036) alors que l'id de la pastille et la
  classe s'appellent `actions` (`WindowConstants.java:32`). L'id n'est pas le libellé : le
  port garde `actions`, comme `ui_window_15::page`.

### 1.2 « Un bouton dont la condition d'activation est inversée » — aucun

Les neuf boutons n'ont qu'une condition d'activation possible, celle des cinq bascules :

```java
if (setting.isActive(this)) { setting.trigger(); … }
```
`SettingsModuleView.java:120-122`. Le port la rend par `trigger(active, on)` :
`Err(SettingInactive)` quand `active` est faux, bascule `!on` sinon — c'est l'ordre de Java,
et `BoolSetting.isActive` rend toujours vrai (`ISetting.java:164-167`), ce que le module dit.
Rien d'inversé.

Les deux autres boutons qui déclarent une texture `disabled` (`windowcantfoundcolony.xml:11`,
`windowcolonymanagement.xml:25`) n'ont **aucun** `setEnabled(false)` dans les deux classes :
ils sont toujours cliquables, et c'est le serveur qui refuse. Le module le disait pour
`pickup` ; il le dit maintenant aussi pour `create` (§3).

### 1.3 « Une valeur affichée qui ne vient pas du champ que le Java lit » — **deux, corrigées**

1. **Les cinq bascules s'ouvraient sur les défauts du module, pas sur la valeur du serveur**
   (§2.1). `Board::open` ne prenait que les *clés*.
2. **Le ruban au survol de l'onglet `infopage` était composé, pas lu** (§2.2) : le port
   rendait `infopageExt`, un id qu'aucune ligne du XML ne déclare ; le vrai est `infoExt`.

### 1.4 « Un refus manquant » — **un, ajouté** (et deux défauts symétriques)

**Manquant :** `GetColonyInfoMessage.java:75` et `CreateColonyMessage.java:110` sortent en
silence quand l'émetteur manque ou que le joueur n'est plus à portée du bloc. Le port nommait
le même test pour le ramassage (`PickupWrongBlock`, `PickUpTownhallMessage.java:76`) et pas
pour les deux messages de fondation : deux états identiques, un seul nommé. Ajouté :
`Refusal::OutOfRange` (§2.4).

**Le défaut inverse — deux refus sans producteur :** `Refusal::UnknownButton` était déclaré
et documenté (le `button` de la liste déroulante, `layoutstats.xml:19`, que personne
n'enregistre) mais **aucune fonction ne le rendait** : `Window::button` répond un `Option`.
Même chose pour `Refusal::NoPopulationList`, dont l'état (`findPaneOfTypeByID("citizen-stats")
== null`, `WindowStatsPage.java:177-180`) ne pouvait pas se produire. C'est le défaut déjà payé
sur `ui_window_13` (§1.14 de son audit). Deux jointures nommées les produisent maintenant
(§2.3 et §2.5).

---

## 2. Écarts de fait corrigés

### 2.1 `Board::open` ignorait la valeur du module (la fenêtre mentait à l'ouverture)

```rust
// avant : les clés seulement, et Board::new() = cinq `true`
pub fn open(keys: &[&str]) -> Result<Board, Refusal>
```

Ce que Java affiche est `setting.getValue()` (`BoolSetting.java:105`), et cette valeur est
celle que le serveur a synchronisée par `SettingsModuleView.deserialize`
(`SettingsModuleView.java:40-69`, la copie est à `:66`). Le `true` de
`BuildingModules.java:527-531` (`new BoolSetting(true)`) n'est que le défaut d'un **module
neuf**.

Conséquence réelle : une colonie dont le ruban de construction a été coupé
(`minecolonies:tape` = faux) rouvrait la fenêtre sur « On » ; le premier clic annonçait donc
une nouvelle valeur `false` là où Java annonce `true` — la fenêtre se trompait d'un cran, et
dans le sens qui remet le réglage à ce que le serveur avait déjà.

Correction : `pub fn open(settings: &[(&str, bool)]) -> Result<Board, Refusal>`, qui refuse
toujours par `SettingsModuleMissing` sur une clé absente (Java lève sur le `getSetting` de
`@Nullable`, `WindowSettings.java:29-38`) et lit les cinq valeurs.

Preuve : `settings::the_window_opens_on_the_value_the_server_sent_not_on_the_module_default`
— cinq `false` doivent rendre cinq `OFF_KEY`, un seul `false` ne doit toucher qu'une ligne.
Sur l'ancienne signature ce test ne compile pas ; sur une implémentation qui rendrait
`Board::new()`, il tombe sur `assert!(!board.on(Row::Tape))`.

### 2.2 `Tab::hover_id()` inventait `infopageExt`

```xml
<button id="infopage" size="17 17" pos="62 95" onHoverId="infoExt" …/>
```
`windowtownhall.xml:59`. L'id du ruban au survol est une donnée du XML, pas une composition :
six pastilles suivent `{id}Ext`, la deuxième ne la suit pas (`actionsExt` :57,
**`infoExt`** :59, `permissionsExt` :61, `citizensExt` :63, `happinessExt` :65,
`alliancesExt` :67, `settingsExt` :69). Le test existant *figeait* le bug :

```rust
assert_eq!(tab.hover_id(), format!("{}Ext", tab.id));   // faux pour infopage
```

Correction : un champ `hover: &'static str` par onglet, rempli avec les sept ids du XML, et
`hover_id()` le rend tel quel. Les trois autres accesseurs restent composés, et c'est juste :
la classe **calcule** ceux-là (`getWindowId() + "0"`, `+ "1"`, la pastille elle-même,
`AbstractWindowTownHall.java:44-47`) ; le survol, elle ne le touche pas, c'est BlockUI qui lit
`onHoverId`.

Preuves : `mod::the_hover_ribbon_of_infopage_is_not_its_own_id_with_ext` (tombe sur l'ancien
code : `"infopageExt" != "infoExt"`), et l'attente du test existant remplacée par la table des
sept ids réels.

### 2.3 `Refusal::UnknownButton` n'avait aucun producteur

La doc du refus nomme un état vrai et vérifiable — `layoutstats.xml:19` déclare un
`<button id="button">` **dans** la liste déroulante, et `WindowStatsPage.java:263-280` ne
l'enregistre jamais (elle pose un `setHandler` sur la liste, `:264`). Mais aucune fonction du
module ne pouvait le rendre : `Window::button` et `Window::pane` répondent `Option`.

Correction : `Window::button_by_id(&self, id) -> Result<Button, Refusal>`, la jointure
nommée de `Window::button`. Aucun changement d'attente existante (`button` et `pane` gardent
leur `Option`).

Preuve : `mod::the_unknown_button_refusal_has_a_producer_and_the_two_settings_triggers_are_scoped`
— le `button` de la déroulante et un id d'une autre fenêtre rendent `UnknownButton`, et les
cinq `trigger` des réglages restent séparés par leur `view`.

### 2.4 Le silence de portée des deux messages de fondation manquait

```java
if (sender == null || !isInRange(sender.blockPosition(), pos)) { return; }
```
`GetColonyInfoMessage.java:75`, et la même ligne pour la fondation à
`CreateColonyMessage.java:110`. Aucun refus ne le nommait, alors que le ramassage range le
même test sous un nom (`PickUpTownhallMessage.java:76`, `PickupWrongBlock`).

Conséquence réelle : le pacte envoie `CreateColonyMessage` puis **ferme** la fenêtre
(`WindowTownHallColonyManage.java:85`, porté par `Click::Sends { closes: true }`). Si le
serveur jette le paquet pour portée, le joueur a vu sa fenêtre se fermer et **rien** ne se
passe, sans un mot.

Correction : `Refusal::OutOfRange`, `Kind::Silence`, sans clé (Java se tait). Le test du
ramassage garde `PickupWrongBlock`, qui couvre bien les deux conditions que Java écrit sur la
même ligne (`:76`) ; `OutOfRange` cite `:75`, `:110` et l'`sender == null` de `:66`.

Preuve : `refusal::the_range_silence_of_the_two_founding_messages_is_named`, et les compteurs
de `refusal::eighteen_refusals_in_four_kinds` (18 refus, 5 silences).

### 2.5 `Refusal::NoPopulationList` n'avait pas de producteur non plus

```java
final ScrollingList list = findPaneOfTypeByID("citizen-stats", ScrollingList.class);
if (list == null) { return; }
```
`WindowStatsPage.java:176-180`. La doc du refus le décrivait exactement (« la population est
abandonnée et les statistiques restent »), mais `stats::PANES` déclare toujours `citizen-stats` :
aucune fonction ne pouvait donc rendre l'état, et le refus ne servait à rien.

Correction : `stats::citizen_list(window) -> Result<Pane, Refusal>`, la jointure de Java
(`pane(CITIZEN_LIST)` filtré sur `Value::Row`, puisque Java demande une `ScrollingList`).

Preuve : `stats::the_population_list_is_looked_up_and_its_absence_is_named` — la page des
statistiques la rend, une fenêtre de la table qui ne l'a pas (l'alerte) rend
`Err(NoPopulationList)`. Sur le code d'avant, la fonction n'existe pas.

---

## 3. Citations et comptes faux (aucun changement de comportement)

| Où | Avant | Java ouvert |
| --- | --- | --- |
| `mod.rs` en-tête, `RAPPORT.md` | `AbstractWindowTownHall.java`, **70 lignes** | **61** (`wc -l`) |
| `mod.rs` `Tab`, et le message du test | `AbstractWindowTownHall.java:20-26` | `:36-42` (l'enregistrement des sept onglets ; `:20-26` est le bloc des couleurs) |
| `mod.rs` `Tab` | `:29-34` « manipule pour n'en laisser qu'un ouvert » | `:44-47` (`hide()` de `id0` et de la pastille, `show()` de `id1`) |
| `mod.rs` `image_id` / `button_id` / `ribbon_id` | `:31` / `:32` / `:34` | `:44` / `:45` / `:47` |
| `mod.rs` `TABS` | « dans l'ordre où `AbstractWindowTownHall` les enregistre (`:20-26`) » | C'est l'ordre du **XML** (`:57-69`). La classe enregistre `settings` à `:41`, **avant** `alliances` à `:42` : l'ordre d'enregistrement n'est pas celui de l'écran. Même fait que `ui_window_15::page::TABS` |
| `mod.rs` en-tête, `pane.rs` en-tête | « trois sources que `src/ui` n'a pas » | **quatre** (`Packet`, `Player`, `StructurePack`, `Clock`) ; le test du module en comptait déjà quatre (`four_sources_convert…`) |
| `pane.rs` `Source` | « D'où vient la valeur d'un panneau » pour huit variantes | cinq portent un panneau (un test le compte), trois nomment un champ que la fenêtre **envoie** (`Citizen` `:161`, `Hut`/`StructurePack` `:82-83`) |
| `settings.rs` `ON_KEY` / `OFF_KEY` | `TranslationConstants.java:71` / — | `:70` / `:72` |
| `settings.rs` `Board::open` | `SettingsModuleView.deserialize` `:46-71` | `:40-69` (copie à `:66`) |
| `refusal.rs` `TooCloseToSpawn` | `CreateColonyMessage.java:147-152`, clé `:150` | `:148-155`, clé **`:152`** (`:150` est `if (!world.isClientSide)`) |
| `refusal.rs` `TooFarFromSpawn` | `:153-158`, clé `:155` | `:156-163`, clé **`:160`** |
| `refusal.rs` `CreateDeniedTooClose` | `:164-168`, clé `:166` | `:165-169`, clé **`:167`** |
| `refusal.rs` `FoundingFailed` | `:188-198`, clé `:195` | `:196-200`, clé **`:198`** |
| `refusal.rs` en-tête | « quatre silences », ramassage « sur trois conditions (`:66`, `:71`, `:76`) » | cinq silences ; les deux conditions de `:71` et `:76` sont nommées, celle de `:66` est `OutOfRange` |
| `founding.rs` `ALERT_PANES` | « Les quatre panneaux de l'alerte » | **un** (`[Pane; 1]`, `windowcantfoundcolony.xml:7`) |
| `founding.rs` en-tête | `PickUpTownhallMessage.java:61-93` | le fichier fait 92 lignes : `:61-91` |
| `founding.rs` fait n° 4 | « Le six refus sont décidés… » | six refus **de fonder** (`:98`, `:102`, `:123`, `:122`, `:167`, `:198`) **et**, à part, celui du bloc déjà colonisé (`:82`) ; la phrase disait « six » sans dire lesquels |
| `founding.rs` alerte | rien sur `create` | `windowcolonymanagement.xml:25` déclare aussi une texture `disabled` que la classe n'utilise jamais |
| `founding.rs` `Payload::pack` | « `None` = la chaîne vide que Java envoie » | `None` veut dire deux choses selon `reactivate` : la chaîne vide de `:82`, **ou** l'appel `getName()` sur un pack absent, qui lève. Le commentaire du test se contredisait (« n'est pas `None` » sur un `assert_eq!(…, None)`) |
| `stats.rs` `Colour` | `AbstractWindowTownHall.java:19-25` | `:22` (`RED`), `:23` (`DARKGREEN`), `:24` (`ORANGE`) |
| `mod.rs` test | `four_doors_and_…` alors qu'il compte **5** portes | renommé `five_doors_…` |
| `MANQUANT.md` §3 | `crate::colony::Citizen` (`colonie.rs:61-66`) | `colonie.rs:114-117` (`:61-66` est le bloc des clés NBT) |
| `MANQUANT.md` §6 | « il y en a **douze** sortes » dans `settings/` | **treize** classes concrètes (15 fichiers, dont `SettingKey` et `SettingsFactories` qui ne sont pas des réglages) |

Deux comptes vérifiés et **justes**, gardés tels quels : les 14 `CombinedHiringLimitModuleView`
(`BuildingModules.java:491`, `:508`, `:549-563`, `:569-578`, `:580-585` — et les deux faux
amis `CONNECTION_MODULE` `:633`, `CAVALRY_STABLE_WORK` `:565-567`), et le plancher de 13 ans
du pacte (`gameTime / 20 / 60 / 100`, `WindowTownHallColonyManage.java:55`).

---

## 4. Tests ajoutés (7) — et ce qu'ils prouvent vraiment

| Test | Tombe sur le code d'avant ? |
| --- | --- |
| `settings::the_window_opens_on_the_value_the_server_sent_not_on_the_module_default` | **oui** (ne compile pas : signature ; et un `Board::new()` échoue sur `!board.on(Row::Tape)`) |
| `mod::the_hover_ribbon_of_infopage_is_not_its_own_id_with_ext` | **oui** (`"infopageExt" != "infoExt"`) |
| `mod::the_unknown_button_refusal_has_a_producer_and_the_two_settings_triggers_are_scoped` | **oui** (ne compile pas : `button_by_id` n'existait pas) |
| `stats::the_population_list_is_looked_up_and_its_absence_is_named` | **oui** (ne compile pas : `citizen_list` n'existait pas) |
| `refusal::the_range_silence_of_the_two_founding_messages_is_named` | **oui** (ne compile pas : `OutOfRange` n'existait pas) |
| `mod::the_tab_bar_follows_the_xml_and_not_the_registration_order` | non — **test de garde** : il empêche de « corriger » `TABS` vers l'ordre d'enregistrement, l'erreur que l'ancienne doc invitait à commettre (`declared` doit croître ; `settings` reste septième) |
| `pane::five_sources_carry_a_pane_and_three_name_a_field_the_window_sends` | non — **test de garde** : il fige les cinq sources portées par un panneau et les trois qui n'en portent pas, pour que la doc de `Source` ne puisse pas redevenir fausse |

Trois attentes existantes ont été touchées, aucune pour faire passer un test :

1. `Board::open` reçoit des couples au lieu des clés (changement de signature ; toutes les
   valeurs attendues sont conservées : les cinq `true` restent cinq `ON_KEY`).
2. `assert_eq!(tab.hover_id(), format!("{}Ext", tab.id))` → la table des sept ids du XML,
   parce que l'ancienne attente était **fausse** pour `infopage` (§2.2).
3. `seventeen_refusals_in_four_kinds` → `eighteen_refusals_in_four_kinds`, compteurs
   `(3, 2, 4, 8)` → `(3, 2, 5, 8)` et la liste des silences, à cause de §2.4.

Aucun test supprimé ni désactivé.

---

## 5. Ce que je n'ai **pas** corrigé, et pourquoi

1. **`Payload::pack` conflate deux états de Java** (la chaîne vide d'une réactivation, et le
   pack absent sur lequel `getName()` lève, `WindowTownHallColonyManage.java:82`). Le
   `reactivate` du même `Payload` sépare les deux cas, donc aucune information n'est perdue ;
   je l'ai **documenté** plutôt que d'ajouter un troisième refus qui n'aurait pas de preuve de
   terrain (`StructurePacks.selectedPack` est un `static` du client, pas un état de la
   fenêtre).
2. **`Source::Citizen`, `Source::Hut`, `Source::StructurePack` ne portent aucun panneau.**
   Je l'ai dit dans la doc et figé par un test au lieu de scinder l'énumération : ils nomment
   des lectures réelles (`WindowStatsPage.java:161`, `WindowTownHallColonyManage.java:82-83`)
   et les supprimer perdrait le lien avec le Java.
3. **`TABS` est écrit deux fois** (`ui_window_16::TABS` et `ui_window_15::page::TABS`), ce que
   la règle du non-duplicata n'aime pas. Le fusionner demanderait que 16 importe les ids de
   page de 15 (et réciproquement), donc de coupler deux modules écrits en parallèle ; je ne
   l'ai pas fait, et les deux tables disent maintenant le **même fait** (ordre du XML, la
   classe enregistrant `settings` avant `alliances`). C'est signalé ici, pas contourné.
4. **Le titre d'une page** (`Window.title = Some(TAB_KEY)`) n'est pas un panneau écrit par
   Java : `AbstractBuildingMainWindow.onOpened` n'écrit `name` que `if (title != null)`
   (`:171`), et `layoutstats.xml` / `layoutsettings.xml` ne le déclarent pas. Le champ nomme
   donc le ruban visible, pas un `text` de titre — c'est ce que dit la doc de `Window`, je l'y
   ai laissé.
5. **`GetColonyInfoMessage.java:115-118`** (`if (nextColony == null) return;`) est un
   troisième silence, que je n'ai pas nommé : il n'est atteignable que si
   `isFarEnoughFromColonies` répond faux **sans** colonie la plus proche, ce qui n'arrive pas.
   Le nommer ajouterait un refus mort — exactement le défaut corrigé en §2.3.
6. **Le cast client de `WindowTownHallColonyManage.java:76-83`** (`(TileEntityColonyBuilding)
   entity` sur un `getBlockEntity` qui peut être nul) n'est pas un refus : c'est un plantage
   possible qui n'a pas de forme `Result` dans le port, puisque le chemin de blueprint arrive
   en argument de `Payload`. Noté, pas inventé.

---

## 6. Ce que je n'ai **pas** pu vérifier

1. **Aucune compilation.** Règle absolue n° 2 de la mission : `cargo` n'a pas été lancé (deux
   compilations simultanées ont déjà gelé l'hôte) et il n'y a pas de toolchain dans ce
   conteneur. L'orchestrateur compile. Points à surveiller au premier build :
   - `settings::Board::open` — signature changée ; aucun site d'appel hors de `settings.rs`
     (vérifié : `settings::Board` n'apparaît nulle part ailleurs dans `src/`) ;
   - `Tab` gagne un champ — `TABS` est son seul constructeur ;
   - `Refusal::OutOfRange` ajouté à une énumération `// exhaustive` : les trois `match`
     (`name`, `key`, `kind`) et la constante `ALL` sont à jour, ainsi que les compteurs de
     test ;
   - les `assert_eq!(Vec<Source>, [Source; 5])` et `assert_eq!(Vec<&str>, [&str; 7])`
     reprennent des formes déjà employées par les tests existants du même fichier ;
   - `settings.iter().find(|entry| entry.0 == row.unique_id())` — accès au champ `.0` à
     travers `&&(&str, bool)`, volontairement écrit sans motif déstructurant.
2. **Les clés de `lang` des autres langues.** Vérifié dans `manual_en_us.json` seulement ;
   aucune autre langue n'est dans l'arbre.
3. **Le rendu réel de BlockUI** — un id de ruban au survol faux ne fait rien en Java (BlockUI
   lit `onHoverId` et ne compose jamais d'id), donc aucun test de jeu ne l'aurait révélé : ça
   se lit dans le XML, et c'est ce que j'ai fait.

---

## 7. Prémisses du brief que la source contredit

Les quatre du brief initial, confirmées par cette passe et déjà écrites dans l'en-tête de
`mod.rs` :

1. **Aucun champ « nom, niveau, progression, stock »** sur ces quatre fenêtres :
   `AbstractBuildingMainWindow` cherche `name` (`:53`) et `build` (`:54`), vérifie avant
   d'écrire (`:135`, `:171`), et les quatre XML d'ici ne les déclarent pas — `name` = `"name"`
   et `build` = `"build"` (`WindowConstants.java:555`, `:559`).
2. **Aucune action « embaucher, renvoyer, prioriser »** : les neuf boutons basculent un
   réglage, envoient le pacte, ramassent le bloc ou ferment.
3. **« L'état initial » n'est pas un état** : quatre fenêtres, quatre états, dont deux venus
   du message d'ouverture (`Source::Packet`). Le nom du pacte n'est pas toujours celui du
   joueur : en réactivation c'est un nom tiré au sort, graine = la position du bloc
   (`WindowTownHallColonyReactivate.java:45-48`, `:60`).
4. **Les quatre fichiers ne forment pas un écran** : deux pages de l'hôtel de ville
   (`AbstractWindowTownHall`) et deux fenêtres autonomes (`AbstractWindowSkeleton`, `:22`,
   `:30`).

Un cinquième fait, qui n'était pas dans le brief et que le source impose : **la barre
d'onglets a quatre panneaux par onglet, pas trois** — `id` (pastille), `id0` (image), `id1`
(ruban ouvert) et `idExt` (ruban au survol), dont la classe ne manipule que les trois premiers
(`AbstractWindowTownHall.java:44-47`) ; le survol reste à BlockUI quand l'onglet n'est pas
courant.

---

## 8. Comptes avant / après

| Quoi | Avant | Après |
| --- | --- | --- |
| lignes de Rust | 3 074 | 3 363 |
| tests | 35 | **42** |
| refus | 17 (3 table, 2 plantages, 4 silences, 8 phrases) | **18** (3, 2, **5**, 8) |
| fenêtres / onglets / panneaux / boutons | 4 / 7 / 14 / 9 | inchangé |
| champs de `Tab` | 4 | 5 (`hover`) |
| méthodes de `Window` | 4 | 5 (`button_by_id`) |
| références Java citées | — | 125 distinctes, toutes ouvertes |
