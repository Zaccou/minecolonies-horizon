# Les derniers paquets isolés — état du port

Sources Java mesurées le 23/11/2026 (`wc -l`), pas estimées :

| Paquet | Fichiers | Lignes | Ce que c'est |
| --- | --- | --- | --- |
| `api/colony/requestsystem/location/` | 3 | 101 | `ILocationFactory` 46, `ILocation` 37, `ILocatable` 18 |
| `core/colony/interactionhandling/registry/` | 3 | 66 | `InteractionResponseHandlerManager` 49, `IInteractionResponseHandlerRegistry` 13, `package-info` 4 |
| `core/compatibility/journeymap/` | 13 | 2 552 | `package-info` 12, puis `v5/` 971 et `v6/` 1 270 — deux générations de la même API |
| **Total** | **19** | **2 719** | dont 16 lignes de `package-info` |

**La prémisse de la mission est fausse sur deux paquets sur trois, et je le dis plutôt
que de la contourner.** Le brief annonçait « trois paquets que rien ne couvre », 3 classes /
101 lignes, 3 classes / 66 lignes et « 1 classe, 12 lignes ». Mesuré :

- `journeymap/` fait **2 552 lignes**, pas 12 : les 12 lignes sont son `package-info.java`,
  qui est un commentaire. Il est **déjà porté** (`compatibility::markers`, 1 248 lignes,
  31 tests) et ses primitives manquantes sont déjà nommées une par une.
- `interactionhandling/registry/` est **déjà porté deux fois** : `manager_03::interaction`
  (519 lignes, 7 tests) et `colony_modules::interaction` (381 lignes, 7 tests). Une
  troisième copie ne serait pas un portage, ce serait un fork.
- `location/` est porté **à moitié** : `ILocation` et `StaticLocation` sont dans
  `rs_management::requester` ; `ILocatable` et `ILocationFactory` n'étaient nulle part.

Ce module ne refait donc rien : il porte ce qui reste, et il nomme où le reste vit.

## 1. Ce qui était déjà couvert, avec la preuve

| Classe Java | Où c'est répondu | Preuve |
| --- | --- | --- |
| `ILocation` (position, dimension, `isReachableFromLocation`) | `rs_management::requester::Location` | `requester.rs:78-140`, `reachable_from` `:102-109`, test `:385-395` pour `StaticLocation.java:67-70` |
| `StaticLocation` (les deux clés NBT, l'id 3) | `rs_management::requester::Location::{to_tag,from_tag}` | `requester.rs:110-140`, `StaticLocation.java:118-119`, `:156-157` |
| `InteractionResponseHandlerManager.createFrom` | `manager_03::interaction::load` | `interaction.rs:239-255` |
| les 7 ids de `ModInteractionResponseHandlers` | `manager_03::interaction::Kind` **et** `colony_modules::interaction::TypeKey` | `interaction.rs:66-135` / `:36-68` |
| `InteractionResponseHandlerEntry` (producteur par clé) | `colony_modules::interaction::{Entry, Registry}` | `interaction.rs:138-233` |
| `InteractionResponseHandlerEntry.Builder` (`Validate.notNull`) | `colony_modules::interaction::Refusal::{MissingProducer,MissingName}` | `interaction.rs:205-207` |
| la classe qui produit chaque clé, et le quirk `simplenotification` | les deux modules le portent | `manager_03/interaction.rs:21-33`, `colony_modules/interaction.rs:20-23` |
| les 4 réponses standard de `StandardInteraction` | `colony_modules::interaction::STANDARD_RESPONSES` | `interaction.rs:113-118` |
| `ChatPriority` (5 valeurs, `getPriority()` = ordinal) | `ui_window_05::interaction::ChatPriority` | `interaction.rs:70-135` |
| la porte de navigation `priority <= CHITCHAT` | `ui_window_05::interaction::ChatPriority::is_small_talk` | `interaction.rs:117-120`, `WindowInteraction.java:97` |
| `hasVisibleStatus` côté icône | `render::above::visible` (reçoit le booléen) | `above.rs:99-115` |
| les 4 surfaces JourneyMap + les 13 options | `compatibility::markers` | `markers.rs:1-1248`, `compatibility/MANQUANT.md` §2-§5 |

## 2. Ce que ce module porte

| Fichier | Contenu | Java |
| --- | --- | --- |
| `location.rs` | `check_context` (les deux arités d'`ILocationFactory`), `static_location`, `Locatable` (`ILocatable`), `TrackedEntity` (`EntityLocation` : position/dimension vivantes, comparaison, deux longs), les ids 3 et 4 | `location/ILocationFactory.java:27-45`, `location/ILocatable.java:8-17`, `StaticLocation.java:23`, `:179-205`, `EntityLocation.java:34-198`, `SerializationIdentifierConstants.java:11-12` |
| `book.rs` | `Chat` (id = l'enquête, priorité, réponses, `display_at`), `Book` (ajout dédupliqué, enfants, ordre, les trois portes), `priority_at` (index → priorité), les 4 clés et les 3 délais | `CitizenDataView.java:378-379`, `:464-520`, `CitizenData.java:367-375`, `:1713-1724`, `ServerCitizenInteraction.java:46`, `:98-161`, `AbstractInteractionResponseHandler.java:117`, `:135`, `StandardInteraction.java:22-32` |
| `journeymap.rs` | les 4 surfaces publiées, leur `fichier.java:ligne`, la section de `MANQUANT.md` qui mesure chacune, et `bridge()` qui rend le refus | `ColonyBorderMapping.java:1-476`, `ColonyDeathpoints.java:164-189`, `JourneymapPlugin.java:82`, `:85-160` |
| `mod.rs` | `Refusal` à 9 variantes nommées, chacune avec ses lignes Java | — |

**Raccordé, pas dupliqué** : `Location` reste dans `rs_management` (`static_location` en
rend une, il n'en réécrit pas) ; `ChatPriority` reste dans `ui_window_05` (`book` l'importe) ;
le registre des 7 clés reste dans les deux modules existants ; les 4 surfaces JourneyMap
restent dans `compatibility::markers`.

**Ce que ce module rétrécit** : `ui_window_05/MANQUANT.md` §6 réclame « un gestionnaire
d'interaction — l'enquête, la liste des réponses, la priorité, `isVisible`,
`onClientResponseTriggered` ». `Chat` en fournit quatre des cinq (l'enquête est son `id`,
la liste est `responses`, la priorité est `priority`, `isVisible` est `visible_at`) ; il
manque l'envoi client, qui est la §5 du même fichier (aucune route client → serveur).

## 3. Chaque classe du périmètre a sa ligne

| Classe Java | Où |
| --- | --- |
| `location/ILocation` | porté ailleurs : `rs_management::requester::Location` |
| `location/ILocatable` | `misc_api::location::Locatable` — **aucun implémenteur dans tout l'arbre Java** (`grep -rn ILocatable` ne rend que sa déclaration) |
| `location/ILocationFactory` | `misc_api::location::check_context` (les deux arités) + les ids 3/4 |
| `interactionhandling/registry/InteractionResponseHandlerManager` | porté ailleurs, deux fois : `manager_03::interaction`, `colony_modules::interaction` |
| `interactionhandling/registry/IInteractionResponseHandlerRegistry` | porté ailleurs : le `Registry` de `colony_modules::interaction` (13 lignes de Java, une méthode `getInstance`) |
| `interactionhandling/registry/package-info` | rien à porter (un commentaire) |
| `compatibility/journeymap/package-info` | `misc_api::journeymap` (doc) |
| `journeymap/v5/` + `v6/` (12 fichiers) | porté ailleurs : `compatibility::markers` ; l'absence de primitive est `MANQUANT.md` §2-§5, et `journeymap::bridge` la nomme à l'appel |
| `locations/StaticLocation` | porté ailleurs : `rs_management::requester::Location` + `static_location` |
| `locations/EntityLocation` | `misc_api::location::TrackedEntity` |

## 4. Les règles qui valent d'être écrites

1. **Deux arités, une règle.** `ILocationFactory.getNewInstance` lève si le contexte n'est
   pas vide (`:29-32`), `StaticLocation.Factory` lève s'il n'y en a pas exactement un
   (`:181-184`). `check_context(wanted, context)` est les deux.
2. **Deux défauts silencieux deviennent des refus.** `Level.OVERWORLD` quand aucun contexte
   n'est donné (`StaticLocation.java:202-205`) et `BlockPos.ZERO` + `OVERWORLD` quand
   l'entité a disparu (`EntityLocation.java:76-78`, `:97-99`). Une demande dont la dimension
   n'a jamais été nommée ne doit pas se relire dans l'overworld.
3. **La comparaison d'une entité est asymétrique.** `StaticLocation` compare les dimensions
   et rien d'autre ; `EntityLocation` exige en plus que l'entité soit là (`:117`). Une
   entité disparue ne joint rien — c'est la moitié que Java fait bien avant de la saper en
   rendant `OVERWORLD` depuis `getDimension()`.
4. **L'ordre est décroissant, les ex æquo ne sont pas ordonnés.** `CitizenDataView.java:379`
   trie une copie en `-priorité` et `List.sort` est stable ; mais la carte du client est une
   `LinkedHashMap` remplie depuis le réseau (`:120`) et celle du serveur est une `HashMap`
   (`CitizenData.java:236`), donc l'ordre des ex æquo est celui, arbitraire, de la `HashMap`.
   Le port garde l'ordre d'insertion et le dit.
5. **Trois portes, trois seuils.** `>= IMPORTANT` (`:474`), `>= CHITCHAT` (`:498`), et
   « n'importe quelle primaire » (`:516`) ; les trois rendent `false` sur une liste vide
   avant de lire une priorité. C'est le calcul que `render::above::above` attend en
   booléens (`above.rs:123-144`).
6. **Un clic est un index, et Java ne le borne pas.** `getPossibleResponses().get(responseId)`
   (`ServerCitizenInteraction.java:132`) sur un `int` venu du réseau : `List.get` lève.
   `Chat::answer` refuse en nommant l'index et le nombre offert.
7. **Les quatre réponses standard ne sont pas quatre cas mais trois délais.** Six heures
   pour *ignore*, une heure pour *remind me later*, cinq minutes pour *okay* **et** *skip*
   (`:147-159`), décidés sur la **clé de traduction** et jamais sur le texte (`:143`) :
   une réponse littérale ne déclenche rien, exactement comme en Java.
8. **`isVisible` est un `<` strict.** `displayAtWorldTick == 0 || displayAtWorldTick <
   gameTime` (`:100`) : l'option revient le tick **après** celui qu'on lui a donné.
9. **`triggerInteraction` jette en silence.** `isValid` faux et « déjà dans la carte » sont
   deux `if` sans message (`CitizenData.java:1715`) ; les enfants, eux, ne sont ni validés
   ni dédupliqués et un `put` **remplace** l'option de même clé (`:1718-1721`).
10. **La priorité sauvegardée est un ordinal, relu par index** (`:117`, `:135`) : une valeur
    hors de `0..5` est une `ArrayIndexOutOfBoundsException` au chargement du citoyen.

## 5. Ce que ce module ne porte pas

`MANQUANT.md` M-1 (l'enquête ne peut pas s'écrire comme Java l'écrit), M-2 (la suite d'une
réponse, `getResponseResult`, n'est pas représentable), M-3 (le validateur est un prédicat
sur un citoyen) et M-4 (les quatre primitives de carte, une par surface JourneyMap). Le reste est ailleurs et
cité : l'envoi client → serveur (`ui_window_05/MANQUANT.md` §5), les primitives de carte
(`compatibility/MANQUANT.md` §2-§5), la passe de retrait des parents
(`CitizenData.java:1697-1707`, qui a besoin de M-2).

## 6. Mesures

| Fichier | Lignes | Dont doc | Tests |
| --- | --- | --- | --- |
| `mod.rs` | 210 | 97 | 3 |
| `location.rs` | 353 | 121 | 7 |
| `book.rs` | 546 | 150 | 10 |
| `journeymap.rs` | 140 | 48 | 2 |
| **Total** | **1 249** | **416** | **22** |

**C'est au-dessus des 250-400 lignes demandées, et je le signale plutôt que de le
masquer.** Le budget supposait trois paquets non portés de 179 lignes au total ; mesuré,
deux le sont déjà et le troisième en réel fait 2 552 lignes. Ce qui reste à écrire n'est donc
pas du volume de classes mais des **règles** (les 10 du §4), chacune avec sa ligne Java, et
22 tests qui les tiennent. Code seul (hors commentaires) : 723 lignes, dont 481 de tests.
Si le budget est une contrainte dure, les seules coupes sans perte de règle sont les
commentaires de §4 recopiés dans la doc des types — je ne les ai pas coupés parce que
c'est la convention du dépôt (`manager_03::interaction` fait 519 lignes pour 49 lignes de
Java, `rs_management` 2 809 pour 1 341).
