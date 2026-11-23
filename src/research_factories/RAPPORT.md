# Rapport — les trois fabriques de recherche

## Ce qui est porté, et la mesure

| Java | Lignes | Port |
| --- | --- | --- |
| `api/research/factories/package-info.java` | 3 | cette documentation de module |
| `IGlobalResearchFactory` | 119 | `global::read` — 12 slots, 5 refus nommés + 4 vérifications de table |
| `ILocalResearchFactory` | 57 | `local::read` — 5 slots (3 lus), `verify` qui refuse un enregistrement orphelin |
| `IResearchEffectFactory` | 50 | `effect::read` — 2 slots, `short_id` qui raccorde aux clés de la colonie |
| `core/research/GlobalResearchFactory` | 254 | lus pour les 12 slots, le format des ResourceLocation et les 16 tags |
| `core/research/LocalResearchFactory` | 104 | lus pour les 5 tags et l'ordinal d'état |
| **une implémentation pour `IResearchEffectFactory`** | **0** | — (voir prémisse 2) |

**229 lignes d'interfaces, 358 d'implémentations, une interface sans implémentation.**
Le port ajoute `read(Factory, &[Fact])`, l'entrée unique : 21 tests, dont deux qui
parcourent les 217 lignes de la table.

## Prémisse 1 — « le minimum d'arguments est la constante » : faux

`Constants.java:40` déclare `PARAMS_GLOBAL_RESEARCH = 5`, et
`IGlobalResearchFactory.java:22-85` lit `context[0]` à `context[11]`. Le garde est
`if (context.length < PARAMS_GLOBAL_RESEARCH)`, donc **douze valeurs de contexte sur
douze sont lues après un contrôle qui en exige cinq** : avec sept arguments, la
deuxième lecture de `context[7]` lève `ArrayIndexOutOfBoundsException`, pas
l'`IllegalArgumentException` annoncée, et le message affiché parle de « Only 5 ».

`Constants.java:41` déclare `PARAMS_LOCAL_RESEARCH = 3`, et
`ILocalResearchFactory.java:36-39` lit `context[4]` : **trois arguments, le minimum
documenté, lèvent toujours**. La fabrique locale n'est utilisable qu'avec cinq
valeurs alors qu'elle en annonce trois.

Le port compte les slots qu'il lit effectivement (`Factory::slots` = 12, 5, 2),
garde la constante de Java (`Factory::declared_args` = 5, 3, 2) et refuse
`TooFewArguments` sur le premier compte. Le test
`the_declared_count_is_not_the_count_read` pin les six nombres, et
`the_guard_counts_the_slots_it_reads` pin les trois refus.

## Prémisse 2 — « la troisième fabrique crée des effets » : elle n'existe pas

`grep -rln "ResearchEffectFactory" src/main/java` rend **un seul fichier** :
l'interface elle-même. Aucune classe ne l'implémente, et
`StandardFactoryControllerInitializer.java:68-69` enregistre deux fabriques, pas
trois. C'est une signature sans producteur.

Conséquence directe : **rien ne dit ce que doit être son `Object`**. Le port choisit
`f64` (le champ `double effect` de `GlobalResearchEffect.java:60`, lu comme tel en
`:93` et `:124-127`) et le documente. Un effet d'une autre forme demandera sa
propre porte : `MANQUANT.md`, entrée 4.

## Prémisse 3 — « `serialize` écrit la ligne » : le NBT écrit n'importe quoi

Trois `map` sur trois construisent un compound local et **rendent celui du dehors**
(`GlobalResearchFactory.java:83-89`, `:92-98`, `:101-107`) :

```java
final CompoundTag costCompound = new CompoundTag();
costCompound.putString(TAG_COST_TYPE, cost.getType().getRegistryName().toString());
costCompound.put(TAG_COST_NBT, cost.writeToNBT());
return compound;            // :88 — costCompound n'est jamais lu
```

Les quatre listes (`cost`, `requirements`, `effects`, `hasResearchedChild`)
contiennent donc *n* copies du compound extérieur — celui qui n'a encore que ses
douze champs scalaires. Relu (`:140-142`), chaque élément répond `""` pour
`cost-type`, le registre ne connaît aucune entrée sous ce nom et rend `null`, que la
ligne suivante déréférence.

Cette paire NBT est aussi **celle que rien n'appelle** : l'arbre global n'est jamais
écrit dans une sauvegarde (il vient des données), et sa synchronisation passe par
`serializeNetworkData` (`GlobalResearchTree.java:242`) → la surcharge
**paquet** (`:158-199`), qui elle fonctionne. Le port écrit la forme voulue, ne porte
aucun écrivain pour la forme cassée, et le dit : `mod.rs`, prémisse 3.

## Prémisse 4 — « les fabriques sont le point d'entrée » : personne ne les appelle

Le contrôleur sait router vers la surcharge à contexte
(`StandardFactoryController.java:348-356`, `factory.getNewInstance(this, input,
context)`). Mais sur les quarante-quatre appels `getNewInstance` de l'arbre, **aucun
ne nomme un type de recherche** : le seul chemin vivant vers ces deux fabriques est
`deserialize` par identifiant de sérialisation — 28 pour la globale
(`SerializationIdentifierConstants.java:36`), 29 pour la locale (`:37`), et seule
la seconde est réellement empruntée (`LocalResearchTree.java:351`, `:366`).

Donc ce module ne **restaure** pas un chemin perdu : il en **définit** un. Les refus
qu'il nomme sont ceux que l'interface promettait (bon nombre de paramètres, bonne
classe par slot) plus ceux que le code livré ne fait pas (un id qui n'est pas une
resource location, une profondeur hors `1..=6`, un ordre qui ne tient pas dans un
`u16`, un effet qu'aucune catégorie ne déclare).

## Prémisse 5 — une racine n'a pas de forme à douze slots

Le slot 1 est contrôlé par `context[1] instanceof ResourceLocation`
(`IGlobalResearchFactory.java:32-35`), alors que la surcharge typée documente
`parent` comme « or null if not » (`:93`) et que dix-neuf lignes de la table sont
des racines. `deserialize` évite le problème en appelant directement la surcharge à
douze arguments (`GlobalResearchFactory.java:138`).

`global::read` garde le contrôle de Java et refuse donc les 19 racines, avec
`Null` au slot 1 ; `Global::of` émet `Fact::Null` à cet endroit, et le test
`every_child_row_round_trips_and_every_root_stops_at_slot_one` parcourt les 217
lignes pour montrer lesquelles passent (198) et lesquelles s'arrêtent (19).

## Un détail de nommage qui vaut une ligne

Le slot 7 s'appelle `onlyChild` côté fabrique et `exclusiveChildResearch` côté
JSON (`ResearchListener.java:280`, l'argument `RESEARCH_EXCLUSIVE_CHILD_PROP`) : c'est
le **même champ**, et il vit sur la ligne de l'enfant alors que `canResearch` le lit
sur la ligne du **parent** (`GlobalResearch.java:164-165`). Le port garde la lecture
du chargeur : le drapeau est `research::tree::Flags::EXCLUSIVE`, sur la ligne qui le
déclare, et `gate::may_start` en fait la quatrième règle. Rien n'est dupliqué ici :
`Global::flags` est ce drapeau et `flags_text` l'écrit `x`.

## Ce que le port ajoute, et pourquoi ce n'est pas une invention

Deux refus n'ont aucun équivalent Java, et chacun est une conséquence directe de
« la table est compilée » ; le troisième est l'inverse — Java est plus permissif :

- `FactoryError::UnknownRow` + `Disagrees` (`Global::verify`, `Local::verify`) — Java
  range la ligne lue dans sa `HashMap` et se contente d'un `Log.error("Duplicate
  research key")` (`GlobalResearchTree.java:109-114`). Le port n'a pas de map à
  corriger : il a une table, donc une déclaration qui la contredit est refusée champ
  par champ.
- `effect::short_id` — Java porte trois noms pour un effet (la ligne de l'arbre, le
  `ResourceLocation` `minecolonies:effects/…`, la clé de la map de la colonie) et
  laisse deux modules les rapprocher. Ici les deux formes arrivent à la même porte,
  qui rend le chemin court et refuse ce qu'aucune catégorie ne déclare. Le test
  `the_short_path_inverts_the_registry_derivation` fait l'aller-retour sur les 106
  catégories avec `research_api::registry::effect_id_of`.
- `branch_of` (`mod.rs`) — Java accepte **n'importe quel** identifiant de branche :
  `addBranchData` ouvre une `HashMap` de plus (`GlobalResearchTree.java:132-136`), et
  un enregistrement dont la branche n'existe pas est gardé tel quel puis ajouté à la
  fin de `readFromNBT` (`LocalResearchTree.java:413`), ses effets de recherche
  terminée silencieusement sautés. Le port, qui a quatre branches et pas une map,
  exige l'espace de noms du mod ou celui que `:371` ré-écrit (`contains("minecraft")`,
  littéralement), et refuse le reste par son nom.

## Ce qui est laissé aux modules voisins, exprès

| Question | Module |
| --- | --- |
| l'état et l'avancement d'une recherche | `research::progress::{Progress, State}` — les cinq slots n'en portent aucun |
| les forces déjà appliquées, et qui gagne | `research::progress::Effects` (`apply` garde la plus grande magnitude) |
| la dérivation `ns:effects/path` | `research_api::registry::effect_id_of` — `short_id` en est l'inverse |
| les lignes de l'arbre | `research::tree::TABLE` — 217 lignes, rien n'est recopié ici |
| les cinq règles de départ | `research::gate` — `read` refuse la forme, pas le droit de commencer |

## Ce qui n'a pas été compilé

La consigne de cette session interdit de lancer une compilation (l'hôte a gelé deux
fois sous deux builds simultanés). Le code a été relu, pas compilé : la boucle
`port-check` reste à faire côté orchestrateur.
