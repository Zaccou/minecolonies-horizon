# Ce qui manque pour fermer les derniers paquets isolés

Chaque entrée : ce que je voulais faire, ce qui n'existe pas, et le repli tenu dans le
code. Rien de fictif n'a été écrit à la place.

Trois choses **ne manquent pas** et sont donc absentes de cette liste : la résolution d'un
uuid en entité (`EntitiesHost::entity_by_uuid`, `host/entities.rs:67`, avec
`entity_block_position` `:173` et `entity_level` `:188`), la comparaison de deux textes
(`Text` porte `PartialEq` sur le contenu **et** les arguments, ce qui est exactement
`Component.equals`), et l'écriture d'une priorité (`ChatPriority::rank`, `:117` côté Java).

## M-1 — L'enquête ne peut pas s'écrire comme Java l'écrit

**Ce que je voulais faire** : sauvegarder une option de chat, comme
`AbstractInteractionResponseHandler.serializeNBT` le fait — `putString(TAG_INQUIRY,
Component.Serializer.toJson(this.inquiry))` (`:105`), la même chose par réponse
(`:110-111`) et pour l'id du validateur (`ServerCitizenInteraction.java:188`).

**Ce qui existe** : le SDK sait **lire** un composant depuis du JSON
(`TextHost::text_from_json`, `host/text.rs:17`, qui suit `GsonComponentSerializer`), le lire
depuis des codes hérités (`text_from_legacy`, `:30`) et l'**écrire en NBT**
(`text_to_nbt`, `:36`, la forme de `ComponentSerialization`). Il n'a **pas** de
`text_to_json` : le sens JSON n'existe qu'en lecture.

**Repli** : `Chat` et `Book` n'ont aucun `to_tag`. Le module porte la lecture d'une priorité
(`priority_at`, `AbstractInteractionResponseHandler.java:135`) parce que c'est une règle et
qu'elle ne dépend pas du format des composants ; il ne porte pas l'écriture, qui aurait
demandé de choisir entre deux formes dont aucune n'est celle de Java.

**Ce qu'il faudrait** : un `text_to_json` sur `TextHost`. Écrire `text_to_nbt` à la place
serait une sauvegarde qu'un Java 1.20.1 ne relit pas — le dépôt a déjà accepté un écart de
ce genre une fois et l'a écrit (`rs_management::requester`, l'encodage de `Pos`), mais ici
la clé `inquiry` est lue par du code Java qui attend une chaîne, donc l'écart casserait le
sens au lieu de changer l'encodage.

## M-2 — La suite d'une réponse n'est pas représentable

**Ce que je voulais faire** : porter `getResponseResult(response)` (`:84-89`) et la passe de
retrait des parents qui s'en sert — `CitizenData.java:1700-1706` parcourt les réponses d'une
option retirée et appelle `removeParent` sur l'option que chaque réponse mène à.

**Ce qui manque** : `AbstractInteractionResponseHandler.responses` est une
`Map<Component, Component>` (`:34`) — la clé est le libellé cliquable, la valeur est
l'enquête suivante. Le port garde une `Vec<Text>`, c'est-à-dire **les clés seulement**.

**Ce que la coupe coûte, et ce qu'elle ne coûte pas** : pour les quatre réponses standard,
la valeur est `null` partout (`StandardInteraction.java:28-32` : `new Tuple<>(…, null)`), et
Java ne distingue pas « présente et sans suite » de « absente » (`getOrDefault(response,
null)`) — `colony_modules::interaction.rs:150-156` le dit déjà. Rien n'est donc perdu pour
`standard` ni pour `simplenotification`. Pour les classes qui construisent leurs propres
tuples (`Responses::Built` dans `colony_modules::interaction.rs:127-132`), la suite existe
en Java et est perdue ici.

**Repli** : `Chat::answer(index)` rend le libellé ; l'appelant qui a besoin de la suite
tient sa propre table indexée par ce libellé. `Book` n'a ni `removeParent` ni la passe de
retrait, et un test ne les simule pas.

**Ce qu'il faudrait** : `responses: Vec<(Text, Option<Text>)>` **et** une décision écrite sur
`None`/absent, plus le champ `parents` de M-3 pour que la passe de retrait ait une cible.

## M-3 — Le validateur d'une option est un prédicat sur un citoyen

**Ce que je voulais faire** : calculer `isValid(citizen)` comme `ServerCitizenInteraction`
le fait (`:104-107` : `(validator == null && !parents.isEmpty()) || (validator != null &&
validator.test(citizen))`), et laisser `triggerInteraction` décider seul.

**Ce qui manque** : le prédicat est un `Predicate<ICitizenData>` que
`InteractionValidatorRegistry` (`api/colony/interactionhandling/InteractionValidatorRegistry.java`,
120 lignes : trois `Map<Component, …>` de prédicats, `:22-32`) fournit par clé. Le port n'a
ni `ICitizenData` côté interaction ni ces trois tables — ce n'est pas une API qui manque,
c'est un modèle de citoyen que `Book` ne reçoit pas.

**Repli** : `Book::trigger(chat, valid, children)` prend **la réponse** et non la question.
Le refus est nommé (`Refusal::NotValid`) au lieu d'être silencieux comme le `if` de Java
(`CitizenData.java:1715`).

**Ce qu'il faudrait** : les trois tables de `InteractionValidatorRegistry` et un citoyen
porté ; le champ `parents: HashSet<Component>` (`:60-61`) en découle, et avec lui la passe de
retrait de M-2.

## M-4 — JourneyMap : les quatre primitives que Horizon n'a pas

**Ce que je voulais faire** : dessiner ce que l'intégration publie — une bordure de colonie,
un point de mort, une entrée de radar, un emplacement d'info (`journeymap.rs`,
`Published::ALL`).

**Ce qui manque dans le SDK**, une primitive par surface. La recherche n'est pas refaite ici :
elle est faite trois fois et datée dans `compatibility/MANQUANT.md` (en tête du fichier :
`ls hooks/` sur 719 fichiers, `grep "^    fn "` sur les 39 zones hôte, puis une recherche par
mot pour chaque notion) et reprise §2 à §5. Les résultats qui tranchent :

| Surface | Primitive absente | Résultat de la recherche |
| --- | --- | --- |
| `Published::Border` | un polygone / overlay de carte | `polygon` n'apparaît que dans les couches de modèle 3D (`client/model_layers.rs`) |
| `Published::Deathpoint` | un point de carte non lié à une entité vivante | `waypoint` n'existe que comme icône de barre de localisation d'une entité vivante (`host/living.rs:667-684`) |
| `Published::Radar` | une entrée de radar (nom, couleur, masquage) | `radar` nulle part |
| `Published::InfoSlot` | un emplacement d'info dans le HUD de la carte | `info slot` nulle part |

**Repli** : `journeymap::bridge(published)` rend `Refusal::MapSurface { section }`, où la
section est celle de `MANQUANT.md` qui porte la mesure. Le type de retour réserve
`Infallible` en cas de succès : aucune implémentation correcte n'existe aujourd'hui, donc
l'appelant qui déballe reçoit un rappel à la compilation et non un plan.

Une cinquième entrée, §6 du même fichier, ne couvre pas une surface mais le format de
données du mod — écrire `border.json` sans codec JSON.

**Ce qu'il faudrait** : une primitive de polygone par-dessus une carte, un point de carte
nommable, une entrée de radar modifiable et un emplacement de HUD. Le contenu, lui, est
déjà porté (`compatibility::markers`, 1 248 lignes, 31 tests) : c'est bien le support qui
manque, pas les données.

