# MANQUANT — l'API des quêtes : ce que le port ne peut pas exprimer

Chaque entrée dit **ce qui manque, d'où ça vient, ce que le port fait à la place, ce que ça coûte**.
Le module est un contrat : il décide et il nomme, il n'ouvre pas de fenêtre et n'envoie pas de paquet.
Tout ce qui suit est un fait qui doit venir du dehors ; aucun n'est contourné par du code fictif.

## 1. L'écran de dialogue et l'interaction de livraison

**Ce qui manque.** `QuestDialogueInteraction` (272 lignes) et `QuestDeliveryInteraction` (156) sont
des `StandardInteraction` : une fenêtre, un citoyen, un paquet `InteractionResponse` et une priorité de
chat (`CitizenData.openDialogue`, `:2032-2045`, pose l'interaction dans `citizenChatOptions`, une
`Map<Component, IInteraction>`). Rien de cela n'existe dans le port : pas de fenêtre, pas de canal de
chat, pas de paquet.

**D'où ça vient.** Une fenêtre est un `BOWindow` de BlockUI et un paquet côté serveur ; le SDK d'un mod
wasm n'expose ni l'un ni l'autre (`src/ui_window_*` s'arrête au modèle des écrans).

**Ce que le port fait à la place.** `participant::Exchange` dit **quelle** des deux interactions
ouvrir, `ouvrir` la choisit comme le Java (`CitizenData.java:2036`) et la note sur le carnet du
citoyen ; `reponse::Tour` est le nœud affiché (texte + options) et `repondre` applique la réponse.
La décision est complète, l'affichage ne l'est pas.

**Ce que ça coûte.** Un joueur ne peut pas encore répondre ; un test le fait à sa place.

## 2. Le texte rendu : `Component` et `Style`

**Ce qui manque.** `getProgressText(quest, style)` (`IQuestObjectiveTemplate.java:44`), `getText()`
(`IDialogueObjectiveTemplate.java:26-31`), `getInquiry` (`QuestDialogueInteraction.java:184-187`,
`Component.translatable(...)`) : ce sont des `Component` de Minecraft, avec leurs arguments et leur
style.

**Ce que le port fait à la place.** Les **clés** de traduction et leurs arguments restent dans
`crate::quests` (`Objective::opening_dialogue`, les `KEY_*` de `quests::objective`) ; `texte::process`
remplace les trois places `$0`/`$n`/`$d` et rend une `String`. La mise en forme et la résolution de la
langue appartiennent au rendu.

**Ce que ça coûte.** Un mod écrit en Rust doit résoudre lui-même les clés ; il n'y a pas de
`Component` dans `mod_api`.

## 3. `Player` : un identifiant, et une poche

**Ce qui manque.** `IFinalQuestDialogueAnswer.applyToQuest(Player, quest)` et les deux méthodes de
`IQuestDeliveryObjective` reçoivent le joueur ; Java ne lit de lui que `getUUID()` (`QuestInstance.java:112`)
et son inventaire (`InventoryUtils.getItemCountInItemHandler`,
`DeliveryObjectiveTemplateTemplate.java:123-130`) — plus `sendSystemMessage` à la complétion
(`QuestInstance.java:250-258`).

**Ce que le port fait à la place.** `Option<[i32; 4]>` pour l'identifiant (le compound que le modèle
écrit) et `quests::objective::Hand` pour la poche ; `repondre` prend les deux. L'envoi du message de
complétion reste à l'appelant (`Completion`, dans `crate::quests::instance`).

**Ce que ça coûte.** Rien pour les règles ; l'identifiant n'est pas un `Uuid` typé (voir §4).

## 4. `UUID` : l'ordre des quatre entiers n'est pas vérifié

**Ce qui manque.** `CompoundTag.putUUID` écrit un `IntArrayTag` de quatre entiers ; le modèle garde
`Option<[i32; 4]>` sans que l'ordre des mots ait été vérifié contre vanilla (le dépôt n'a pas
`CompoundTag.java` et `mod_api` n'a pas de `Uuid`).

**Ce que le port fait à la place.** Il relit exactement ce qu'il a écrit : une sauvegarde du port se
relit, une sauvegarde de Java n'est pas garantie.

**Ce que ça coûte.** Une quête acceptée par le mod Java et reprise par le port pourrait perdre le lien
avec son joueur. Déjà noté dans `crate::quests::MANQUANT.md` §2 ; rien de neuf ici.

## 5. Les quatre listes d'un citoyen ne sont pas sauvegardées ici

**Ce qui manque.** `CitizenData` écrit `availableQuests` (`:1390`, `:1133-1135`), `participatingQuests`,
`finishedQuests` et `finishedQuestParticipation` (`:1404-1411`, `:1571-1589`) dans le compound du
citoyen.

**Ce que le port fait à la place.** `participant::Carnet` porte les quatre listes comme des valeurs et
les quatre règles de vie ; **la sauvegarde est celle du citoyen**, pas celle de l'API. Le module ne
connaît ni `NbtTagConstants` ni le compound d'un citoyen.

**Ce que ça coûte.** Un carnet reconstruit à la main après un chargement, tant que le module des
citoyens ne l'appelle pas. À brancher là-bas, pas ici.

## 6. Le chat du citoyen

**Ce qui manque.** `citizenChatOptions` est indexé par un `Component` et porte une `ChatPriority`
(`ChatPriority.CHITCHAT`, `CitizenData.java:2038`, `:2042`) : deux quêtes au même citoyen se départagent
par priorité et par ordre d'insertion.

**Ce que le port fait à la place.** `Carnet::open` garde **une** interaction (la dernière posée), ce qui
suffit tant qu'un citoyen ne peut porter qu'une quête ouverte à la fois — ce que le Java ne garantit
pas.

**Ce que ça coûte.** Deux quêtes ouvertes au même citoyen : la première est perdue. À traiter quand le
système de chat sera porté, avec ses priorités.
