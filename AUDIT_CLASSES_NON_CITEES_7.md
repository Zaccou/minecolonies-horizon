# Audit — classes Java jamais citées, rangs 111 à 120 (10 classes)

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur ou un
`fichier:ligne` vérifiable. Ce document ne porte aucune classe : c'est la suite
de `AUDIT_CLASSES_NON_CITEES_6.md` (T-0166, rangs 101-110), dans la même forme.

## Mesure

- **SHA des preuves** : `82085b3a3d5df38ab1248f87e0de7d62ffe175ea`
  (`bureau/integration`, base du worktree, mesure du 11/12/2026) — chaque
  preuve `fichier:ligne` ci-dessous a été rouverte sur l'arbre de ce commit.
- **Compte et fraîcheur** : `etat.json` a été généré sur le commit
  `d3f334d3` (`fusion T-0115`, 2026-12-11T02:21:39Z) : **1854/2062** classes
  citées, **208 jamais citées**. Depuis, `bureau/integration` a bougé :
  `git log -1 bureau/integration` rend `82085b3a` (`fusion T-0175`) le
  11/12/2026. Les rangs ci-dessous sont relus dans `java.jamais[110:120]` de
  ce `etat.json` (les dix noms du ticket, dans l'ordre) et les lignes Java
  revérifiées par `wc -l` ; les preuves, elles, sont sur `82085b3a`.
- **Tranche** : rangs **111-120**, soit **10 classes, 360 lignes Java**
  (38+38+37+37+36+36+35+35+34+34, `wc -l` sur
  `minecolonies-src/src/main/java/...` le 11/12/2026, somme vérifiée).
- **« Citée »** = définition de `port-etat.py` : `\b<Classe>\.java\b` dans les
  `*.rs` de `src/`. Compté sur cet arbre le 11/12/2026 : **0** pour chacune des
  dix classes (les commentaires comptent, comme dans les tranches précédentes).

## Méthode (celle de T-0116, recopiée)

Verdicts, dans cet ordre, un seul par classe :

1. `portee ailleurs` — une implémentation Rust du comportement existe (type,
   fonction) ; une ligne de catalogue ou un nom dans une table ne suffit pas ;
2. `API manquante` — un `MANQUANT.md` de l'arbre mesuré nomme le primitif SDK
   absent qui bloque la classe ;
3. `client hors SPEC` — GUI, rendu, particules, intégration d'un autre mod ;
4. `a porter` sinon.

Chemins Java relatifs à la racine Java
(`minecolonies-src/src/main/java/com/minecolonies/...`).

## Les 10 classes (rangs 111-120)

| Rang | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 111 | ICommonSettingsModule | api/colony/buildings/modules | 38 | portee ailleurs | Java `:20` `getSetting` (clé `ISettingKey<T>`), `:26-29` `trigger` = défaut vide côté serveur, `:37` `updateSetting(key, value, ServerPlayer)`. Le contrat des deux côtés vit sur `Settings` (table `src/building_settings_api/module.rs:11-16`) : `getSetting` = `Settings::value` (`src/building_settings_api/module.rs:136`, doc `:131`), `updateSetting` = `Settings::set` (`src/building_settings_api/module.rs:169`, doc `:163`) ; le `trigger` de la vue est `trigger` (`src/settings_factories/view.rs:207`, doc `:200`, = `SettingsModuleView.trigger :117-125`), et `view.rs:5` nomme `ICommonSettingsModule` comme parent de `ISettingsModuleView`. Limites : la clé typée devient un id en chaîne (`value`/`set` prennent `&str`, `:136`/`:169`) et le `ServerPlayer` de `:37` n'est porté par aucun paramètre de `set` (`:169`). |
| 112 | TickingOneTimeEvent | api/entity/ai/statemachine/tickratestatemachine | 38 | a porter | Java `:11` `extends TickingEvent` + `implements IStateMachineOneTimeEvent`, seul comportement propre `:34-37` `shouldRemove()` rend `true` (doc `:9` : retiré après la transition, même vers le même état). La décision est portée : `Removal::Always` (`src/colony_modules/transition.rs:97-101`, `should_remove` → `true` `:108-111`, `after` seulement si un nouvel état a été produit `:118`), sur le `Transition` ordinaire tické (`tick_rate` `src/ai/state.rs:351`, `count_down` `:475`). Mais l'effet ne l'est pas : `Transition` n'a aucun champ de retrait (`src/ai/state.rs:339-357`), `grep Removal src/ai/state.rs` = **0**, et `Removal::Always` n'apparaît qu'en définition et en tests (`transition.rs:111`, `:273-274`) ; `src/colony_modules/MANQUANT.md:66` (§5) le dit : la machine « ne sait pas retirer une transition » (`:68-73`), un événement à usage unique tirerait à chaque tick (`:77-78`). Premier maillon seulement, comme le n°101 du `_6`. |
| 113 | MinecoloniesTileEntities | api/tileentities | 37 | portee ailleurs | Java : quatorze champs `RegistryObject<BlockEntityType<...>>` (`:10-36`, de `SCARECROW` à `COLONY_SIGN`), affectés par `TileEntityInitializer.java:17-47` (`register("scarecrow", ... Builder.of(TileEntityScarecrow::new, ModBlocks.blockScarecrow))`, `:17`). La table est portée par `Kind` : enum exhaustif des 14 (`src/tile_entities/mod.rs:113`, doc `:105` « table recopiée de `TileEntityInitializer.java:17-46` »), `ALL` (`:132`), `type_id()` (`:150`) vers les 14 constantes `TYPE_ID` des fichiers du module (`grep 'pub const TYPE_ID' src/tile_entities/*.rs` = 14, ex. `barrel.rs:35` `minecolonies:barrel`), `from_type_id` inverse (`:193`, aller-retour testé `:247`). Limites : aucun handle `RegistryObject` typé ni binding `Builder.of(bloc)` ; seul un type est enregistré au registrar (`src/lib.rs:389-393`, `minecolonies:hut` `src/hut.rs:94`, pas `colonybuilding` `src/tile_entities/building.rs:37`) et les autres `Kind` ne le sont pas (`src/loops/MANQUANT.md:110-113`, exemple du tonneau). |
| 114 | CitizenJobChangedModEvent | api/eventbus/events/colony/citizens | 37 | portee ailleurs | Java `:9` `extends AbstractCitizenModEvent`, champ `:14` `previousJob` (`JobEntry`), constructeur (`:22`) et `getPreviousJob` (`:33-36`). Porté comme les autres `ModEvent` du `_2` : variante `ColonieEvent::CitizenJobChanged` (`src/events/payload.rs:289`, champs `colony` `:291`, `citizen` `:292`, `previous_job: Option<String>` `:293`) et sujet `CitizenJobChanged` (`src/events/topic.rs:184-185`, paquet `…events.colony.citizens`, famille `AbstractCitizenModEvent`, bus `Mod`). Limites : `JobEntry` typé → `Option<String>`, `ICitizenData` → couple d'ids `(colony, citizen)` (`payload.rs:291-292`) ; aucun site Rust ne construit la variante (`grep previous_job src` = `payload.rs:293` seul), le site Java d'émission `CitizenData.java:1022` n'est pas branché (`src/events/RAPPORT.md:100`). |
| 115 | AbstractRendererBarbarian | core/client/render/mobs/barbarians | 36 | client hors SPEC | Paquet `core/client/render/mobs/barbarians` (Java `:1`) ; `:18` `extends HumanoidMobRenderer` (imports clients `:6-13`), constructeur `:23-27` (couches `ItemInHandLayer` + `HumanoidArmorLayer` inner/outer), `render` `:31-35` (`PoseStack`, `MultiBufferSource`, poses de bras par `RenderUtils.getArmPose`). Les données concrètes sont portées (entrée `RendererBarbarian` `src/render/entities.rs:215`, couches `ItemInHand`/`Armor` `:224` ; `arm_pose` pur `src/render/states.rs:326`) mais `grep AbstractRendererBarbarian src` = **0** : pas de sous-classe de `HumanoidMobRenderer` dans le port. Rendu client : `projects/port-horizon/SPEC.md:28` « les parties client (GUI, rendu) tant que l'API native ne les expose pas ». |
| 116 | Log | api/util | 36 | a porter | Java `:15` `logger = LogManager.getLogger(Constants.MOD_ID)`, constructeur privé vide (`:20-25`), `getLogger()` (`:32-35`) : seul comportement, exposer le `Logger` log4j. Le port n'en a rien : audit du module « `Log.java` 36, **rien** — `LogManager.getLogger` » (`src/util_api/RAPPORT.md:46`) et `src/util_api/MANQUANT.md:133` (§6 « Ce qui n'a rien à porter », `:128`) « le port n'a pas de façade de log, et n'en veut pas une dans une règle ». Mesuré : `grep LogManager src` = 2 lignes, toutes en `*.md` (les deux ci-dessus), **0** en `*.rs` ; `grep getLogger` dans les `*.rs` de `src/` = 1, un commentaire (`src/ui_window_07/refusal.rs:7`). Les règles rendent un refus nommé au lieu d'écrire au journal. Reste une façade d'une ligne — résiduel sans comportement, comme `TagUtils` (n°110 du `_6`). |
| 117 | ColonyManagerUnloadedModEvent | api/eventbus/events | 35 | portee ailleurs | Java `:9` `extends AbstractModEvent`, champ `:15` `colonyManager` (`IColonyManager`), `getColonyManager` (`:31-34`). Porté comme le n°114 : variante `ColonieEvent::ColonyManagerUnloaded` (`src/events/payload.rs:198`, `id` + `manager: ManagerRef`) et sujet (`src/events/topic.rs:150-151`, paquet `…api.eventbus.events`, famille `AbstractModEvent`, bus `Mod`). Limites : le singleton `IColonyManager` devient un handle `ManagerRef(u32)` (`src/events/payload.rs:65`, doc `:61-62` « the port has no singleton to hand over ») ; aucun site Rust ne construit la variante (`grep ColonyManagerUnloaded src` : `payload.rs`, `topic.rs` et leurs tests seuls), le site Java `ColonyManager.java:696` (doc `payload.rs:196-197`) n'est pas branché. |
| 118 | ITickingTransition | api/entity/ai/statemachine/tickratestatemachine | 35 | portee ailleurs | Java `:6` `extends IStateMachineTransition<S>` : `getTickRate` (`:13`), `setTickRate` (`:20`), `countdownTicksToUpdate` (`:27`), `setTicksToUpdate` (`:34`) ; implémentation `TickingTransition.java:118-121` (compte à rebours) et `:124-127` (fixe le compteur). Le contrat est éclaté entre `Transition` et `Machine` : `tick_rate` champ public (`src/ai/state.rs:351`), `ticks_to_update` privé (`:353`), `count_down` privé (`:475`, appelé par `Machine::step` `:738-742`) qui redémarre le compteur à `tick_rate` (`:484` = Java `TickRateStateMachine.java:123`), `set_current_delay` (`:686` = Java `:143` `executedTransition.setTicksToUpdate`), et le taux de la machine `tick_rate`/`set_tick_rate` (`:653`/`:664` = Java `:129`/`:135`). Tous les appelants Java des quatre méthodes sont dans `TickRateStateMachine.java:118,123,143` (grep mesuré) : aucun `setTickRate` de transition n'a d'appelant externe. Limites : pas de setter public par transition (champ `:351` à écrire directement, compteur et compte à rebours privés `:353`/`:475`) et `tickOffsetVariant` abandonné (`src/ai/state.rs:36-41`). |
| 119 | AbstractRendererNorsemen | core/client/render/mobs/norsemen | 34 | client hors SPEC | Jumeau du n°115 : paquet `core/client/render/mobs/norsemen` (Java `:1`, doc `:16` « rendering amazons »), `:18` `extends HumanoidMobRenderer`, couches `:23-24` (`ItemInHandLayer`, `HumanoidArmorLayer` inner/outer), `render` `:28-32` (`PoseStack`, `MultiBufferSource`, `RenderUtils.getArmPose` sur les deux mains). Les entrées concrètes sont cataloguées (`RendererShieldmaidenNorsemen` `src/render/entities.rs:318`, `RendererArcherNorsemen` `:331`, `RendererChiefNorsemen` `:347`, couches `ItemInHand`/`Armor`) mais `grep AbstractRendererNorsemen src` = **0**. Rendu client : `projects/port-horizon/SPEC.md:28`. |
| 120 | DefaultStoneSmelteryCraftingProvider | core/generation/defaults/workers | 34 | a porter | Java `:14` `extends CustomRecipeProvider`, `:16` constante `STONE_SMELTERY` (sans autre usage dans le fichier), `getName` (`:25-28`) et `registerRecipes` **vide** (`:31-33`) : le seul comportement est de ne rien écrire. Côté port, rien n'est écrit non plus, et c'est mesuré : le module énumère les quatre providers vides (`src/worldgen_workers/tables.rs:10-20`, aucun fichier `stonesmeltery_crafting` dans le pack livré) et le test `the_four_empty_providers_have_no_table` (`src/worldgen_workers/tables.rs:1273`, absents `:1276`) le vérifie ; `src/worldgen_workers/MANQUANT.md:138` (§4 `:127`) « Ce que j'ai fait : rien, et un test le dit ». Seule trace du nom : la ligne de catalogue `src/game_events/gather_data.rs:96`, insuffisante seule (méthode). Le primitif datagen absent (`src/game_events/MANQUANT.md:187-188`) ne bloque pas un provider qui n'écrit rien. Reste : rien — résiduel sans comportement. |

## Totaux par verdict (rangs 111-120)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| `a porter` | 3 | 108 | n° 112, 116, 120 |
| `portee ailleurs` | 5 | 182 | n° 111, 113, 114, 117, 118 |
| `API manquante` | 0 | 0 | — |
| `client hors SPEC` | 2 | 70 | n° 115, 119 |
| **Total** | **10** | **360** | |

- Contrôle de somme : `a porter` 38+36+34 = 108 ; `portee ailleurs`
  38+37+37+35+35 = 182 ; `client hors SPEC` 36+34 = 70. Total :
  108+182+70 = **360**, les 10 classes de la tranche ;
  3+5+0+2 = **10**.
- Pourquoi une ligne à zéro : aucune des dix n'est bloquée par un primitif
  SDK nommé dans un `MANQUANT.md`. Le seul primitif nommé qui touche la
  tranche est la commande datagen (`src/game_events/MANQUANT.md:187-188`),
  qui ne bloque que les providers qui écrivent — le n°120 n'écrit rien (voir
  sa ligne). Les restes sont internes (branchement du retrait, n°112) ou des
  façades d'une ligne (n°116, 120). Le manque le plus proche est
  l'enregistrement des types du n°113 (`src/loops/MANQUANT.md:110-113`), mais
  la table des quatorze types est portée (`Kind`), donc le verdict 1 l'emporte.

## Les cinq prochaines `a porter`

Les trois classes `a porter` de la tranche, par rang décroissant de lignes —
c'est toute la tranche `a porter`, il n'y en a pas d'autre en dessous du
rang 120 dans ce document. Deux sont des résiduels sans comportement
(façade de journal, provider vide) ; la troisième attend un branchement
interne déjà décrit au §5 de `colony_modules`.

| Classe | Paquet | Lig. | MANQUANT |
|---|---|---|---|
| TickingOneTimeEvent (n°112) | `api/entity/ai/statemachine/tickratestatemachine` | 38 | `src/colony_modules/MANQUANT.md:73` |
| Log (n°116) | `api/util` | 36 | `src/util_api/MANQUANT.md:133` |
| DefaultStoneSmelteryCraftingProvider (n°120) | `core/generation/defaults/workers` | 34 | `src/worldgen_workers/MANQUANT.md:138` |
