# EFFETS_EXECUTES — consommateur et primitive de chaque variant d'effet de métier

Base mesurée du tableau (T-0319) : `18323e40bb36` (arbre d'intégration du
12/12/2026). Colonne SDK remesurée le 12/12/2026 (T-0322, base `5b40f589`) :
chaque `fichier:ligne` ci-dessous a été grepé le jour sur ces arbres ; aucun
verdict n'est recopié de `EFFETS_PAYLOAD.md` (ce fichier ne reprend ni ses
colonnes `porte tout`/`manque`, ni ses lignes Java).

## Colonne SDK — lue le 12/12/2026 dans le catalogue de la session

Le catalogue du SDK est lisible **dans la session** à
`/workspace/port-minecolonies/.horizon/sdk/api/crates/horizon-mod-vocab/src/host/`
(49 fichiers, constaté par `ls` le 12/12/2026). Le lien `.horizon` du worktree
pointe un chemin absolu de l'hôte absent du conteneur : ne pas passer par lui,
passer par le chemin ci-dessus (constat de chemin, pas un état bloquant).
La colonne « primitive SDK » est remplie pour les **32 lignes
`ai_work_12::Effect`** seulement ; les 44 autres gardent `non mesuree`
(voir « Ce qui reste non mesure »). Recherche par famille
(`grep -n 'fn ' host/<domaine>.rs`), jamais par un mot.

Règle de classification appliquée aux 32 lignes :

- **aucune primitive nécessaire** : le geste Java ne mute que l'état propre du
  port (mémoire de métier, dossiers patients, listes de stations, demandes,
  compétences, statistiques) — aucun acces au monde vanilla ;
- **primitive nommée** : le geste touche le monde vanilla et chaque étape a un
  appel `host/` dont la signature prend les données du variant ; les
  résolutions connues de l'appelant seul (poignée d'entité du citoyen, position
  de la hutte, `LevelRef`, `BlockSide`) sont de la colle d'exécuteur, listée
  comme telle ;
- **api-absente** : une étape nécessaire n'a aucun appel `host/` — les voisins
  les plus proches sont nommés, avec la signature recopiée, et ce qui manque.
  Une primitive dont la signature ne prend pas la donnée que le variant porte
  est déclarée insuffisante, pas « disponible ».

Nommer une primitive ne prouve pas qu'on peut l'appeler : côté, droits et
signature sont recopiés à côté du nom, et aucun de ces 32 variants n'est
exécuté en production aujourd'hui (colonne « verdict » inchangée).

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
| `ai_work_12::Effect::Say` | `src/ai_work_12/mod.rs:349` | `src/ai_work_12/enchanter.rs:172` | personne | un message traduit s'affiche au joueur |  `api-absente` — voisins insuffisants : `player_tell` `host/players.rs:652` `fn player_tell(&mut self, player: PlayerRef, line: Text) -> Result<bool, TextFormError>` (destinataire `PlayerRef` réel ; le variant ne porte que la clé) ; `broadcast` `host/services.rs:211` `fn broadcast(&self, line: Text) -> Result<(), TextFormError>` (tout le serveur + log, ni source citoyen ni priorité `BLOCKING`). Manque : une file d'interactions de citoyen (`triggerInteraction(StandardInteraction, ChatPriority)` Java)  | personne |
| `ai_work_12::Effect::ActionsDone` | `src/ai_work_12/mod.rs:355` | `src/ai_work_12/enchanter.rs:243` | personne | le compteur d'actions avance, un vidage de sac se prépare |  `aucune primitive necessaire` — carnet : compteur `actions_done` `src/ai/facts.rs:321`, saturation `Needs.saturation` `src/citizens/needs.rs:205`  | personne |
| `ai_work_12::Effect::EmptyMainHand` | `src/ai_work_12/mod.rs:361` | `src/ai_work_12/enchanter.rs:107` | personne | la main principale du citoyen se vide |  `host/living.rs:545` `fn living_set_hand_item(&mut self, living: LivingRef, hand: Hand, stack: Option<ItemStack>) -> Result<bool, StackWriteError>` — la doc dit que `None` vide la main. Colle : `LivingRef` du citoyen, `Hand::Main`  | personne |
| `ai_work_12::Effect::Crafted` | `src/ai_work_12/mod.rs:365` | `src/ai_work_12/enchanter.rs:127` | personne | la table d'atelier passe à l'étape suivante |  `api-absente` — voisins lecture/client : `recipes_of_type` `host/recipes.rs:29` (lecture), `place_recipe` `host/recipes.rs:95` (livre de recettes client), `menu_click` `host/menus.rs:157` (menu client). Manque : une exécution de recette côté serveur pour un citoyen (consommer les entrées, produire la sortie). L'état seul est carnet : `CraftState` `src/ai_build/crafter.rs:75`  | personne |
| `ai_work_12::Effect::RequestItem` | `src/ai_work_12/mod.rs:371` | `src/ai_work_12/enchanter.rs:158` | personne | une demande d'objet est créée |  `aucune primitive necessaire` — carnet : `Request::new` `src/requests/request.rs:149`, `Queue::push` `src/requests/queue.rs:82`  | personne |
| `ai_work_12::Effect::FetchItem` | `src/ai_work_12/mod.rs:379` | `src/ai_work_12/enchanter.rs:150` | personne | le citoyen va chercher l'objet demandé |  `api-absente`, composition partielle — voisins nommés : marche `mob_move_to` `host/mobs.rs:312` `fn mob_move_to(&mut self, mob: MobRef, at: [f64; 3], speed: f64) -> bool` ; extraction du coffre de la hutte `container_extract_kind` `host/items.rs:445` `fn container_extract_kind(&mut self, at: BlockSide, resource: &ItemResource, amount: u64, tx: &Transaction) -> u64` (colle : `item_key` `host/items.rs:22`, `BlockSide` de la hutte). Manque : l'insertion dans l'inventaire du citoyen — `ItemPlace` `horizon-mod-vocab/src/block/item_place.rs:23` n'a aucune place citoyen  | personne |
| `ai_work_12::Effect::SetDrainTarget` | `src/ai_work_12/mod.rs:386` | `src/ai_work_12/enchanter.rs:201` | personne | la station à drainer est désignée |  `aucune primitive necessaire` — carnet : `memory.enchanter.drain_target` `src/ai_work_12/facts.rs:572`  | personne |
| `ai_work_12::Effect::MarkStationGathered` | `src/ai_work_12/mod.rs:391` | `src/ai_work_12/enchanter.rs:352` | personne | la station est marquée comme ayant donné |  `aucune primitive necessaire` — carnet : listes des stations `drain_stations`/`drainable` `src/ai_work_12/facts.rs:102-106`  | personne |
| `ai_work_12::Effect::DropStation` | `src/ai_work_12/mod.rs:396` | `src/ai_work_12/enchanter.rs:264` | personne | la station disparue est retirée de la hutte |  `aucune primitive necessaire` — carnet : listes des stations `drain_stations`/`drainable` `src/ai_work_12/facts.rs:102-106`  | personne |
| `ai_work_12::Effect::Enchanted` | `src/ai_work_12/mod.rs:402` | `src/ai_work_12/enchanter.rs:240` | personne | l'objet est enchanté, la mana baisse |  `api-absente` — voisin insuffisant : `item_resource_enchant_randomly` `host/items.rs:398` `fn item_resource_enchant_randomly(&mut self, stack: &ItemStack, level: LevelRef, power: i32, pool: &Identifier) -> Result<Option<ItemStack>, StackWriteError>` — le variant ne porte que `mana_spent` (ni stack, ni pool, ni level). Manque : la lecture du stack du citoyen et le couple level/pool. La baisse de mana est carnet : `increment` `src/citizen_handlers/skill.rs:157`  | personne |
| `ai_work_12::Effect::Drained` | `src/ai_work_12/mod.rs:407` | `src/ai_work_12/enchanter.rs:312` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:554-557` | un livre est dépensé, la mana monte |  `api-absente` pour le livre, carnet pour la mana — XP de métier déjà versé en production. Reste au-delà de l'XP : `book_spent` consomme le livre de l'inventaire du citoyen (voisin `game_extract` `host/items.rs:480` ; `ItemPlace` sans place citoyen) ; `mana_gain` est carnet : `increment` `src/citizen_handlers/skill.rs:157` sur `Skill::Mana` (`Skills` `src/entity/data.rs:159`)  | xp seulement |
| `ai_work_12::Effect::CreatePatientFile` | `src/ai_work_12/mod.rs:417` | `src/ai_work_12/healer.rs:131` | personne | un dossier patient est ouvert à l'hôpital |  `aucune primitive necessaire` — carnet : `HealerFacts.patients` `src/ai_work_12/facts.rs:373`, `Patient` `src/ai_work_12/facts.rs:250`  | personne |
| `ai_work_12::Effect::DropPatientFile` | `src/ai_work_12/mod.rs:422` | `src/ai_work_12/healer.rs:136` | personne | le dossier patient est retiré |  `aucune primitive necessaire` — carnet : `HealerFacts.patients` `src/ai_work_12/facts.rs:373`  | personne |
| `ai_work_12::Effect::SetPatientState` | `src/ai_work_12/mod.rs:427` | `src/ai_work_12/healer.rs:190` | personne | l'état du dossier patient change |  `aucune primitive necessaire` — carnet : `Patient.state`, enum `PatientState` `src/ai_work_12/facts.rs:191`, liste `src/ai_work_12/facts.rs:373`  | personne |
| `ai_work_12::Effect::RequestCure` | `src/ai_work_12/mod.rs:434` | `src/ai_work_12/healer.rs:281` | personne | une demande du remède est créée |  `aucune primitive necessaire` — carnet : `Request::new` `src/requests/request.rs:149`, `Queue::push` `src/requests/queue.rs:82`  | personne |
| `ai_work_12::Effect::GiveCure` | `src/ai_work_12/mod.rs:442` | `src/ai_work_12/healer.rs:356` | personne | le patient reçoit le remède |  `api-absente` — voisins : `game_insert` `host/items.rs:469` et `game_extract` `host/items.rs:480` (places `ItemPlace` : joueur, entité-item, slot d'entité) ; `server_move_inventory_stack` `host/players.rs:71` (joueurs réels seulement). Manque : une place d'inventaire de citoyen, source et destination — `ItemPlace::EntitySlot` `horizon-mod-vocab/src/block/item_place.rs:66` ne couvre que minecarts, bateaux coffrés et montures coffrées  | personne |
| `ai_work_12::Effect::CureDisease` | `src/ai_work_12/mod.rs:452` | `src/ai_work_12/healer.rs:406` | personne | le patient est guéri de sa maladie |  `aucune primitive necessaire` — carnet : `Disease::cure` `src/citizens/happiness/disease.rs:482` (efface la maladie portée par `Patient.disease` `src/ai_work_12/facts.rs:254`). Voisin insuffisant : `living_remove_effect` `host/living.rs:368` (effet de potion `EffectKey` sur `LivingRef`, pas la `Disease` du port)  | personne |
| `ai_work_12::Effect::Treated` | `src/ai_work_12/mod.rs:462` | `src/ai_work_12/healer.rs:315` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:555-557` | la maladie est comptée traitée, XP au soigneur (aucun PV rendu) |  `aucune primitive necessaire` au-delà de l'XP déjà versé — reste la statistique, carnet : `Stat::DiseasesTreated` `src/util_api/stats.rs:121`. Aucun PV rendu (le heal sans maladie est `HealedTen`, distinct)  | xp seulement |
| `ai_work_12::Effect::HealedTen` | `src/ai_work_12/mod.rs:471` | `src/ai_work_12/healer.rs:314` | personne | le patient sans maladie regagne 10 PV |  `host/living.rs:452` `fn living_heal(&mut self, living: LivingRef, amount: f32) -> bool`, montant 10 (fixe en Java). Colle : `LivingRef` du patient  | personne |
| `ai_work_12::Effect::HealedPlayer` | `src/ai_work_12/mod.rs:477` | `src/ai_work_12/healer.rs:437` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:556-557` | le joueur regagne des PV |  `host/living.rs:452` `fn living_heal(&mut self, living: LivingRef, amount: f32) -> bool` — `amount` du variant en `f64` vers `f32` (cast). Colle : `LivingRef` du joueur (le variant porte `player: u32`). L'XP est déjà versée en production  | xp seulement |
| `ai_work_12::Effect::HealedRemote` | `src/ai_work_12/mod.rs:487` | `src/ai_work_12/healer.rs:468` | `src/ai/worker.rs:1999-2000` via `xp()` `src/ai_work_12/mod.rs:556-557` | le citoyen à distance regagne des PV |  `host/living.rs:452` `fn living_heal(&mut self, living: LivingRef, amount: f32) -> bool` — `amount` en `f64` vers `f32` (cast). Colle : `LivingRef` du citoyen à distance. L'XP est déjà versée en production  | xp seulement |
| `ai_work_12::Effect::ClearCurrentGrave` | `src/ai_work_12/mod.rs:497` | `src/ai_work_12/undertaker.rs:164` | personne | la tombe en cours est effacée |  `aucune primitive necessaire` — carnet : `clear_current_grave` `src/graves/building.rs:164`  | personne |
| `ai_work_12::Effect::KeepGraveData` | `src/ai_work_12/mod.rs:499` | `src/ai_work_12/undertaker.rs:253` | personne | la tombe creusée est gardée en mémoire |  `aucune primitive necessaire` — carnet : `set_last_grave(Some(..))` `src/graves/module.rs:283`  | personne |
| `ai_work_12::Effect::ForgetGraveData` | `src/ai_work_12/mod.rs:501` | `src/ai_work_12/undertaker.rs:288` | personne | les données de la tombe sont oubliées |  `aucune primitive necessaire` — carnet : `set_last_grave(None)` `src/graves/module.rs:283`  | personne |
| `ai_work_12::Effect::EmptiedGrave` | `src/ai_work_12/mod.rs:504` | `src/ai_work_12/undertaker.rs:216` | personne | le contenu de la tombe passe au croque-mort |  `api-absente` — voisin d'extraction de la tombe : `container_extract` `host/items.rs:422` `fn container_extract(&mut self, at: BlockSide, slot: usize, max: u32, tx: &Transaction) -> Option<ItemStack>`. Manque : la destination, inventaire du citoyen (`ItemPlace` sans place citoyen)  | personne |
| `ai_work_12::Effect::Dug` | `src/ai_work_12/mod.rs:510` | `src/ai_work_12/undertaker.rs:251` | personne (`xp()` rend 0,0 exprès `src/ai_work_12/mod.rs:559` ; son xp de Force ne passe que par `awarded()`, sans appelant de production) | la tombe est cassée, XP de Force |  `host/levels.rs:995` `fn level_destroy_block(&mut self, level: LevelRef, pos: [i32; 3], drop: bool, tool: Option<&ItemStack>, collect: bool) -> Result<Option<Vec<ItemStack>>, StackWriteError>` — `pos` = `at` du variant. Colle : `LevelRef`, `tool`. L'XP de Force est carnet : `grant` `src/citizen_handlers/skill.rs:129`  | personne |
| `ai_work_12::Effect::Resurrected` | `src/ai_work_12/mod.rs:517` | `src/ai_work_12/undertaker.rs:287` | personne | le citoyen revient à la vie |  composition nommée — `summon` `host/entities.rs:78` `fn summon(&mut self, dimension: &str, kind: &str, pos: [f64; 3], nbt: Compound) -> Option<u32>` + lecture des données de la tombe `block_entity_data` `host/block_entities.rs:58` + retrait du bloc `level_set_block` `host/levels.rs:954`. Carnet : restauration du citoyen (`GraveData`, `src/graves/data.rs`). Colle à prouver à l'écriture de l'exécuteur : kind de l'entité citoyen et binding `CitizenData` ↔ entité (ni l'un ni l'autre dans le variant, qui ne porte que `at`)  | personne |
| `ai_work_12::Effect::Buried` | `src/ai_work_12/mod.rs:522` | `src/ai_work_12/undertaker.rs:330` | personne | le citoyen est enterré à la tombe |  composition nommée — `level_destroy_block` `host/levels.rs:995` + `level_set_block` `host/levels.rs:954` `fn level_set_block(&mut self, level: LevelRef, pos: [i32; 3], state: BlockState, flags: BlockUpdateFlags) -> Result<bool, LevelWriteError>` (colle : `BlockState` de la tombe nommée et son facing) + `block_entity_replace_data` `host/block_entities.rs:126` (lignes de la plaque). Carnet : `restingCitizen` et l'événement, via le `Journal` de `GraveyardModule::bury` `src/graves/module.rs:423`  | personne |
| `ai_work_12::Effect::TotemBurned` | `src/ai_work_12/mod.rs:527` | `src/ai_work_12/undertaker.rs:280` | personne | le totem est consumé, un son est joué |  `api-absente`, partiel — le son est nommé : `level_play_sound` `host/levels.rs:1253` `fn level_play_sound(&mut self, level: LevelRef, sound: &str, at: [f64; 3], source: SoundSource, volume: f32, pitch: f32) -> bool`. Manque : consommer le totem de l'inventaire du citoyen (`game_extract` `host/items.rs:480` ; `ItemPlace` sans place citoyen)  | personne |
| `ai_work_12::Effect::DumpInventory` | `src/ai_work_12/mod.rs:530` | `src/ai_work_12/undertaker.rs:332` | personne | le sac du croque-mort sera vidé au coffre |  `aucune primitive necessaire` — carnet : `UndertakerMemory.should_dump_inventory` `src/ai_work_12/facts.rs:597`  | personne |
| `ai_work_12::Effect::Wander` | `src/ai_work_12/mod.rs:532` | `src/ai_work_12/undertaker.rs:176` | personne | le citoyen flâne dans un rayon de 10 blocs |  `host/mobs.rs:491` `fn mob_restrict_to(&mut self, mob: MobRef, at: [i32; 3], radius: i32) -> bool` — `radius` = `range` du variant (10). Colle : centre (hutte ou citoyen) et `MobRef`  | personne |
| `ai_work_12::Effect::WalkToHut` | `src/ai_work_12/mod.rs:537` | `src/ai_work_12/undertaker.rs:181` | personne | le citoyen rentre à sa hutte |  `host/mobs.rs:312` `fn mob_move_to(&mut self, mob: MobRef, at: [f64; 3], speed: f64) -> bool`. Colle : position de la hutte et `MobRef` (le variant ne porte rien)  | personne |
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

## Ce qui est executable aujourd hui — les 32 variants de `ai_work_12`

« Executable » veut dire : un exécuteur posé dans la boucle existante
(`src/ai/worker.rs:1999-2000`) a ce qu'il faut pour appliquer le geste —
colle d'appelant listée comprise. Ce n'est **pas** « exécuté » : la colonne
« verdict » reste à 0 `execute`, les 4 variants `xp seulement` n'y gagnent
que leur reste. Comptes : 15 + 9 + 8 = 32.

### Aucune primitive necessaire (15) — carnet du port seul

- `ActionsDone` — compteur et saturation carnet.
- `RequestItem`, `RequestCure` — création de demande dans le système de
  requêtes du port.
- `SetDrainTarget`, `MarkStationGathered`, `DropStation` — mémoire de
  l'enchanteur et listes de stations.
- `CreatePatientFile`, `DropPatientFile`, `SetPatientState` — liste des
  dossiers patients de l'hôpital.
- `CureDisease` — la maladie est une donnée du port (`Disease::cure`),
  pas un effet de potion vanilla.
- `Treated` — au-delà de l'XP déjà versé, seule la statistique
  `DiseasesTreated` reste, carnet ; aucun PV (distinct de `HealedTen`).
- `ClearCurrentGrave`, `KeepGraveData`, `ForgetGraveData` — hutte du
  cimetière et dernière tombe gardée (`src/graves/`).
- `DumpInventory` — drapeau de mémoire du croque-mort.

### Primitive nommee (9) — appel `host/` dont la signature prend les donnees du variant

- `EmptyMainHand` — `living_set_hand_item` `host/living.rs:545`
  (`None` vide la main).
- `HealedTen`, `HealedPlayer`, `HealedRemote` — `living_heal`
  `host/living.rs:452` (montant `f64` du variant casté en `f32` pour les
  deux derniers ; résolution entité → `LivingRef` en colle).
- `Dug` — `level_destroy_block` `host/levels.rs:995` sur `at` ; l'XP de
  Force est carnet (`grant`).
- `Resurrected` — composition `summon` `host/entities.rs:78` +
  `block_entity_data` `host/block_entities.rs:58` + `level_set_block`
  `host/levels.rs:954` ; restauration du citoyen carnet. Le binding
  `CitizenData` ↔ entité reste de la colle à prouver.
- `Buried` — composition `level_destroy_block` `host/levels.rs:995` +
  `level_set_block` `host/levels.rs:954` + `block_entity_replace_data`
  `host/block_entities.rs:126` ; `restingCitizen` et événement carnet
  (`src/graves/module.rs:423`).
- `Wander` — `mob_restrict_to` `host/mobs.rs:491` (`radius` = `range`).
- `WalkToHut` — `mob_move_to` `host/mobs.rs:312`.

### Api-absente (8) — une etape necessaire n'a aucun appel `host/`

- `Say` — ni destinataire citoyen ni priorité : `player_tell` et
  `broadcast` sont insuffisants.
- `Crafted` — aucune exécution de recette serveur pour un citoyen dans
  le catalogue (lecture et menus client seulement).
- `FetchItem` — marche et extraction de coffre nommées ; manque
  l'insertion dans l'inventaire du citoyen.
- `Enchanted` — `item_resource_enchant_randomly` exige stack, level et
  pool que le variant ne porte pas.
- `Drained` — au-delà de l'XP déjà versé : la mana est carnet, mais
  consommer le livre de l'inventaire du citoyen n'a pas de place
  `ItemPlace`.
- `GiveCure`, `EmptiedGrave` — même mur : pas de place d'inventaire de
  citoyen en source ou destination.
- `TotemBurned` — le son est nommé (`level_play_sound`
  `host/levels.rs:1253`) ; consommer le totem du sac du citoyen,
  non.

Le mur commun des transferts est `ItemPlace`
(`horizon-mod-vocab/src/block/item_place.rs:23`) : joueur, item entity,
slot d'entité coffrée (`:66`), slot d'équipement — aucune place pour
l'inventaire d'un citoyen. C'est ce *type* qu'il manque au SDK, pas une
variante de plus de `container_*` (conteneurs de blocs, `BlockSide`).

## Ce qui reste non mesure — les 44 autres lignes

Ces 44 lignes gardent `non mesuree` en colonne 6 : le paquet de ce ticket
est `ai_work_12::Effect` seul (32 lignes ci-dessus), et les autres paquets
se remesurent un ticket par paquet, même catalogue lu le même jour.

- `ai_work_06::Effect` (6) : `Studied`, `RequestPaper`, `FetchPaper`,
  `Sit`, `GivePaper`, `Taught`.
- `ai_work_03::TradeAction` (10) : `WalkToFurnace`, `ExtractProduct`,
  `ExtractUnrelated`, `TransferFuel`, `TransferSmeltable`,
  `RequestFuel`, `RequestSmeltable`, `AccelerateFurnaces`,
  `ForgetFurnace`, `HitFurnace`.
- `ai_work_13::ConcreteAct` (8) : `PlacedPowder`, `ResetActionsDone`,
  `MinedBlock`, `CountedCrafted`, `Delivered`,
  `CraftCounterIncremented`, `Finalized`, `NeedsPowder`.
- `ai_work_05::PupilAsk` (13) : `WalkToBuilding`, `WalkToSeat`,
  `Wander`, `Sit`, `StandUp`, `HoldItem`, `EmptyHand`, `Particle`,
  `ConsumePaper`, `PayLesson`, `DecreaseSaturation`, `ForgetCarpet`,
  `Complaint`.
- `ai_work_11::Effect` (3) : `FeedInPlace`, `ServePortion`, `ServePlayer`.
- `ai_work_08::AgriWork` (4) : `RequestCompost`, `Compost`, `Harvest`,
  `RemovePlantableGround`.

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
- **api-absente : 8 conclus sur les 32 lignes `ai_work_12`** (remesure
  du 12/12/2026, voir « Ce qui est executable aujourd hui ») ; les 44
  autres lignes restent `non mesuree`, pas `api-absente`.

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
Limite honnête, remesurée le 12/12/2026 : les primitives sont nommées
avec leur signature dans la colonne 6, mais les nommer ne prouve pas
qu'on peut les appeler — la résolution des poignées (`LivingRef`,
`MobRef`, `LevelRef`), des positions de hutte et des `BlockSide` est de
la colle d'exécuteur, et les 8 `api-absente` attendent un type de place
d'inventaire de citoyen dans `ItemPlace` (voir « Ce qui est executable
aujourd hui »). Les variants de transfert (`GiveCure`, `EmptiedGrave`)
et le reste au-delà de l'XP (`Drained`, `Treated`, `HealedPlayer`,
`HealedRemote`) restent les points à prouver avant d'écrire l'exécuteur.
