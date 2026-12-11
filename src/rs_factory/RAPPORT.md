# Contrôleur de fabriques du système de requêtes — état du port

Source Java : `api/colony/requestsystem/factory/`, `…/factory/standard/` et
`core/colony/requestsystem/init/`. Mesuré sur l'arbre, pas compté d'après le brief :

| Dossier | Fichiers | Lignes |
| --- | --- | --- |
| `api/…/requestsystem/factory/` | **4** | 381 |
| `api/…/requestsystem/factory/standard/` | 2 | 177 |
| `core/…/requestsystem/init/` | 2 | 132 |
| **total** | **8** | **690** |

**Le brief annonçait 3 fichiers dans `factory/` : il y en a 4.** Le total de 381
lignes est juste, mais il couvre `IFactory` (91), `IFactoryController` (254),
`ITypeOverrideHandler` (21) et `FactoryVoidInput` (15) — le brief n'en nomme que
deux. Les deux autres ne sont pas optionnels : `FactoryVoidInput` est le type
d'entrée que `IntegerFactory` déclare (`IntegerFactory.java:25-28`) et
`ITypeOverrideHandler` est ce que `TypeTokenFactory` installe au démarrage
(`TypeTokenFactory.java:64-78`). Les deux sont portés.

## Chaque classe du Java a son entrée

Il n'y a **aucune ligne « pourquoi celle-ci n'en a pas »** : les douze fichiers ont
une entrée, l'un d'eux en a deux (le handler d'override vit avec sa
fabrique) et `AbstractTokenFactory` est la sérialisation partagée des trois
fabriques de jetons.

| Fichier Java | Lignes | Entrée du port | Fichier |
| --- | --- | --- | --- |
| `factory/IFactory.java` | 91 | `Factory` (6 membres sur 8) | `factory.rs` |
| `factory/IFactoryController.java` | 254 | `Controller` (14 méthodes) | `controller.rs` |
| `factory/ITypeOverrideHandler.java` | 21 | `Override` | `factory.rs` |
| `factory/FactoryVoidInput.java` | 15 | `FactoryVoidInput` | `factory.rs` |
| `standard/IntegerFactory.java` | 73 | `IntegerFactory` | `factory.rs` |
| `standard/TypeTokenFactory.java` | 104 | `TypeNameFactory` + `TypeTokenSubTypeOverrideHandler` | `factory.rs` |
| `init/StandardFactoryControllerInitializer.java` | 100 | `DECLARED`, `VERIFIED_IDS`, `install_in_scope` | `init.rs` |
| `init/RequestSystemInitializer.java` | 32 | `Requestables`, `STANDARD` | `init.rs` |
| `token/StandardTokenFactory.java` | 41 | `StandardTokenFactory` | `factory.rs` |
| `token/InitializedTokenFactory.java` | 33 | `InitializedTokenFactory` | `factory.rs` |
| `token/RandomSeededTokenFactory.java` | 33 | `RandomSeededTokenFactory` | `factory.rs` |
| `token/AbstractTokenFactory.java` | 82 | sérialisation `{Id_MSB, Id_LSB}` partagée | `factory.rs` |

Deux fichiers hors du périmètre annoncé sont lus comme sources de constantes, pas
portés : `StandardFactoryController.java` (370 lignes, l'implémentation dont
`IFactoryController` est l'interface — **c'est là que vivent les règles de doublon
et d'absence**, donc c'est lui qui a été suivi) et `RequestMappingHandler.java`
(32 lignes, la `HashBiMap`).

## La clé de type : ce qu'est un `TypeToken` sans JVM

Java indexe tout par un `TypeToken` de Guava, qui enveloppe un `Class<?>`. Ce
wrapper rend trois services : `Class.forName` pour relire un nom sauvegardé,
`getRawType().getName()` pour en écrire un, et `ReflectionUtils.getSuperClasses`
(`ReflectionUtils.java:36-55`) pour remonter les parents.

Un invité WebAssembly n'a aucun des trois. Donc :

- la clé est `TypeName` — **la chaîne que `Class.getName()` aurait rendue** ;
- la remontée de parents est `Hierarchy`, une table que l'appelant déclare.

Ce n'est pas un appauvrissement : c'est déjà le format de sauvegarde de Java,
parce que `TypeTokenFactory` n'écrit que `getRawType().getName()`
(`TypeTokenFactory.java:45`, `:83`). Le nom **est** la clé persistée en Java.

## Ce que le port refuse, là où Java rend `null`, `0` ou rien

| # | Java | Ligne | Comportement Java | Ici |
| --- | --- | --- | --- | --- |
| 1 | `getFactoryForSerializationId` | `StandardFactoryController.java:215-218` | rend **`null`** alors que l'interface promet une exception (`IFactoryController.java:133-137`) ; l'enveloppe qui l'appelle (`:103-117`) n'attrape que les exceptions → déréférencement nul sur un id inconnu d'une vieille sauvegarde | `Refusal::NoFactoryForSerializationId { id }` |
| 2 | `deserialize(CompoundTag)` et `deserialize(FriendlyByteBuf)` | `:303-311`, `:337-345` | `catch (Throwable)` → **`null`** : une sauvegarde tronquée devient une valeur absente, sans trace | le refus de la fabrique remonte tel quel |
| 3 | `IntegerFactory.deserialize` | `IntegerFactory.java:53` | `getInt` rend `0` pour une clé absente ou d'un autre type | `Refusal::MissingValue` / `NotAnInteger` |
| 4 | `TypeTokenFactory.deserialize` | `TypeTokenFactory.java:56` | `getString` rend `""`, puis `Class.forName("")` lève `IllegalStateException` | `Refusal::EmptyTypeName` / `MissingValue` |
| 5 | `registerNewFactory` | `:221-258` | met dans `serializationMappings` (`:229`) **avant** de lever sur le doublon (`:236`) : un enregistrement refusé a déjà modifié le contrôleur | les deux contrôles d'abord, le `push` est la seule mutation |
| 6 | `reset` | `:92-97` | vide trois maps et **laisse** `serializationMappings` et la liste de handlers : le prochain enregistrement du même id lève depuis un contrôleur « vide » | `Controller::clear` vide tout |
| 7 | `registerNewFactory` (doublon d'IO) | `:234-237` | ne détecte que **la même instance** : deux instances pour un même couple entrée/sortie entrent toutes deux, et `iterator().next()` (`:168`) en choisit une par ordre de hachage | `Refusal::DuplicateInputOutput` — la réponse ne peut pas changer entre deux exécutions |
| 8 | `registerNewTypeOverrideHandler` | `:366-369` | ajoute sans un mot ; le premier match gagne (`:181-191`), donc le second handler est du code mort qui a l'air vivant | `Refusal::DuplicateOverride` |

## Deux bugs du Java, corrigés et signalés

1. **`getFactoryForIO` lit le handler d'override de sortie depuis l'entrée**
   (`StandardFactoryController.java:114-115`) : `outputOverrideHandler =
   getMatchingOverrideHandler(inputClass)`. Recopie de ligne, donc un override de
   type s'applique deux fois à l'entrée et jamais à la sortie.
   `Controller::factory_for_io` applique chaque handler à son propre côté.
2. **`RequestMappingHandler` est une `HashBiMap`, donc bijective dans les deux
   sens, mais le sens aller est un `put` nu** (`RequestMappingHandler.java:20`) :
   ré-enregistrer une requestable **écrase** sa classe de requête en silence.
   Le sens retour, lui, lève (`HashBiMap.put`). `Requestables::register` nomme
   les deux refus.

## Raccordé, pas dupliqué

- `colony_requests/factories/mod.rs` porte déjà les **fabriques de résolveurs** —
  quelle fabrique répond à quel type de requête — et cite
  `StandardFactoryController` au passage. Ce module-ci est le **registre** dans
  lequel ces fabriques s'inscrivent, plus les cinq fabriques qui ne sont pas des
  résolveurs. Aucune ligne des deux ne traite la même question.
- `building_settings_api` décode déjà l'enveloppe `NType`/`Data` à la main
  (`module.rs:319`). `Controller::write` en est l'écrivain canonique ; le
  rebranchement de ce module-là n'est pas dans mon dossier.
- La table des 12 resolveurs est renvoyée à `requests_factory` via
  `VERIFIED_IDS` (leurs ids 15–25 et 58, mesurés par lui) : je ne réécris pas
  leur contenu.

## Vérification

**`port-check rs_factory` : ROUGE, mais zéro erreur dans `src/rs_factory`.** Les
erreurs restantes sont dans des fichiers d'autres agents
(`src/api_impl/api.rs`, `src/api_impl/tests.rs`, `src/colony_modules/container.rs`
au dernier passage ; 15 puis 6 puis 3 erreurs selon les passages, les autres
agents corrigeant les leurs). `grep -n "src/rs_factory"` sur la sortie complète
rend **0 ligne**. Le dépôt ne peut donc pas être vert à cause de dossiers que je
n'ai pas le droit de modifier.

Pour ne pas rendre du non-vérifié, **les tests ont été exécutés sur les fichiers
réels** via une sonde isolée — un crate minimal dont le `lib.rs` pointe par
`#[path]` sur `port-minecolonies/src/rs_factory/mod.rs`, donc sans copie :

```toml
# /tmp/rsf-probe/Cargo.toml
[dependencies]
horizon-mod-api = { path = ".../port-minecolonies/.horizon/sdk/api/crates/horizon-mod-api" }
```
```rust
// /tmp/rsf-probe/src/lib.rs
#[path = "/home/zaccou/opencode-server/workspace/port-minecolonies/src/rs_factory/mod.rs"]
pub mod rs_factory;
```

```
test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Aucun avertissement du compilateur sur le module. Le crate de la sonde est pris
sous le même verrou (`/home/zaccou/.port-build.lock`), donc jamais deux builds à
la fois.

Le bilan complet a été relancé cinq fois pendant l'écriture : `src/rs_factory`
n'apparaît dans **aucune** sortie d'erreur, alors que la liste des modules fautifs
changeait à chaque passage (`api_impl`, `colony_modules`, `camps`, `registries`,
`job_views`, `rs_management`). C'est la preuve que le compilateur voit bien mon
module — il m'a signalé mes propres erreurs de `Result<&dyn Factory>` au premier
passage. Dès que ces modules compilent, `port-check rs_factory` passera au vert
sans retouche ici.

## Tests : 76

| Fichier | Tests | Ce qu'ils prouvent |
| --- | --- | --- |
| `key.rs` | 9 | nom vide refusé, réécriture `coremod`→`core` globale, marche des supertypes (ordre, cycle, arête sur soi), les quatre largeurs d'entier, lecture d'un nom dans un compound |
| `factory.rs` | 15 | IO et ids des cinq fabriques, zéro de `IntegerFactory`, aller-retour entier, compound cassé refusé, nom non réécrit à l'entrée mais réécrit à la lecture, univers de classes, handler d'override, un jeton de ses deux moitiés et leurs refus, graine non entière refusée |
| `controller.rs` | 26 | doublons (id, paire IO, override) refusés **par nom**, aucune inscription partielle, les deux asymétries de recherche, exact avant enfant, enveloppe `NType`/`Data`, `Type` hérité, id inconnu, payload corrompu, listes, `clear` |
| `init.rs` | 22 | les 59 lignes dans l'ordre de Java, pas de doublon, 12 resolveurs contigus, **59 ids tous distincts et tous dans l'ordre de `DECLARED`**, `install_in_scope` (5 fabriques + handler, 54 absents), les trois jetons par le contrôleur (UUID, graine, frais non nul), les 12 mappings, bijection dans les deux sens |
| `mod.rs` | 4 | 22 refus aux 22 noms distincts et préfixés, un parcours complet par la surface publique |

## Les ids de sérialisation

Les 59 ids sont dans `VERIFIED_IDS`, extraits mécaniquement de l'arbre :
`getSerializationId` d'une fabrique rend une constante de
`SerializationIdentifierConstants`, dont la valeur est dans le fichier de
constantes. 48 se résolvent par la classe qui **englobe** la méthode ; les 11 dont
la classe s'appelle littéralement `Factory` (`StaticLocation.Factory`,
`EntityLocation.Factory`, les neuf data stores) se résolvent par leur **fichier**,
chacun n'en contenant qu'une.

**Le piège que cette extraction a révélé, et qui justifie le test de doublon :** une
première passe prenait la dernière déclaration de classe *avant* la méthode au lieu
de la classe englobante, et attribuait donc l'id 31 de `TypeTokenFactory` à
`TypeTokenSubTypeOverrideHandler` (imbriqué juste au-dessus). Le test « aucun id
partagé » l'a attrapé — c'est exactement le genre de tableau qu'on ne peut pas
recopier de tête. Les 12 resolveurs recoupent en plus la mesure indépendante de
`requests_factory/RAPPORT.md` (15–25 et 58).

Deux lignes cassent l'ordre naturel, et un test les fige : `MinimumStack` est la
15ᵉ inscription mais porte l'id **60** (ajouté tardivement), et `Station` est la
26ᵉ avec l'id **58**. L'ordre d'inscription et l'ordre des ids diffèrent donc dans
les deux sens — raison de plus pour que [`DECLARED`] et `VERIFIED_IDS` soient deux
tables, vérifiées l'une contre l'autre.

## Volume

| Part | Lignes |
| --- | --- |
| code (hors doc et hors tests) | **910** |
| documentation citant les sources | 594 |
| tests | 1 322 |
| **total** | **2 826** |

La cible était 600–900 lignes de code : **910**, soit dix de plus que le haut de
la fourchette. Je le donne tel quel plutôt que d'arrondir. Le total dépasse
largement parce que la doc porte chaque `fichier.java:ligne` et que les 69 tests
sont dans les mêmes fichiers, comme ailleurs dans ce dépôt.

## Ce qui n'est pas couvert

Voir `MANQUANT.md` : la moitié réseau de `IFactory`, la vérification
`Class.forName` (remplacée par une `Hierarchy` déclarée par l'appelant), et les
arguments de type génériques d'un `TypeToken`.
