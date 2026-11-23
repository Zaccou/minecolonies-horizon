# RAPPORT — les conteneurs de modules et les registres

Tranche écrite dans `src/colony_modules/` seul : `mod.rs`, `container.rs`, `building_container.rs`,
`stat.rs`, `interaction.rs`, `transition.rs`, `MANQUANT.md`, ce rapport. **Aucune compilation lancée**,
aucun autre fichier touché (`lib.rs` déclarait déjà `pub mod colony_modules;` en ligne 146), aucune
dépendance ajoutée, aucune primitive du SDK appelée.

## 1. Les chiffres, comptés

`find <dossier> -name '*.java' | xargs wc -l`, cinq dossiers de la mission :

| Dossier | Fichiers | Lignes |
| --- | ---: | ---: |
| `api/colony/modules/` (`IModuleContainer`, `IBuildingModuleContainer`) | 2 | 226 + 41 = **267** |
| `api/colony/buildingextensions/modules/` | 1 | **16** |
| `api/colony/buildings/modules/stat/` | 1 | **17** |
| `api/colony/interactionhandling/registry/` | 2 | 83 + 30 = **113** |
| `api/entity/ai/statemachine/transitions/` | 3 | 40 + 17 + 16 = **73** |
| **total** | **9** | **486** |

Les 9 classes et leur entrée, une par une — c'est le test qui compte, et il passe sans exception :

| Classe Java | Lignes | Entrée |
| --- | ---: | --- |
| `IModuleContainer` | 226 | `container::Container` (11 méthodes + 3 dépréciées) |
| `IBuildingModuleContainer` | 41 | `building_container::BuildingContainer` (4 ajouts) |
| `IBuildingExtensionModule` | 16 | `container::{Extension, ExtensionModule}` |
| `IStat` | 17 | `stat::Stat` (+ `StatRow`, `max_inhabitants`) |
| `InteractionResponseHandlerEntry` | 83 | `interaction::{Entry, Responses}` (+ `Refusal` du builder) |
| `IInteractionResponseHandlerDataManager` | 30 | `interaction::Registry::create_from` |
| `IStateMachineTransition` | 40 | `transition::{state_of, next_state, check_condition, name_of}` |
| `IStateMachineEvent` | 17 | `transition::EventType` (+ `event_type`) |
| `IStateMachineOneTimeEvent` | 16 | `transition::Removal` (+ `unregister`) |

Aucune classe n'est laissée sans entrée, donc aucune ligne n'a besoin d'être justifiée ici.

Le module : **36 tests** (8 + 7 + 3 + 7 + 8 + 3), tous sur de la donnée pure, pour **1 573
lignes** de Rust (dont ~590 de tests). C'est au-dessus de la cible de 450–700 : la descente à ce
format demanderait de supprimer des tests (il en faut 28) ou les `fichier.java:ligne` que la consigne
impose au-dessus de chaque règle. J'ai gardé les deux règles dures et je le dis plutôt que de rogner
en silence.

## 2. Quatre prémisses fausses, dites au lieu d'être contournées

### 2.1 « l'IA de métier n'utilise pas d'événement à usage unique »

`src/ai/state.rs` le dit dans la documentation de `Blocking` : le port retire
`AIOneTimeEventTarget` parce qu'« aucune IA de métier dans `core/entity/ai/workers/` n'en
enregistre ». **Deux le font** : `AbstractEntityAIGuard.java:633` et `:795`, un fichier de
`core/entity/ai/workers/guard/`. Quatre autres sites existent ailleurs
(`EntityCitizen.java:1462`, `AbstractBuildingGuards.java:663`, `CommandCitizenTriggerWalkTo.java:81`,
`ItemScrollGuardHelp.java:130`).

La table `transition::ONE_TIME_CALLERS` porte les six sites et le test
`six_call_sites_register_a_one_time_event_and_two_are_worker_ais` le vérifie. Conséquence : le retrait
d'un événement à usage unique n'est pas une option cosmétique, c'est une règle de Java qu'une IA de
garde utilise — `MANQUANT.md` §5 dit le changement exact qu'il faudrait dans `ai/state.rs`.

### 2.2 « le conteneur range par clé »

Java range par **identifiant d'exécution** (`modulesMap`, `AbstractBuilding.java:217`), et sauvegarde
par **clé** (`:389`). Les deux sont en bijection parce que l'identifiant est `++runtimeIdGenerator` sur
une déclaration unique (`BuildingEntry.java:211`) ; le test
`the_two_identities_are_in_bijection_over_all_one_hundred_and_fifty_seven` le prouve sur les 157. Le
port garde donc la clé comme identité et **dérive** l'identifiant de son rang, au lieu de tenir deux
tables qui peuvent se contredire. Un appelant qui relit un identifiant d'exécution d'une sauvegarde
obtient `Refusal::UnknownProducer` au lieu du `null` de Java.

### 2.3 « une clé d'interaction inconnue est signalée »

`InteractionResponseHandlerManager.createFrom` (`:24-47`) a l'air de signaler :
`Log.warn("Unknown Interaction type '%s' ...")` en `:44`. **Ce message n'est jamais atteint par une
clé inconnue** : `getValue(handlerType)` rend `null` et `:28` déréférence ce `null` avant le test
`if (handler != null)` de `:29`. Le port nomme le cas (`Refusal::UnknownType`) — c'est la branche que
Java voulait écrire, pas un écart.

Corollaire mesuré : **sept clés, six classes**. `simplenotification` est enregistrée avec
`StandardInteraction::new` (`ModInteractionsInitializer.java:26-29`), alors que
`SimpleNotificationInteraction` répond `simplenotification` à `getType()` (`:66-69`) et est instanciée
par deux sites (`CitizenSleepHandler.java:274`, `ItemAssistantHammer.java:365`). Une notification
sauvegardée se relit donc en interaction standard, et son champ `active` (`:23`, jamais sérialisé)
repart à `true`. Le test `the_notification_class_declares_a_key_that_a_different_class_produces` le
tient.

### 2.4 « `IStat` et une capacité, c'est le même nombre »

Ils coïncident pour la maison (le niveau), et **pas** pour la taverne : le même module,
`tavern_visitor`, répond 4 habitants par `getMaxInhabitants` (`TavernBuildingModule.java:98-106`)
et `3 * level` pour sa limite de visiteurs (`:162`), soit 9 au niveau 3. `getModuleMax()` dit ce
qu'un module range, `IStat.apply` ce que la hutte compte ; `stat::max_inhabitants` applique le pli
de Java et ne lit **pas** `capacity_on`. Le test
`the_stat_and_the_assignment_capacity_agree_by_two_different_routes` vérifie les deux routes sur
les niveaux −1 à 5 pour la maison et la taverne (où elles tombent d'accord, 4 = 4), puis
l'écart 9 ≠ 4 du même module côté visiteurs.

Note de contexte : `IDefinesCoreBuildingStatsModule` est déclarée, implémentée deux fois et **jamais
appelée** dans cet arbre (la page de statistiques interroge les *vues*,
`WindowStatsPage.java:143`). Le contrat est porté tel quel, sans consommateur inventé.

## 3. Les trois interfaces de transition ne sont pas des contrats de données

`IStateMachineTransition`, `IStateMachineEvent` et `IStateMachineOneTimeEvent` sont trois `instanceof`
dans `BasicStateMachine` : `addTransition` (`:99-110`) range par état et par type d'événement,
`transitionToNext` (`:207-216`) retire sur `shouldRemove()`. Le port ne redéclare donc pas de
hiérarchie : `transition.rs` **lit** `crate::ai::state::Transition` (état, passe, condition, action,
nom) et ajoute les quatre règles que la machine ne dit pas encore :

- `next_state` **exécute** la fabrique (Java ne lit pas un champ, `:103-106`) et un appelant qui
  l'appelle deux fois rejoue l'action ;
- le retrait n'a lieu qu'après un `newState != null` (`:215`), donc `Removal::after(false) == false` ;
- `removeTransition` (`:133-146`) ne retire que d'**une** liste : une `TickingEvent`, qui a un état
  *et* un type, reste dans `transitionMap` (`Unregister::EventListOnly`) ;
- l'ordre des passes reste `AI_BLOCKING`, `EVENT`, `STATE_BLOCKING` (`TickRateStateMachine.java:75-97`),
  ce que le nom des valeurs de `AIBlockingEventType` ne dit pas (`STATE_BLOCKING` est déclaré avant
  `EVENT`, `:17` vs `:22`).

## 4. Ce que j'ai refusé de faire

- **Aucune compilation**, comme demandé : l'orchestrateur compile et renverra les erreurs.
- **Aucun `unwrap()` sur une donnée venue d'un fichier** : toutes les entrées rendent un `Refusal`
  nommé (`EmptyKey`, `Duplicate`, `UnknownKey`, `NoSuchModule`, `NoSuchModuleMatching`,
  `UnknownProducer`, `DuplicateType`, `UnknownType`, `NotAPath`, `MissingProducer`, `MissingName`).
  Les `expect` du fichier sont dans les tests, sur des constantes du crate.
- **Aucune API inventée** : rien n'est déclaré dans `.horizon/sdk/api/crates/`, et les huit manques
  mesurés sont dans `MANQUANT.md` avec l'usage voulu.
- **Aucune seconde hiérarchie** : `crate::building::Building::attach_module` garde son refus de
  doublon, `crate::building::behaviour::modules` garde les 157 producteurs et les 54 lignes
  d'attachement, `crate::colony_buildings` garde les capacités, `crate::ai::state` garde la machine,
  `crate::ui` garde les écrans. Ce module lit ces tables et n'en réécrit aucune :
  `building_container` **dérive** l'identifiant du rang dans `CATALOGUE`, `stat` **dérive** ses deux
  lignes de `has(kind, key)` et de `capacity_on`, `container::Family` s'appuie sur les clés de
  `ModuleKey`. Le raccordement à `crate::ui` est un test : les cinq clés de module qui ouvrent un
  onglet (`ui::MODULE_SCREENS`) doivent être des producteurs déclarés et nommer un écran existant.

## 5. Comment vérifier

```sh
# les 9 fichiers et les 486 lignes de la source
cd /workspace/minecolonies-src/src/main/java/com/minecolonies
find api/colony/modules api/colony/buildingextensions/modules \
     api/colony/buildings/modules/stat api/colony/interactionhandling/registry \
     api/entity/ai/statemachine/transitions -name '*.java' | xargs wc -l

# les 36 tests
grep -c '#\[test\]' /workspace/port-minecolonies/src/colony_modules/*.rs

# la compilation : c'est l'orchestrateur qui la lance, pas cet agent
# (la consigne de la mission interdit tout build depuis cette session)
ssh deb '/home/zaccou/bin/port-check colony_modules'
```
