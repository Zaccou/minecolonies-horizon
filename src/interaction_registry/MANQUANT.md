# Ce que le registre d'interactions ne peut pas encore faire

Chaque entrée dit **ce que je voulais faire**, **pourquoi la primitive manque**, et
**où le code irait** quand elle existera. Rien de ce qui suit n'est simulé dans
`src/interaction_registry/`.

## M-1. Lire le texte d'une interaction depuis un NBT

`AbstractInteractionResponseHandler.deserializeNBT` fait
`Component.Serializer.fromJson(compoundNBT.getString(TAG_INQUIRY))`
(`AbstractInteractionResponseHandler.java:127`, `:132`). Une sauvegarde réelle garde
donc **une chaîne JSON de composant** sous `inquiry`, `response` et `nextinquiry`.

Le port n'a pas de lecteur JSON de composant : `mod_api::Text` est une arborescence
construite par le code ou par le fil (`network::common::Component`, dont les
arguments sont déjà aplatis en chaînes, `common.rs:521-522`). `data::COMMON` nomme la
clé, sa source et son défaut, mais **ne parse pas** la valeur.

Ce qu'il faudrait : un `Text::from_json(&str) -> Result<Text, …>` dans le SDK, ou un
parseur de composant dans `crate::network`. Alors `data` pourrait rendre un
`Text` au lieu de laisser l'appelant lire la chaîne.

## M-2. « Ce chunk est-il chargé ? »

`PosBasedInteraction.isValid` commence par
`if (pos != null) { if (!WorldUtil.isBlockLoaded(citizen.getColony().getWorld(), pos)) return true; }`
(`PosBasedInteraction.java:102-108`) : une interaction de position reste **valide**
tant que son chunk n'est pas chargé, même si son validateur dirait non.

Aucune primitive du SDK ne répond « ce bloc est-il chargé ». Le port garde donc les
deux autres branches (`Living::verdict`) et laisse celle-là de côté : un
`PosBasedInteraction` hors chunk serait retiré au premier tick par le port, alors que
Java le garde. C'est le seul écart de comportement connu du balayage.

## M-3. Les 48 prédicats de validation non portés

Six prédicats sont portés en entier (`validators::water_too_far`, `suboptimal_pond`,
`no_hives`, `cavalry_without_mount`, `guard_hut_far`, `request_needs_player`) : leurs
arguments sont exactement les faits que Java lit. Les 48 autres sont **classés, pas
portés** (`validators::REGISTRATIONS`), parce que leur corps traverse des types qui ne
sont pas exposés par le module qui les possède :

| Famille | Ce qu'il faudrait | Où |
| --- | --- | --- |
| `getWorkBuilding().getModule(BuildingModules.X)` (furnace, itemlist, farmer_fields, minetlevels, restaurant menu, enchanter stations…) | l'accès aux **modules** d'un bâtiment ; `crate::buildings_core` porte le bâtiment, pas le catalogue de modules | `crate::building` / `crate::buildings_core` |
| `getWorkBuilding() instanceof BuildingMiner` et ses `getCobbleLocation()`, `getLadderLocation()` | le type vivant du bâtiment ; `colony::Building` ne porte qu'un `kind: String` et une position | `crate::building` |
| `getColony().getServerBuildingManager().getBestBuilding(entity, BuildingHospital.class)` | une recherche de bâtiment par **classe** et une distance entité→bâtiment | `crate::building` |
| `getJob() instanceof JobQuarrier`, `JobCavalry.isMissingMount()`, `JobBeekeeper.checkForBeeInteraction()` | les types de métier ; `crate::jobs` porte les emplois, pas ces accesseurs | `crate::jobs` |
| `RequestUtils.requestChainNeedsPlayer(token, requestManager)` | l'état d'une chaîne de requêtes ; `crate::colony_requests` porte la requête et son état, pas « la chaîne a besoin d'un joueur » | `crate::colony_requests` |
| `citizen.getCitizenHappinessHandler().getModifier(X).getDays()` | les modificateurs de bonheur et leurs compteurs de jours | `crate::citizens` (bonheur) |
| `citizen.getCitizenDiseaseHandler().isSick()` | le gestionnaire de maladie | `crate::citizens` |
| `getColony().getRaiderManager().isRaided()`, `getCitizenMournHandler().isMourning()` | l'état de raid et le deuil | `crate::colony` / `crate::citizens` |
| `citizen.getEntity().isPresent()` et `getCommandSenderWorld().isRaining()` | l'entité vivante et la météo | `crate::citizens` |

Le mécanisme, lui, n'attend qu'un `bool` par option : dès qu'un de ces modules expose
la question, le prédicat se raccorde à `Registry::resolve` sans changer le registre.

## M-4. Les sept `onServerResponseTriggered`

`dispatch::Answer` s'arrête à « cette option, cette réponse ». Les effets sont dans
les classes, pas dans le registre :

| Classe | Effet | Où il est / irait |
| --- | --- | --- |
| `ServerCitizenInteraction.java:130-161` | les quatre réponses standard mettent l'option de côté (6 h / 1 h / 5 min) | **déjà porté** : `misc_api::book::Chat::snooze` |
| `RequestBasedInteraction.java:180-188` | « cancel » passe la requête en `CANCELLED` | `crate::colony_requests` (transition d'état) |
| `RecruitmentInteraction.java:153-212` | consomme le coût, tire le visiteur qui s'enfuit (`BAD_VISITOR_CHANCE = 2`), crée le citoyen | **partiellement porté** : `crate::visitors::enlist` (le tirage et le message) ; il manque la consommation d'inventaire et la création du citoyen |
| `QuestDialogueInteraction.java:100-130` | avance l'arbre de dialogue, `finished`, `setDelay(3 s)` sur l'IA | `crate::quests` (l'arbre de dialogue n'est pas porté) |
| `QuestDeliveryInteraction.java:45-86` | comme ci-dessus, avec `hasItem` / `tryDiscountItem` | `crate::quests` + inventaire du joueur |

Tant que ces effets ne sont pas branchés, `Served::respond` **ne mute rien** : il rend
la résolution. C'est volontaire — un handler qui applique à moitié est pire qu'un
handler qui ne fait que résoudre.

## M-5. `InteractionClose` : le curseur de dialogue ne se remet pas à zéro

`CitizenData.onInteractionClosed` (`:2088-2095`) appelle `handler.onClosed()`, et
`QuestDialogueInteraction.onClosed` remet `currentElement = startElement` (`:178-181`).
`crate::ui_window_05::interaction` envoie bien le message, `crate::network::citizens`
le sérialise, mais **personne ne le traite côté serveur** : le port n'a pas la
méthode. Ce n'est pas du registre (aucune résolution par clé ici), donc pas dans ce
module ; c'est nommé pour que le prochain passage ne le cherche pas dans
`dispatch`.

## M-6. La recherche de colonie par (dimension, id)

`AbstractColonyServerMessage.java:119` demande
`IColonyManager.getInstance().getColonyByDimension(colonyId, dimensionId)`. Le port
n'a pas de gestionnaire de colonies (`crate::colony` porte **une** colonie), donc
`Served::respond` prend un `Option<&Colony>` et **revérifie** l'id et la dimension
contre ce qu'on lui donne. Un appelant qui passerait la mauvaise colonie est donc
refusé (`NoColony`) au lieu de répondre avec les options d'une autre colonie.

## M-7. La congélation du registre Forge, hors arbre

`ModInteractionsInitializer.java:12` crée un `DeferredRegister`, et un
`DeferredRegister` refuse un second enregistrement sous le même nom (c'est Forge,
pas MineColonies : **aucune ligne à citer dans `minecolonies-src`**). Le port exprime
la même chose par la forme — `colony_modules::interaction::Registry::of` refuse un
doublon d'entrée — et ne prétend pas citer une ligne qui n'existe pas ici. Le
contraste mesurable, lui, est dans l'arbre : le registre des validateurs remplace en
silence (`validators::DUPLICATES`).

## M-8. Le clic résolu à l'entrée, mais ni alimenté ni parlé (T-0100)

Depuis T-0100, `crate::channel::handler` résout un `InteractionResponse` reçu : elle
décode, prend le joueur du contexte, cherche la colonie par l'index de claims et le
record du bâtiment principal (les deux lectures de `crate::wiring`), appelle
`Served::respond` via son `HostResolver`, et remet l'`Answer` ou le `Refusal` nommé au
récepteur (`answered`/`refused`). Ce qui manque pour que ce soit visible en jeu :

1. **Les livres sont vides.** Aucun tick n'installe de `Book` dans le `HostResolver`
   (`install` existe, aucun appelant hors tests) : un clic sur un citoyen présent
   résout `NoOption`, jamais un `Answer` inventé. Il faudrait que le propriétaire du
   citoyen (`CitizenData.tick`, `:1713-1724`) alimente la table comme il alimente le
   livre de `crate::misc_api::book`.
2. **Le récepteur enregistré se tait.** `Discard` (`src/lib.rs`, hors du périmètre de
   T-0100) garde les méthodes par défaut vides : l'issue d'un clic ne parle ni au
   joueur (`HUT_BLOCK_MISSING_COLONY`, le message de refus de permission) ni aux
   effets `onServerResponseTriggered` (M-4 ci-dessus). Un récepteur qui répond est le
   prochain câblage, dans `lib.rs`.
3. **L'index lu est celui du niveau en place.** `colony_claims::read` lit l'attachement
   `Holder::Level` du `ServerHost` du contexte — la même lecture que `wiring::run`.
   Un clic nommant une colonie d'une autre dimension que celle du joueur qui clique
   peut donc lire l'index d'à côté et répondre `NoColony` à tort ; `respond` revérifie
   id et dimension, donc jamais la mauvaise colonie ne répond.
