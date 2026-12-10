# Audit — classes Java jamais citées, rangs 101 à 110 (10 classes)

**Verdict général : mesuré, pas opiné.** Chaque ligne porte un compteur ou un
`fichier:ligne` vérifiable. Ce document ne porte aucune classe : c'est la suite de
la carte de `AUDIT_CLASSES_NON_CITEES_3.md` (T-0141, rangs 71-85), dans la forme de
`AUDIT_CLASSES_NON_CITEES_2.md` (T-0136, rangs 41-70).

## Mesure

- **SHA mesuré** : `95b2f7835fd586268e8c43a55f2db64c88374054`
  (`bureau/integration`, mesure du ticket T-0166, 10/12/2026 23:12 UTC) —
  recopié du ticket, non remesuré ; chaque preuve `fichier:ligne` ci-dessous a
  été rouverte sur l'arbre de cette branche, à même base.
- **Compte** : `1852/2062` classes citées, **210 jamais citées** (`etat.json` lu
  sur `deb` le 10/12/2026 ; les rangs 101-110 ci-dessous sont ceux de la
  commande du ticket, revérifiés sur ce fichier).
- **Tranche** : rangs **101-110**, soit **10 classes, 400 lignes Java**
  (41+41+41+40+40+40+40+39+39+39, `wc -l` sur
  `minecolonies-src/src/main/java/...` le 10/12/2026, somme vérifiée).
- **« Citée »** = définition de `port-etat.py` : `\b<Classe>\.java\b` dans les
  `*.rs` de `src/`. Compté sur cet arbre le 10/12/2026 : **0** pour chacune des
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

## Les 10 classes (rangs 101-110)

| Rang | Classe | Paquet | Lig. | Verdict | Preuve |
|---|---|---|---|---|---|
| 101 | LumberjackAssignmentModule | core/colony/buildings/modules | 41 | a porter | Java `:21` `extends CraftingWorkerBuildingModule` (vitesse de craft `:28-29`), seul comportement propre `:35-39` : `onRemoval` retire le modificateur `SKILL_BONUS_ADD` sur `MOVEMENT_SPEED`. Nom seul en table `src/building/behaviour/modules.rs:272` (le champ classe est de la documentation, rien ne branche dessus, `:87`) ; la déclaration vit dans `employ` (`forester_work`, Strength/Focus/false/One, `src/jobs/employment.rs:396`) et le bonus est dérivé du poste (`speed_bonus`, `src/entity/derived.rs:93`, bras forester `:101`), mais le renvoi n'est que le premier maillon : `src/building/instance.rs:386-396`, chaîne complète `src/building/behaviour/MANQUANT.md:90` (§11). Aucun `onRemoval` de module n'est branché. |
| 102 | IHasRequiredItemsModule | api/colony/buildings/modules | 41 | a porter | Java `:24` `getRequiredItemsAndAmount` (carte `Predicate<ItemStack>` → `Tuple<count, bool>`), `:30-40` `reservedStacks`/`reservedStacksExcluding`. Étiquette seule `src/colony_modules/container.rs:48`. La forme `keepX` existe (`Kept`, `src/buildings_core/container.rs:240`) mais sans le prédicat : « un `Predicate<ItemStack>` n'a pas d'équivalent dans `mod_api` » (`src/buildings_core/MANQUANT.md:61`, clé = nom de règle), et le calcul est absent : `getRequiredItemsAndAmount` « les règles je garde N de ceci, 20+ surcharges », seulement « partiellement `Kept` » (`src/buildings_api/MANQUANT.md:115`), « le calcul de ce qu'un ouvrier emporte » (`src/colony_buildings/MANQUANT.md:16`). `reservedStacksExcluding` : une seule occurrence dans les `.rs`, un commentaire (`src/requests_factory/attempt.rs:330`), aucune fonction. |
| 103 | IBuildingEventDescription | api/colony/colonyEvents/descriptions | 41 | portee ailleurs | Les deux champs de l'interface vivent sur le record de description : `subject` = nom du bâtiment, `level` (`src/manager_04/events.rs:195`, champs `:198-199`), setters `with_subject` `:229` / `with_level` `:234`, écrits en NBT `buildingName`/`buildingLevel` (`:268-272`, clés `:78`, `:80`) ; registre des champs `Champ::BuildingName`/`::Level` (`src/building_events_api/charge.rs:34`, `:65-66`), les cinq champs loggés `:107` ; mapping dit par le module (`src/building_events_api/RAPPORT.md:72`). Limite : le `toDisplayString` Java `:37-39` n'a pas d'équivalent (grep `toDisplayString` dans `src/manager_04/` : 0). |
| 104 | IResearchRequirement | api/research | 40 | portee ailleurs | Le contrat est l'enum `Requirement` (`src/research/cost.rs:61`, les quatre variantes) : `isFulfilled` = `met` `:261` (bâtiments) et `met_with` `:281` (recherche), agrégés par `requirements_fulfilled` (`src/research_api/global.rs:151`) ; `getRegistryEntry` = `RequirementKind` (`src/research_api/registry.rs:149`) ; la table API dit `research::Requirement` (`src/research_api/mod.rs:23`). Limites : `getDesc` est rendu par `what()` (`src/research/cost.rs:289`), une chaîne de refus, pas un composant traduit ; `writeToNBT` n'existe que comme clés nommées (`nbt_keys`, `src/research_api/registry.rs:207`) et lecteur (`requirement_from_nbt`, `src/research/datapack.rs:252`), aucun écrivain de la forme trouvée dans les `.rs`. |
| 105 | ISettingsModule | api/colony/buildings/modules | 40 | portee ailleurs | Les trois méthodes de l'interface sont sur `Settings` : `with` = construction `Settings::of` (`src/building_settings_api/module.rs:106`, table `:11-14`), `getOptionalSetting` = `get_if` `:146`, `getSettingValueOrDefault` = `flag` `:154` / `number` `:159` (en `Option` là où Java prend le défaut en paramètre). Limite nommée par le module : `isActive` n'est pas calculable ici, le prédicat est sorti à l'appelant (`src/building_settings_api/MANQUANT.md:51`, §4 ; `get_if` `:146`) — même limite que `CrafterRecipeSetting` (T-0141 n°72). |
| 106 | IJobDataManager | api/colony/jobs/registry | 40 | portee ailleurs | `createFrom` entier : `load` (`src/manager_03/jobdata.rs:201`, doc `:196` « `createFrom` (`:26-69`), whole ») ; `createViewFrom` : `load_view` `:223` (doc `:214`) ; le registre est `crate::jobs::Job`, ce fichier ne porte que la résolution du nom (`src/manager_03/MANQUANT.md:59`, §3). Limites du même §3 : la lecture du tampon `readUtf(32767)` et le décodage de la vue sont à l'appelant (`:63`). |
| 107 | ITickingStateAI | api/entity/ai | 40 | portee ailleurs | L'implémentation Java de référence (`AbstractAISkeleton`) est portée par `JobAi` : `tick` (`src/ai/worker.rs:1532`), `state` `:1140` (= Java `getState` `:39`), `reset` `:1289` (= `resetAI` `:32`), `machine` `:1900` (= `getStateAI` `:22`) ; la machine (`src/ai/state.rs:527`, `tick` `:712`, `reset` `:671`, `state` `:639`) est tickée par citoyen (`job_ai`, `src/wire_tick/citizen.rs:498`). Limites : aucun slot `setWorkAI`/`getWorkAI` sur le gestionnaire de citoyen (`src/citizen_handlers/MANQUANT.md:78-82`) et le `onRemoval` Java `:27` (vider les slots d'équipement) n'existe pas dans `JobAi` (grep `onRemoval` dans `src/ai/worker.rs` : 0). |
| 108 | HospitalAssignmentModule | core/colony/buildings/modules | 39 | a porter | Même patron que le n°101, sans la partie craft : Java `:21` `extends WorkerBuildingModule`, seul comportement propre `:33-37` `onRemoval` retire `SKILL_BONUS_ADD`/`MOVEMENT_SPEED`. Nom seul en table `src/building/behaviour/modules.rs:275` ; déclaration `healer_work` (Mana/Knowledge/true/One) `src/jobs/employment.rs:390` ; bonus dérivé du poste (`src/entity/derived.rs:93`, bras livreur/docteur `:106-108`) ; renvoi = premier maillon seulement (`src/building/instance.rs:386-396`, `src/building/behaviour/MANQUANT.md:90` §11). |
| 109 | DeliverymanAssignmentModule | core/colony/buildings/modules | 39 | a porter | Jumeau du n°108 : Java `:21` `extends WorkerBuildingModule`, `:33-37` `onRemoval` retire `SKILL_BONUS_ADD`/`MOVEMENT_SPEED`. Nom seul en table `src/building/behaviour/modules.rs:253` ; déclaration `courier_work` (Agility/Adaptability/false/One) `src/jobs/employment.rs:361` ; même bonus dérivé (`src/entity/derived.rs:106-108`) et même renvoi au premier maillon (`src/building/instance.rs:386-396`). |
| 110 | TagUtils | api/util | 39 | a porter | Java `:25-38` : deux délégations d'une ligne (`ItemTags.create` / `BlockTags.create`) et **0 appelant** dans tout `minecolonies-src` (scan des `.java` : aucune occurrence de `TagUtils.get*` hors sa propre classe). Audit du module : « rien — deux `TagKey.create(id)`, c'est-à-dire un id de contenu » (`src/util_api/RAPPORT.md:43`) ; aucun wrapper dans `src/` (les occurrences `TagKey` des `.rs` sont des commentaires renvoyant aux types du SDK). L'accès aux tags d'items côté hôte reste en listes nommées (`src/items/MANQUANT.md:82`, §5) alors que `Tags::is_in_tag(ItemKey, TagKey)` existe dans le SDK (`src/api_impl/API_MANQUANT.md:103`). Reste : deux wrappers d'une ligne sur l'id — résiduel sans comportement, comme `Suppression` (T-0116 n°37). |

## Totaux par verdict (rangs 101-110)

| Verdict | Classes | Lignes Java | Détail |
|---|---|---|---|
| `a porter` | 5 | 199 | n° 101, 102, 108, 109, 110 |
| `portee ailleurs` | 5 | 201 | n° 103, 104, 105, 106, 107 |
| `API manquante` | 0 | 0 | — |
| `client hors SPEC` | 0 | 0 | — |
| **Total** | **10** | **400** | |

- Contrôle de somme : `a porter` 41+41+39+39+39 = 199 ; `portee ailleurs`
  41+40+40+40+40 = 201. Total : 199+201 = **400**, les 10 classes de la tranche ;
  5+5+0+0 = **10**.
- Pourquoi deux lignes à zéro : aucune des dix n'est une fenêtre, un rendu ou
  l'intégration d'un autre mod, et aucune n'est bloquée par un primitif SDK
  nommé dans un `MANQUANT.md` — leurs restes sont internes (chaîne de renvoi
  §11, calcul des objets gardés) ou une façade d'une ligne (n°110). Le manque
  SDK le plus proche est le slot `setWorkAI` du n°107, mais le comportement de
  l'interface est déjà porté et tické ailleurs, donc le verdict 1 l'emporte.

## Les cinq prochaines `a porter`

Les cinq classes `a porter` de la tranche, par rang décroissant de lignes —
c'est toute la tranche `a porter`, il n'y en a pas d'autre en dessous du rang 110
dans ce document. Trois partagent le même prérequis : brancher la chaîne
d'embauche/de renvoi complète (§11 de `building/behaviour`) sur
`Building::fire`, dont les n°101/108/109 n'ont pour l'instant que le premier
maillon.

| Classe | Paquet | Lig. | MANQUANT |
|---|---|---|---|
| LumberjackAssignmentModule (n°101) | `core/colony/buildings/modules` | 41 | `src/building/behaviour/MANQUANT.md:90` |
| IHasRequiredItemsModule (n°102) | `api/colony/buildings/modules` | 41 | `src/buildings_api/MANQUANT.md:115` |
| HospitalAssignmentModule (n°108) | `core/colony/buildings/modules` | 39 | `src/building/behaviour/MANQUANT.md:90` |
| DeliverymanAssignmentModule (n°109) | `core/colony/buildings/modules` | 39 | `src/building/behaviour/MANQUANT.md:90` |
| TagUtils (n°110) | `api/util` | 39 | `src/items/MANQUANT.md:82` |
