# La sortie de chaque branche du tick : expérience, mémoire, effets

**Base mesurée** : `f72439e4` (`git rev-parse --short HEAD` relancé le jour de l'audit).
**Fonction auditée** : `JobAi::tick`, `src/ai/worker.rs:1758-2065`.
**Méthode** : `grep -n 'scene\.experience' src/ai/worker.rs` (14 sites dans le tick),
`grep -n 'scene\.memory =' src/ai/worker.rs` (aucun), lecture des 20 sorties de branche.
Toutes les lignes ci-dessous sont celles du jour, re-mesurées ; celles du brief du ticket
ne sont citées que lorsque la re-mesure les confirme.

## Définitions des trois colonnes

- **Expérience sommée** : la branche exécute `scene.experience += ...`, où `scene` est la
  scène commune (`src/ai/worker.rs:708`, champ `experience` décrit à `:705-708`).
- **Mémoire recopiée** : la branche écrit la mémoire de son métier dans `scene.memory` de la
  scène commune. Aucune branche délégante ne le fait (`grep -n 'scene\.memory ='` ne rend
  que `scene.memory.refusal = None` au repli, `src/ai/worker.rs:2055`). On distingue donc :
  **conservée** (la scène du métier survit au tick sur `JobAi`), **jetée** (scène locale
  fraîche, construite puis abandonnée dans le même tick), **en place** (repli).
- **Effets lus** : la branche lit les ordres produits par son métier (`outcome.effects`,
  `outcome.effect`, `scene.acts`, `scene.asks`, `scene.action`, drapeaux de scène). Dans le
  tick entier, un seul site lit un effet : `src/ai/worker.rs:1814-1815` (`effect.xp()`).

**Compte du jour** : 19 branches délégantes + le repli. Expérience sommée par 10 branches
délégantes (dont `work04` pour 2 de ses 3 métiers), non sommée par 9. Mémoire conservée par
2 branches (`trade`, `work`), jetée par 17. Effets lus (leur XP seulement) par 1 (`trade`) ;
aucun effet — au sens d'ordre exécuté — n'est exécuté par aucune branche du tick.

## 1. Les branches, une par une

| Branche | Plage (`src/ai/worker.rs`) | Expérience sommée | Mémoire | Effets lus |
| --- | --- | --- | --- | --- |
| herd | 1759-1771 | **oui** — `:1762` | jetée (locale `:1760`) | non |
| agri | 1772-1783 | **non** — aucun `+=` ; `agri_scene` construit `:1773`, jamais relu (`grep -n 'agri_scene\.'` : vide) | jetée | non (`outcome.works` abandonné) |
| gather | 1784-1797 | **oui** — `:1787` (bûcheron), `:1788` (fermier) | jetée (locale `:1785`) | non |
| trade | 1798-1826 | **oui** — scène `:1812`, remise à zéro `:1813`, effet `:1815` | **conservée** — `take()` `:1802`, remise `Some(...)` `:1817` | **partiel** — seul `effect.xp()` lu (`:1814-1815`) ; la charge utile n'est pas exécutée |
| work | 1827-1849 | **oui** — `:1838`, remise à zéro dans la mémoire `:1839` | **conservée** — `take()` `:1830`, remise `:1840` | non |
| work03 | 1850-1861 | **non** — aucun `+=`, aucune XP produite (§2) | jetée (locale `:1851`) | non (`scene.action` abandonné) |
| edu | 1862-1873 | **non** — aucun `+=` ; l'XP est dans les effets (§2) | jetée (locale `:1863`) | **non** — `outcome.effects` abandonné |
| production | 1874-1886 | **oui** — `:1877` | jetée (locale `:1875`) | non |
| craft | 1887-1901 | **oui** — `:1892` | jetée (locale `:1888`) | non |
| service | 1902-1913 | **non** — aucun `+=` ; l'XP est dans les effets (§2) | jetée (locale `:1903`) | **non** — `outcome.effects` abandonné |
| work07 | 1914-1926 | **oui** — `:1917` | jetée (locale `:1915`) | non |
| work04 | 1927-1968 | **partiel** — tamisier `:1943`, fondeur `:1954` ; scierie `:1956-1958` abandonne (`ai.tick(&scene.facts.job)`) | jetée (scènes locales `:1939`, `:1950`) | non (`let _ = machine.tick(...)` aux deux bras) |
| work05 | 1969-1978 | **non** — `ai.tick_with(&scene.facts)` `:1971` ne rend qu'un `Option<WorkerState>` | jetée dans le module (`tick_with` construit des scènes par défaut, `src/ai_work_05/trade_ai.rs:191-211`) | non |
| guard | 1979-1991 | **oui** — `:1982` | jetée (locale `:1980`) | non — seuls `experience` et l'état sont lus ; les drapeaux de scène (§4) sont abandonnés |
| training | 1992-2004 | **oui** — `:1995` | jetée (locale `:1993`) | non |
| concrete | 2005-2016 | **non** — aucun `+=`, aucune XP produite (§2) | jetée (locale `:2006`) | **non** — `scene.acts` abandonné |
| study | 2017-2028 | **non** — aucun `+=` ; l'effet `Study` porte un jet d'intelligence, pas une XP de métier (§2) | jetée (locale `:2018`) | **non** — `outcome.effects` abandonné |
| pupil | 2029-2042 | **non** — aucun `+=` ; l'XP est dans une demande (§2) | jetée — faits par défaut à chaque tick (`:2030-2031`) | **non** — `scene.asks` abandonné |
| quarrier | 2043-2054 | **non** — aucun `+=`, aucune XP produite (§2) | jetée (locale `:2044`) | **non** — `scene.acts` abandonné |
| repli (machine commune) | 2055-2065 | **par construction** — la machine tourne sur la scène commune (`:2056`) ; le composteur y écrit directement (§2) | **en place** — seule écriture : `scene.memory.refusal = None` (`:2055`) | aucun `outcome` d'effet lu ; les actions de la machine mutent la scène commune |

Lecture de la colonne mémoire : « jetée » signifie que tout ce que le métier a mis dans sa
scène pendant le tick — compteurs, positions, files — repart de zéro au tick suivant, faute
de scène conservée et faute de recopie vers `scene.memory`. Les deux exceptions sont
documentées dans le code : `trade` (`src/ai/worker.rs:1799-1801`, les files du cuisinier) et
`work` (`src/ai/worker.rs:1828-1829`, `walkTo` de l'alchimiste).

## 2. Les sites de production, module par module

Profondeur de recherche : fichiers `.rs` du module hors tests inline (`mod tests` exclus).
« Aucune XP produite » = zéro site `experience +=` / `xp:` hors déclarations et tests.

| Module (branche) | Site de production (`fichier:ligne`) | Porteur de la valeur |
| --- | --- | --- |
| herd | `src/ai_work_10/shepherd.rs:151` ; `src/ai_work_10/stablemaster.rs:335`, `:417`, `:436`, `:656` | champ `HerdScene.experience` (`src/ai_work_10/facts.rs:765`) — sommée au tick |
| agri (fleuriste) | `src/ai_work_08/florist.rs:491` (`experience: harvest_experience()`) | `AgriWork::Harvest` (champ `src/ai_work_08/state.rs:291`) — abandonné par la branche ; et jamais produit via le tick (§3) |
| gather | `src/ai_gather/lumberjack.rs:387` ; `src/ai_gather/farmer.rs:566` | `memory.lumberjack.experience` / `memory.farmer.experience` (`src/ai_gather/facts.rs:701`, `:743`) — sommées au tick |
| trade (livreur) | `src/ai_work_11/courier.rs:161`, `:169`, `:199`, `:204` | `Scene.experience` (`src/ai_work_11/facts.rs:497`) — sommée au tick |
| trade (cuisinier) | `src/ai_work_11/cook.rs:568`, `:640`, `:702` (`xp: BASE_XP_GAIN`) | `Effect::ServePortion` / `ServePlayer` — seul `Effect::xp()` (`src/ai_work_11/mod.rs:285-289`) est lu au tick |
| work (alchimiste) | `src/ai_work_01/brewing.rs:999`, `:1011` | `WorkMemory.experience` (`src/ai_work_01/state.rs:369`) — sommée puis remise à zéro au tick |
| work03 | **aucune en Rust** ; le doc de `TradeAction::ExtractProduct` dit que Java crédite 5 xp côté appelant (`src/ai_work_03/state.rs:242-243`) | `scene.action` (`src/ai_work_03/facts.rs:530`) — abandonné par la branche |
| edu (instituteur) | `src/ai_work_06/teacher.rs:222` (`teacher_xp: TEACHER_XP`, avec `pupil_xp` juste au-dessus) | `Effect::Taught` (défini `src/ai_work_06/mod.rs:390-397`) — abandonné |
| edu (chercheur) | `src/ai_work_06/researcher.rs:175` (`xp: XP_PER_STUDYPOS`) | `Effect::Studied` — abandonné |
| production | `src/ai_work_09/cowboy.rs:160`, `:198` ; `src/ai_work_09/planter.rs:290` | `WorkMemory.experience` (`src/ai_work_09/facts.rs:603`) — sommée au tick |
| craft | `src/ai_work_02/crusher.rs:227` ; `src/ai_work_02/smelter.rs:340` ; `src/ai_work_02/state.rs:645` | `TradeMemory.experience` (`src/ai_work_02/state.rs:437`) — sommée au tick |
| service (enchanteur) | `src/ai_work_12/enchanter.rs:313` (`xp: XP_PER_DRAIN`) | `Effect::Drained` (`src/ai_work_12/mod.rs:407-415`) — abandonné |
| service (guérisseur) | `src/ai_work_12/healer.rs:317`, `:368`, `:404` (`xp: BASE_XP_GAIN`) ; `:440`, `:471` (`xp: XP_PER_PLAYER_HEAL`) | `Effect::Treated` (`src/ai_work_12/mod.rs:462-467`), `Effect::HealedPlayer` / `HealedRemote` (`:477-494`) — abandonnés |
| service (croque-mort) | `src/ai_work_12/undertaker.rs:251` (`Effect::Dug { xp: XP_PER_DIG }`) | **XP de compétence (Force), pas d'expérience de métier** — doc du variant `src/ai_work_12/mod.rs:508-514` — abandonné comme le reste |
| work07 | `src/ai_work_07/beekeeper.rs:507`, `:511` ; `src/ai_work_07/nether.rs:440`, `:467` | `WorkMemory.experience` (`src/ai_work_07/facts.rs:764`) — sommée au tick |
| work04 (tamisier) | `src/ai_work_04/sifter.rs:312` | `Scene.experience` (`src/ai_work_04/facts.rs:66`) — sommée au tick |
| work04 (fondeur) | `src/ai_work_04/smelter.rs:693`, `:785` | idem |
| work04 (scierie) | **aucun produisible** : la machine lit `CraftFacts`, qui ne porte pas d'expérience (doc `src/ai/worker.rs:1931-1933`) | — |
| work05 (tailleur, fondeur de pierre) | **aucune XP produite** ; `tick_with` jette les scènes internes (`src/ai_work_05/trade_ai.rs:196-208`) avant tout retour | — |
| pupil | `src/ai_work_05/pupil.rs:460` (`xp: lesson_xp(true, facts.teaching)`) | `PupilAsk::PayLesson` (champ `xp`, `src/ai_work_05/pupil.rs:143-145`) poussé dans `asks` (`:163`) — abandonné |
| guard | `src/entity_ai/guard.rs:327` (`scene.experience += 1.0`) | `Scene.experience` (`src/entity_ai/guard.rs:149`) — sommée au tick |
| training | `src/entity_ai/training.rs:199`, `:208`, `:210`, `:277`, `:324` | `Scene.experience` (`src/entity_ai/training.rs:105`) — sommée au tick (`:210` est un site de plus que le brief) |
| concrete | **aucune XP produite** ; ordres `ConcreteAct` poussés aux `src/ai_work_13/concrete_mixer.rs:233`, `:247`, `:267-281` | `scene.acts` (`src/ai_work_13/facts.rs:263`) — abandonné |
| study | **aucune XP de métier produite** ; `Effect::Study` porte le jet `tryLevelUpIntelligence` (`src/ai_study/mod.rs:244-256`), poussé aux `:450`, `:460` | `outcome.effects` (`src/ai_study/mod.rs:271`) — abandonné |
| quarrier | **aucune XP produite** ; ordres `Act` poussés aux `src/quarrier/mod.rs:435-697` | `scene.acts` (`src/quarrier/facts.rs:212`) — abandonné |
| repli (composteur) | `src/ai/composter.rs:340`, `:373` (`scene.experience += BASE_XP_GAIN`) | la scène commune elle-même — rien à sommer |
| repli (constructeur) | **aucun site `experience`** dans `src/ai/builder.rs` | — |

Champs de scène confirmés au passage : les scènes `edu` (`src/ai_work_06/facts.rs:378`),
`service` (`src/ai_work_12/facts.rs:633`), `study` (`src/ai_study/facts.rs:277`), `concrete`
(`src/ai_work_13/facts.rs:263`), `quarrier` (`src/quarrier/facts.rs:212`), `pupil`
(`src/ai_work_05/facts.rs:229`) et `work03` (`src/ai_work_03/facts.rs:530`) portent des
effets/demandes/actions mais **aucun champ `experience`** : pour ces métiers, l'XP ne peut
remonter que si la branche lit leurs effets — ce qu'elle ne fait pas.

## 3. Ce qui ne peut pas être produit aujourd'hui

### 3.1 `GoalAnswers::mined` et `::transferred` (branche `agri`)

Champs déclarés à `src/ai_work_08/facts.rs:229` (`mined`) et `:232` (`transferred`) ; le
tableau doc qui les définit est à `:215-216`. Les deux seuls sites d'appel dans
`JobAi` passent **la réponse par défaut** (tout à `false`) :

- branche `agri` : `src/ai/worker.rs:1774` — `GoalAnswers::default()` ;
- `tick_agri` (second site) : `src/ai/worker.rs:2085` — `GoalAnswers::default()`.

Conséquences mesurées dans le module : avec `mined = false`, le fleuriste refuse avant de
produire quoi que ce soit (`src/ai_work_08/florist.rs:476-478`, refus `MiningIncomplete`),
donc `florist.rs:491` n'est **jamais atteint via `JobAi::tick`** — l'XP du fleuriste n'est
pas seulement jetée, elle n'est pas produite. Avec `transferred = false`, les branches de
vidage/prise aux coffres restent bloquées (`src/ai_work_08/florist.rs:730`, `:749`).

Ce qui manque pour les produire, et où c'en est :

- **Casser un bloc (`mined`) : l'API existe déjà.** `src/_audit/DEMANDES_API.md:185` (retiré
  D2) liste `LevelRef::destroy_block(drop, tool)` ; côté SDK, la déclaration est
  `level_destroy_block` à
  `.horizon/sdk/api/crates/horizon-mod-vocab/src/host/levels.rs:995` et la signature
  générée `destroy_block(self, host, pos, drop, tool, collect)` à
  `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated_host.rs:2241`.
  Le mur n'est donc pas l'API : c'est qu'**aucun appelant ne câblera** `destroy_block` →
  `GoalAnswers { mined: true }` tant que `src/ai/worker.rs` passe `default()`.
- **Lire un conteneur (`transferred`) : demande n°31, non servie.**
  `src/_audit/DEMANDES_API.md:168` demande `fn block_entity_slots(...)` (tous les slots
  d'un conteneur de hutte) ; le plus proche est `BlockEntityRef::item_slot(host, index)`,
  un slot à indice connu, sans énumération. Sans les slots de la hutte, `transferred` ne
  peut pas devenir vrai. Voisine : l'inventaire du citoyen lui-même est la demande n°30
  (`src/_audit/DEMANDES_API.md:167`, `fn entity_inventory(...)`, absente).

### 3.2 `HealerFacts.patients` (branche `service`, guérisseur)

Champ `patients` à `src/ai_work_12/facts.rs:373` (avec `sick_nearby` à `:371`) ; ce sont les
champs que le guérisseur lit (`src/ai_work_12/healer.rs:130`, `:133`). Rien ne les remplit :
la scène de la branche est construite sur les faits de la scène commune
(`src/ai/worker.rs:1903`), qui ne portent ni dossier d'hôpital ni scan de malades.

- **Découvrir les malades** : demande n°32 (`src/_audit/DEMANDES_API.md:139`, scan
  d'entités dans un rayon) — verdict « partiel » : `LevelRef::entities_in` rend une boîte
  AABB sans rayon ni filtre ; il manque le scan nommé par le port.
- **La liste des patients** (`hospital.getPatients()`, doc du champ
  `src/ai_work_12/facts.rs:372`) : c'est un état de colonie/hôpital, dont la demande de
  cadre est le n°24 « tick de colonie » (`src/_audit/DEMANDES_API.md:161`) — **hors liste :
  absent**. Le brief du ticket rattachait `patients` au n°24 ; la re-mesure précise : le
  n°24 donnerait le cadre (une colonie, son tick), le n°32 la découverte des malades ;
  aucun des deux ne sert aujourd'hui les dossiers de patients.

Conséquence : `patients`/`sick_nearby` restent vides via le tick, le guérisseur n'a personne
à soigner, et ses cinq sites d'XP (`healer.rs:317`, `:368`, `:404`, `:440`, `:471`) sont
inatteignables par ce chemin — en plus d'être abandonnés s'ils étaient atteints.

## 4. Ce que la branche jette (conséquence en jeu)

Chaque ligne ci-dessous part d'un verdict du §1 ou du §2 ; « rien ne se passe » veut dire :
dans un tick conduit par `JobAi::tick`, l'ordre n'est exécuté ni par la branche ni — le tick
étant le seul appelant mesuré ici — par personne d'autre.

### Expérience produite mais non sommée

- **agri** — `AgriWork::Harvest.experience` (`florist.rs:491`) et, côté ramasseur, l'XP du
  fermier portée par `GatherScene` d'`ai_work_08` : le fermier, le pêcheur et le fleuriste
  ne gagnent **aucune expérience de métier** par le tick ; ils ne montent jamais de niveau.
  Le fleuriste est doublement bloqué (§3.1) : il ne cueille même pas la fleur.
- **edu** — `Effect::Taught { pupil_xp, teacher_xp }` (`teacher.rs:222`) et
  `Effect::Studied { xp }` (`researcher.rs:175`) abandonnés (`worker.rs:1862-1873` ne lit que
  `outcome.state`) : l'élève n'apprend rien (intelligence inchangée), l'instituteur ne gagne
  pas son XP d'enseignement, le chercheur n'avance pas sa recherche.
- **service** — `Treated.xp` (`healer.rs:317`, `:368`, `:404`), `HealedPlayer/Remote.xp`
  (`:440`, `:471`), `Drained.xp` (`enchanter.rs:313`) abandonnés : guérisseur et enchanteur
  ne gagnent aucune XP de métier. Le `Dug.xp` du croque-mort (`undertaker.rs:251`) est une
  XP de **Force** (`mod.rs:508-514`), elle aussi abandonnée : même la compétence de creusage
  ne monte pas.
- **pupil** — `PupilAsk::PayLesson { xp }` (`pupil.rs:460`) abandonné : l'écolier ne paie pas
  sa leçon et ne reçoit pas son XP.
- **work03** — l'XP de 5 points que Java crédite à l'extraction (`state.rs:242-243`) n'a
  aucun site Rust : les métiers du four (`work03`) ne gagnent rien à sortir leurs produits.
- **work04, bras scierie** — `ai.tick(&scene.facts.job)` abandonné (`worker.rs:1956-1958`) :
  la scierie ne gagne pas d'XP du tout, quand le tamisier et le fondeur gagnent la leur
  (`:1943`, `:1954`).

### Effets produits mais non lus (l'ordre ne se fait pas)

- **edu** (`outcome.effects`, `src/ai_work_06/mod.rs:431`) : aucune leçon donnée, aucune
  recherche étudiée — l'école et le laboratoire sont inertes via le tick.
- **service** (`outcome.effects`, `src/ai_work_12/mod.rs:556`) : le guérisseur ne soigne,
  ne cure et ne remet 10 points de vie à personne ; l'enchanteur ne draine ni livre ni
  mana ; le croque-mort ne creuse, n'exhume et ne ressuscite personne. Une branche qui jette
  les effets ne soigne, ne sert, ni ne pose rien — ici, littéralement.
- **trade, charge utile** — seul `effect.xp()` est lu (`worker.rs:1814-1815`) :
  `FeedInPlace`, `ServePortion`, `ServePlayer` (`src/ai_work_11/mod.rs:255-282`) ne sont
  exécutés par personne. Le cuisinier est **payé sans servir** : l'XP monte, la nourriture
  ne quitte pas son inventaire, le citoyen servi garde sa faim.
- **concrete** (`scene.acts`, `src/ai_work_13/facts.rs:263`) : la poudre n'est jamais posée,
  le bloc jamais miné ni livré — le malaxeur à béton ne produit rien en jeu.
- **study** (`outcome.effects`, `src/ai_study/mod.rs:271`) : l'item d'étude n'est ni pris ni
  consommé, le jet d'intelligence (`Effect::Study`) n'a jamais lieu, la saturation ne baisse
  pas — l'étudiant ne progresse pas.
- **quarrier** (`scene.acts`, `src/quarrier/facts.rs:212`) : aucun bloc miné, aucune
  commande de matériaux créée, aucun ordre de travail retiré — la carrière ne creuse pas.
- **work03** (`scene.action`, `src/ai_work_03/facts.rs:530`) : marches, extractions et
  commandes de four ne sont exécutées par personne — les fondeurs de `work03` restent devant
  leur four.
- **work05** — `tick_with` abandonne les machines internes (`trade_ai.rs:198`, `:203`) :
  tailleur de pierre et fondeur de pierre ne fabriquent rien via ce chemin.
- **guard** — après `ai.tick(&mut guard_scene)` (`worker.rs:1981`), seuls l'expérience et
  l'état sont lus : `walked_to`, `regenerating`, `speed_effect`, `glowing`, `helping`
  (`src/entity_ai/guard.rs:151-159`) sont abandonnés. Le garde gagne son XP de combat
  sans marcher à sa patrouille, sans se régénérer et sans briller — il monte en compétence
  sur place.
- **work04, bras tamisier/fondeur** — `let _ = machine.tick(&mut work04_scene)` : l'XP est
  sauvée, mais la décision de la machine (produire, extraire) est abandonnée : le tamisier
  et le fondeur gagnent de l'expérience sur des actions que personne ne fait.

### Mémoire jetée (17 branches)

Pour herd, agri, gather, work03, edu, production, craft, service, work07, work04, work05,
guard, training, concrete, study, pupil, quarrier : la scène est reconstruite à neuf à
chaque tick (`ai.scene(...)` ligne +1 de chaque plage du §1). En jeu :

- les compteurs de progression repartent à zéro à chaque tick (avancement du malaxeur,
  temps assis de l'élève, progrès de carrière, mémoire de patrouille du garde) : seuls les
  gestes tenables en un tick peuvent aboutir, tout ce qui demande plusieurs ticks de
  mémoire interne ne converge jamais ;
- `production`, `craft`, `work07`, `gather`, `herd` somment l'XP du tick mais perdent le
  reste de leur mémoire (positions de travail, compteurs d'actions avant vidage) : le métier
  est payé, mais il repart de zéro à chaque tick — pas de double comptage d'XP, puisque la
  scène est fraîche, mais pas de continuité non plus ;
- `pupil` reconstruit en plus des faits par défaut à chaque tick (`worker.rs:2030-2031`) :
  même sans mémoire de scène conservée, l'écolier repart d'une feuille vierge.

Seules `trade` (`worker.rs:1802`, `:1817`) et `work` (`:1830`, `:1840`) gardent leur scène
d'un tick à l'autre ; le repli garde la sienne par construction (`:2056`). Aucune branche ne
recopie sa mémoire dans `scene.memory` de la scène commune : un lecteur de la scène commune
(télémétrie, sauvegarde) ne voit jamais la mémoire des métiers délégants.

### Le repli, pour contraste

Le composteur écrit son XP directement dans la scène commune
(`src/ai/composter.rs:340`, `:373`) et sa mémoire y reste : c'est la seule branche où
expérience, mémoire et actions arrivent au même endroit sans perte — le constructeur, lui,
n'a aucun site d'XP (`src/ai/builder.rs` : zéro occurrence `experience`), donc rien à
sommer ni à perdre de ce côté-là.
