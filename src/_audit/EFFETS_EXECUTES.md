# EFFETS_EXECUTES — consommateur et primitive de chaque variant d'effet de métier

Base mesurée : `18323e40bb36` (arbre d'intégration du 12/12/2026). Chaque
`fichier:ligne` ci-dessous a été grepé le jour sur cet arbre ; aucun verdict
n'est recopié de `EFFETS_PAYLOAD.md` (ce fichier ne reprend ni ses colonnes
`porte tout`/`manque`, ni ses lignes Java).

## SDK non mesurée — à lire avant la colonne 6

Le lien `.horizon` de ce worktree est pendant dans le conteneur :
`readlink .horizon` rend `/home/zaccou/opencode-server/workspace/port-minecolonies/.horizon`,
chemin absent (`ls .horizon/sdk/api/crates/horizon-mod-vocab/src/host/` :
`No such file or directory`). La colonne « primitive SDK » vaut donc
`non mesuree` sur les 76 lignes, et aucun verdict `api-absente` n'est conclu
sur un souvenir : quand le lien sera lisible, cette colonne se remesure dans
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`.

## Définitions mesurées

- **Produit en production** : construction `Enum::Variant` hors `#[cfg(test)]`
  (fichiers `tests.rs`/`*_tests.rs` exclus, sections `#[cfg(test)]` exclues).
  Un seul site est cité par ligne (le premier) ; les sites multiples existent
  pour plusieurs variants.
- **Consommé aujourd'hui** : lu en code de production par l'appelant du tick
  (`JobAi::tick`, `src/ai/worker.rs`), hors tests. Une méthode définie dans le
  module producteur (`xp()`, `awarded()`, `java()`) ne compte que si un
  appelant de production l'appelle : `grep -rn '\.awarded\(\)' src` ne rend
  que 6 appels, tous en tests (`src/ai_work_12/tests.rs:663,683,710,739`,
  `src/ai_work_12/facts.rs:738,773`) — `awarded()` n'est donc pas un
  consommateur. `grep -rn 'fn execute_effect\|fn apply_effect\|EffectExecutor' src`
  rend **zéro**.
- Le grep `\.effects` seul sous-compte les consommateurs : aux deux sommes de
  `src/ai/worker.rs:1999` et `:2471` s'ajoutent le singulier
  `outcome.effect` de `src/ai_work_11` (`src/ai/worker.rs:1883-1884`) et le
  champ `outcome.works` de `src/ai_work_08` (`src/ai/worker.rs:2453-2455`).
- Jetés par la branche du tick (seul `outcome.state` est lu ensuite) :
  `TradeAction` `src/ai/worker.rs:1919-1929`, `ConcreteAct`
  `src/ai/worker.rs:2109-2119`, `PupilAsk` `src/ai/worker.rs:2133-2145`.
  Le `Outcome` commun rendu par `JobAi::tick` n'a que trois champs
  (`src/ai/worker.rs:765-772`) : aucun effet ne le traverse.

## Périmètre mesuré (rien d'autre)

| Enum | Déclaration | Porteur dans l'outcome |
| --- | --- | --- |
| `ai_work_06::Effect` | `src/ai_work_06/mod.rs:350` | `effects` `src/ai_work_06/mod.rs:431` |
| `ai_work_12::Effect` | `src/ai_work_12/mod.rs:346` | `effects` `src/ai_work_12/mod.rs:581` |
| `ai_work_03::TradeAction` | `src/ai_work_03/state.rs:238` | `action` `src/ai_work_03/state.rs:362` |
| `ai_work_13::ConcreteAct` | `src/ai_work_13/facts.rs:204` | `acts` `src/ai_work_13/facts.rs:263` |
| `ai_work_05::PupilAsk` | `src/ai_work_05/pupil.rs:102` | `asks` `src/ai_work_05/pupil.rs:163` |
| `ai_work_11::Effect` | `src/ai_work_11/mod.rs:245` | `effect` `src/ai_work_11/mod.rs:380` |
| `ai_work_08::AgriWork` | `src/ai_work_08/state.rs:265` | `works` `src/ai_work_08/state.rs:315` |

`ai_work_01` est traité en fin de fichier : mesuré, il n'émet aucun variant.

## Table — une ligne par variant (76)

| variant | declare (fichier:ligne) | produit en production (fichier:ligne, ou aucune) | consomme aujourd hui (fichier:ligne, ou personne) | ce que le joueur voit | primitive SDK qui pourrait l executer (fichier:ligne du catalogue .horizon/sdk/api/crates/horizon-mod-vocab/src/host/) | verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `ai_work_06::Effect::Studied` | `src/ai_work_06/mod.rs:354` | `src/ai_work_06/researcher.rs:174` | `src/ai/worker.rs:2473` (xp seul ; le champ research n'est pas appliqué) | le chercheur gagne de l'XP, la recherche portée avance | non mesuree | xp seulement |
| `ai_work_06::Effect::RequestPaper` | `src/ai_work_06/mod.rs:363` | `src/ai_work_06/teacher.rs:119` | personne | une requête de papier se crée à l'école | non mesuree | personne |
| `ai_work_06::Effect::FetchPaper` | `src/ai_work_06/mod.rs:369` | `src/ai_work_06/teacher.rs:133` | personne | le professeur prend du papier dans un coffre | non mesuree | personne |
| `ai_work_06::Effect::Sit` | `src/ai_work_06/mod.rs:374` | `src/ai_work_06/teacher.rs:189` | personne | le professeur s'assied (un siège apparaît) | non mesuree | personne |
| `ai_work_06::Effect::GivePaper` | `src/ai_work_06/mod.rs:383` | `src/ai_work_06/teacher.rs:207` | personne | l'élève reçoit une feuille de papier | non mesuree | personne |
| `ai_work_06::Effect::Taught` | `src/ai_work_06/mod.rs:390` | `src/ai_work_06/teacher.rs:219` | `src/ai/worker.rs:2474-2475` (teacher_xp seul ; pupil_xp non versé ici) | l'élève gagne en Intelligence, le professeur en XP | non mesuree | xp seulement |
| `ai_work_12::Effect::Say` | `src/ai_work_12/mod.rs:349` | `src/ai_work_12/enchanter.rs:172` | personne | un message traduit s'affiche au joueur | non mesuree | personne |
| `ai_work_12::Effect::ActionsDone` | `src/ai_work_12/mod.rs:355` | `src/ai_work_12/enchanter.rs:243` | personne | le compteur d'actions avance, un vidage de sac se prépare | non mesuree | personne |
| `ai_work_12::Effect::EmptyMainHand` | `src/ai_work_12/mod.rs:361` | `src/ai_work_12/enchanter.rs:107` | personne | la main principale du citoyen se vide | non mesuree | personne |
| `ai_work_12::Effect::Crafted` | `src/ai_work_12/mod.rs:365` | `src/ai_work_12/enchanter.rs:127` | personne | la table d'atelier passe à l'étape suivante | non mesuree | personne |
| `ai_work_12::Effect::RequestItem` | `src/ai_work_12/mod.rs:371` | `src/ai_work_12/enchanter.rs:158` | personne | une demande d'objet est créée | non mesuree | personne |
| `ai_work_12::Effect::FetchItem` | `src/ai_work_12/mod.rs:379` | `src/ai_work_12/enchanter.rs:150` | personne | le citoyen va chercher l'objet demandé | non mesuree | personne |
| `ai_work_12::Effect::SetDrainTarget` | `src/ai_work_12/mod.rs:386` | `src/ai_work_12/enchanter.rs:201` | personne | la station à drainer est désignée | non mesuree | personne |
| `ai_work_12::Effect::MarkStationGathered` | `src/ai_work_12/mod.rs:391` | `src/ai_work_12/enchanter.rs:352` | personne | la station est marquée comme ayant donné | non mesuree | personne |
| `ai_work_12::Effect::DropStation` | `src/ai_work_12/mod.rs:396` | `src/ai_work_12/enchanter.rs:264` | personne | la station disparue est retirée de la hutte | non mesuree | personne |
| `ai_work_12::Effect::Enchanted` | `src/ai_work_12/mod.rs:402` | `src/ai_work_12/enchanter.rs:240` | personne | l'objet est enchanté, la mana baisse | non mesuree | personne |
| `ai_work_12::Effect::Drained` | `src/ai_work_12/mod.rs:407` | `src/ai_work_12/enchanter.rs:312` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:554-557` | un livre est dépensé, la mana monte | non mesuree | xp seulement |
| `ai_work_12::Effect::CreatePatientFile` | `src/ai_work_12/mod.rs:417` | `src/ai_work_12/healer.rs:131` | personne | un dossier patient est ouvert à l'hôpital | non mesuree | personne |
| `ai_work_12::Effect::DropPatientFile` | `src/ai_work_12/mod.rs:422` | `src/ai_work_12/healer.rs:136` | personne | le dossier patient est retiré | non mesuree | personne |
| `ai_work_12::Effect::SetPatientState` | `src/ai_work_12/mod.rs:427` | `src/ai_work_12/healer.rs:190` | personne | l'état du dossier patient change | non mesuree | personne |
| `ai_work_12::Effect::RequestCure` | `src/ai_work_12/mod.rs:434` | `src/ai_work_12/healer.rs:281` | personne | une demande du remède est créée | non mesuree | personne |
| `ai_work_12::Effect::GiveCure` | `src/ai_work_12/mod.rs:442` | `src/ai_work_12/healer.rs:356` | personne | le patient reçoit le remède | non mesuree | personne |
| `ai_work_12::Effect::CureDisease` | `src/ai_work_12/mod.rs:452` | `src/ai_work_12/healer.rs:406` | personne | le patient est guéri de sa maladie | non mesuree | personne |
| `ai_work_12::Effect::Treated` | `src/ai_work_12/mod.rs:462` | `src/ai_work_12/healer.rs:315` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:555-557` | la maladie est comptée traitée, XP au soigneur (aucun PV rendu) | non mesuree | xp seulement |
| `ai_work_12::Effect::HealedTen` | `src/ai_work_12/mod.rs:471` | `src/ai_work_12/healer.rs:314` | personne | le patient sans maladie regagne 10 PV | non mesuree | personne |
| `ai_work_12::Effect::HealedPlayer` | `src/ai_work_12/mod.rs:477` | `src/ai_work_12/healer.rs:437` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:556-557` | le joueur regagne des PV | non mesuree | xp seulement |
| `ai_work_12::Effect::HealedRemote` | `src/ai_work_12/mod.rs:487` | `src/ai_work_12/healer.rs:468` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:556-557` | le citoyen à distance regagne des PV | non mesuree | xp seulement |
| `ai_work_12::Effect::ClearCurrentGrave` | `src/ai_work_12/mod.rs:497` | `src/ai_work_12/undertaker.rs:164` | personne | la tombe en cours est effacée | non mesuree | personne |
| `ai_work_12::Effect::KeepGraveData` | `src/ai_work_12/mod.rs:499` | `src/ai_work_12/undertaker.rs:253` | personne | la tombe creusée est gardée en mémoire | non mesuree | personne |
| `ai_work_12::Effect::ForgetGraveData` | `src/ai_work_12/mod.rs:501` | `src/ai_work_12/undertaker.rs:288` | personne | les données de la tombe sont oubliées | non mesuree | personne |
| `ai_work_12::Effect::EmptiedGrave` | `src/ai_work_12/mod.rs:504` | `src/ai_work_12/undertaker.rs:216` | personne | le contenu de la tombe passe au croque-mort | non mesuree | personne |
| `ai_work_12::Effect::Dug` | `src/ai_work_12/mod.rs:510` | `src/ai_work_12/undertaker.rs:251` | personne (`xp()` rend 0,0 exprès `src/ai_work_12/mod.rs:559` ; son xp de Force ne passe que par `awarded()`, sans appelant de production) | la tombe est cassée, XP de Force | non mesuree | personne |
| `ai_work_12::Effect::Resurrected` | `src/ai_work_12/mod.rs:517` | `src/ai_work_12/undertaker.rs:287` | personne | le citoyen revient à la vie | non mesuree | personne |
| `ai_work_12::Effect::Buried` | `src/ai_work_12/mod.rs:522` | `src/ai_work_12/undertaker.rs:330` | personne | le citoyen est enterré à la tombe | non mesuree | personne |
| `ai_work_12::Effect::TotemBurned` | `src/ai_work_12/mod.rs:527` | `src/ai_work_12/undertaker.rs:280` | personne | le totem est consumé, un son est joué | non mesuree | personne |
| `ai_work_12::Effect::DumpInventory` | `src/ai_work_12/mod.rs:530` | `src/ai_work_12/undertaker.rs:332` | personne | le sac du croque-mort sera vidé au coffre | non mesuree | personne |
| `ai_work_12::Effect::Wander` | `src/ai_work_12/mod.rs:532` | `src/ai_work_12/undertaker.rs:176` | personne | le citoyen flâne dans un rayon de 10 blocs | non mesuree | personne |
| `ai_work_12::Effect::WalkToHut` | `src/ai_work_12/mod.rs:537` | `src/ai_work_12/undertaker.rs:181` | personne | le citoyen rentre à sa hutte | non mesuree | personne |
| `ai_work_03::TradeAction::WalkToFurnace` | `src/ai_work_03/state.rs:240` | `src/ai_work_03/smelter.rs:324` | personne | le fondeur marche jusqu'au four | non mesuree | personne |
| `ai_work_03::TradeAction::ExtractProduct` | `src/ai_work_03/state.rs:244` | `src/ai_work_03/smelter.rs:335` | personne | le produit cuit sort du four | non mesuree | personne |
| `ai_work_03::TradeAction::ExtractUnrelated` | `src/ai_work_03/state.rs:254` | `src/ai_work_03/smelter.rs:397` | personne | l'objet étranger sort du four | non mesuree | personne |
| `ai_work_03::TradeAction::TransferFuel` | `src/ai_work_03/state.rs:264` | `src/ai_work_03/smelter.rs:562` | personne | du carburant entre dans le four | non mesuree | personne |
| `ai_work_03::TradeAction::TransferSmeltable` | `src/ai_work_03/state.rs:272` | `src/ai_work_03/smelter.rs:498` | personne | la matière à cuire entre dans le four | non mesuree | personne |
| `ai_work_03::TradeAction::RequestFuel` | `src/ai_work_03/state.rs:280` | `src/ai_work_03/smelter.rs:93` | personne | une demande de carburant est créée | non mesuree | personne |
| `ai_work_03::TradeAction::RequestSmeltable` | `src/ai_work_03/state.rs:291` | `src/ai_work_03/smelter.rs:458` | personne | le fondeur va chercher la matière à cuire | non mesuree | personne |
| `ai_work_03::TradeAction::AccelerateFurnaces` | `src/ai_work_03/state.rs:301` | `src/ai_work_03/smelter.rs:126` | personne | les fours cuisent plus vite | non mesuree | personne |
| `ai_work_03::TradeAction::ForgetFurnace` | `src/ai_work_03/state.rs:310` | `src/ai_work_03/smelter.rs:166` | personne | le four invalide est oublié par la hutte | non mesuree | personne |
| `ai_work_03::TradeAction::HitFurnace` | `src/ai_work_03/state.rs:312` | aucune (tests seuls : `src/ai_work_03/state.rs:555`, `src/ai_work_03/facts.rs:698`) | personne | le fondeur frappe le four avec son outil | non mesuree | personne |
| `ai_work_13::ConcreteAct::PlacedPowder` | `src/ai_work_13/facts.rs:207` | `src/ai_work_13/concrete_mixer.rs:233` | personne | un bloc de béton est posé | non mesuree | personne |
| `ai_work_13::ConcreteAct::ResetActionsDone` | `src/ai_work_13/facts.rs:216` | `src/ai_work_13/concrete_mixer.rs:247` | personne | le compteur d'actions retombe à zéro | non mesuree | personne |
| `ai_work_13::ConcreteAct::MinedBlock` | `src/ai_work_13/facts.rs:218` | `src/ai_work_13/concrete_mixer.rs:267` | personne | le bloc à miner est cassé | non mesuree | personne |
| `ai_work_13::ConcreteAct::CountedCrafted` | `src/ai_work_13/facts.rs:223` | `src/ai_work_13/concrete_mixer.rs:269` | personne | la statistique de fabrication augmente | non mesuree | personne |
| `ai_work_13::ConcreteAct::Delivered` | `src/ai_work_13/facts.rs:228` | `src/ai_work_13/concrete_mixer.rs:275` | personne | le bloc est livré à la requête en cours | non mesuree | personne |
| `ai_work_13::ConcreteAct::CraftCounterIncremented` | `src/ai_work_13/facts.rs:233` | `src/ai_work_13/concrete_mixer.rs:277` | personne | le compteur de fabrication avance | non mesuree | personne |
| `ai_work_13::ConcreteAct::Finalized` | `src/ai_work_13/facts.rs:239` | `src/ai_work_13/concrete_mixer.rs:281` | personne | la fabrication de béton se termine, les poches se vident | non mesuree | personne |
| `ai_work_13::ConcreteAct::NeedsPowder` | `src/ai_work_13/facts.rs:242` | `src/ai_work_13/concrete_mixer.rs:215` | personne | une demande de poudre de béton est créée | non mesuree | personne |
| `ai_work_05::PupilAsk::WalkToBuilding` | `src/ai_work_05/pupil.rs:104` | `src/ai_work_05/pupil.rs:377` | personne | l'écolier marche jusqu'à l'école | non mesuree | personne |
| `ai_work_05::PupilAsk::WalkToSeat` | `src/ai_work_05/pupil.rs:106` | `src/ai_work_05/pupil.rs:404` | personne | l'écolier va jusqu'à son siège | non mesuree | personne |
| `ai_work_05::PupilAsk::Wander` | `src/ai_work_05/pupil.rs:109` | `src/ai_work_05/pupil.rs:363` | personne | l'écolier flâne dans l'école | non mesuree | personne |
| `ai_work_05::PupilAsk::Sit` | `src/ai_work_05/pupil.rs:117` | `src/ai_work_05/pupil.rs:423` | personne | l'écolier s'assied pour la leçon | non mesuree | personne |
| `ai_work_05::PupilAsk::StandUp` | `src/ai_work_05/pupil.rs:124` | `src/ai_work_05/pupil.rs:453` | personne | l'écolier se lève | non mesuree | personne |
| `ai_work_05::PupilAsk::HoldItem` | `src/ai_work_05/pupil.rs:126` | `src/ai_work_05/pupil.rs:431` | personne | l'écolier tient une feuille en main | non mesuree | personne |
| `ai_work_05::PupilAsk::EmptyHand` | `src/ai_work_05/pupil.rs:128` | `src/ai_work_05/pupil.rs:437` | personne | la main de l'écolier se vide | non mesuree | personne |
| `ai_work_05::PupilAsk::Particle` | `src/ai_work_05/pupil.rs:131` | `src/ai_work_05/pupil.rs:432` | personne | des particules tournent au-dessus de l'écolier | non mesuree | personne |
| `ai_work_05::PupilAsk::ConsumePaper` | `src/ai_work_05/pupil.rs:139` | `src/ai_work_05/pupil.rs:458` | personne | une feuille est consommée | non mesuree | personne |
| `ai_work_05::PupilAsk::PayLesson` | `src/ai_work_05/pupil.rs:143` | `src/ai_work_05/pupil.rs:459` | personne (l'XP d'Intelligence n'est versée nulle part : la branche `pupil` ne lit que `outcome.state`, `src/ai/worker.rs:2137-2140`) | l'écolier gagne de l'Intelligence | non mesuree | personne |
| `ai_work_05::PupilAsk::DecreaseSaturation` | `src/ai_work_05/pupil.rs:148` | `src/ai_work_05/pupil.rs:466` | personne | l'écolier a un peu plus faim | non mesuree | personne |
| `ai_work_05::PupilAsk::ForgetCarpet` | `src/ai_work_05/pupil.rs:151` | `src/ai_work_05/pupil.rs:327` | personne | le tapis invalide est oublié par l'école | non mesuree | personne |
| `ai_work_05::PupilAsk::Complaint` | `src/ai_work_05/pupil.rs:154` | `src/ai_work_05/pupil.rs:341` | personne | un message de plainte s'affiche au joueur | non mesuree | personne |
| `ai_work_11::Effect::FeedInPlace` | `src/ai_work_11/mod.rs:258` | `src/ai_work_11/cook.rs:611` | personne (`xp()` rend 0,0 exprès `src/ai_work_11/mod.rs:300`) | le citoyen mange sur place, sa saturation monte | non mesuree | personne |
| `ai_work_11::Effect::ServePortion` | `src/ai_work_11/mod.rs:269` | `src/ai_work_11/cook.rs:637` | `src/ai/worker.rs:1883-1884` via `xp()` `src/ai_work_11/mod.rs:301` | le citoyen reçoit de la nourriture servie | non mesuree | xp seulement |
| `ai_work_11::Effect::ServePlayer` | `src/ai_work_11/mod.rs:282` | `src/ai_work_11/cook.rs:700` | `src/ai/worker.rs:1883-1884` via `xp()` `src/ai_work_11/mod.rs:301` | le joueur reçoit de la nourriture | non mesuree | xp seulement |
| `ai_work_08::AgriWork::RequestCompost` | `src/ai_work_08/state.rs:268` | `src/ai_work_08/florist.rs:328` | personne | une demande de compost est créée | non mesuree | personne |
| `ai_work_08::AgriWork::Compost` | `src/ai_work_08/state.rs:274` | `src/ai_work_08/florist.rs:440` | personne | la terre est compostée, une fleur pousse | non mesuree | personne |
| `ai_work_08::AgriWork::Harvest` | `src/ai_work_08/state.rs:285` | `src/ai_work_08/florist.rs:489` | `src/ai/worker.rs:2454-2455` | la fleur est cueillie | non mesuree | xp seulement |
| `ai_work_08::AgriWork::RemovePlantableGround` | `src/ai_work_08/state.rs:295` | `src/ai_work_08/florist.rs:358` | personne | la terre invalide est oubliée par la hutte | non mesuree | personne |

## `ai_work_01` — mesuré : zéro variant d'effet

Le grep imposé (`pub enum .*Effect|.*Work|.*Action`) ne rend dans
`ai_work_01` que `WorkState` (`src/ai_work_01/state.rs:43`) et `WorkRefusal`
(`src/ai_work_01/state.rs:181`) : ce sont l'état et le refus de la machine, pas
des ordres. Leur porteur `WorkOutcome` (`src/ai_work_01/state.rs:303`) n'a que
trois champs (`state` `:305`, `fired` `:307`, `refusal` `:309`) et
`WorkAi::tick` (`src/ai_work_01/mod.rs:333-341`) ne produit aucun `effects`.
Les deux seules grandeurs émises par ce module ne sont pas des variants :
`WorkMemory.experience` (`src/ai_work_01/state.rs:369`), écrite
`src/ai_work_01/brewing.rs:999` et `:1011`, est sommée puis remise à zéro par
l'appelant (`src/ai/worker.rs:1907-1908`) — xp consommée, hors table ;
`memory.accelerate` (`src/ai_work_01/state.rs:394`, struct
`Acceleration` `:343`), écrite `src/ai_work_01/brewing.rs:1122` et
`src/ai_work_01/furnace.rs:683`, n'est lue par aucun appelant de production
(la branche `work` ne lit que `outcome.state` et l'expérience,
`src/ai/worker.rs:1903-1912`) — personne, hors table.

## Compte par verdict (76 variants)

- **execute : 0** — aucun variant n'est appliqué au monde en production ;
  les 9 ci-dessous ne font passer que de l'XP.
- **xp seulement : 9** — `Studied`, `Taught` (06) ; `Drained`, `Treated`,
  `HealedPlayer`, `HealedRemote` (12) ; `ServePortion`, `ServePlayer` (11) ;
  `Harvest` (08).
- **personne : 67** — les 76 moins les 9, `HitFurnace` compris (jamais
  produit en production : constructions en tests seuls, `src/ai_work_03/state.rs:555`
  et `src/ai_work_03/facts.rs:698`, sections ouvertes à `:423` et `:591`).
- **api-absente : 0** — non conclu : la colonne SDK est `non mesuree`
  (lien `.horizon` pendant, voir l'en-tête), pas `api-absente`.

Production, à part : 75 variants sur 76 sont construits en production ;
`TradeAction::HitFurnace` est le seul « aucune ».

## Premier exécuteur recommandé

Prendre d'abord le paquet `ai_work_12::Effect` : c'est le plus gros (32 des
76 variants, déclaration `src/ai_work_12/mod.rs:346`), et son canal est le
seul déjà branché de bout en bout — la boucle qui lit `outcome.effects`
existe en production (`src/ai/worker.rs:1999-2000`) et ne fait aujourd'hui
que sommer `xp()` ; un exécuteur posé dans cette même boucle hérite du
branchement sans toucher aux machines. Plusieurs de ses variants sont de
pure comptabilité interne (dossiers patient `src/ai_work_12/mod.rs:417-432`,
marquage des stations `:391-399`) et n'exigent aucune primitive de monde.
Limite honnête : la primitive SDK « la plus sûre » ne peut pas être nommée
ici, la colonne SDK étant `non mesuree` faute de lien `.horizon` lisible —
les variants de transfert et de soin (`GiveCure`, `HealedPlayer`,
`HealedRemote`, `EmptiedGrave`) restent à revalider contre le catalogue
`host/` avant d'écrire l'exécuteur.
