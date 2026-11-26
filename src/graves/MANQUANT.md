# graves — ce qui manque, et ce que ça coûte

Cinq classes portées : `GraveData`, `IGraveData` (dans `data.rs`),
`GraveyardManagementModule`, `BuildingGraveyard`, `GraveManagerView`. Chaque
entrée ci-dessous dit **ce que je voulais faire**, **ce que le code fait**, et
**quel appel d'API ou quel module lèverait le blocage**. Rien n'est simulé : la
règle qui en dépend rend un refus nommé, ou une valeur que l'appelant exécute.

## 1. `serializeToView` écrit dans un `FriendlyByteBuf`

**Voulu.** Porter `GraveyardManagementModule.serializeToView`
(`GraveyardManagementModule.java:132-170`) tel quel : trois entiers, trois
listes, dans un tampon Netty.

**Ce que le code fait.** `module::GraveyardModule::view` rend directement
`crate::moduleviews::lists::Graveyard` — le type que
`GraveyardManagementModuleView.deserialize` (`:43-66`) remplit côté client, et
qui existe déjà dans ce dépôt. La **décision** est portée en entier : quelles
tombes entrent dans la liste (`:136-149`, chargées **et** `TileEntityGrave`), les
noms enterrés dans l'ordre d'arrivée, les positions des places.

**Ce qui manque.** Un type `Buf` dans `crates/horizon-mod-vocab` (écrire un
entier, une position, une chaîne UTF) et un `send_to_subscribers`. Les deux
fonctions d'encodage font alors trois lignes chacune.

## 2. Le bus d'événements

**Voulu.** Poster `CitizenBuriedModEvent` comme Java
(`GraveyardManagementModule.java:358-364`).

**Ce que le code fait.** `module::GraveyardModule::bury` **construit** la valeur
`crate::events::payload::ColonieEvent::CitizenBuried` avec
`EventId::UNASSIGNED`, et la rend dans `module::Journal::event`. C'est
exactement la forme que `payload.rs:264-277` déclare, y compris la copie du NBT
sauvé et le jour lu au moment de la construction (`CitizenBuriedModEvent.java:46`,
`:50`). `crate::events::bus` la numérote et la poste ; ce module n'a pas à
connaître le bus, et un test vérifie que l'id est bien non assigné.

**Ce qui manque.** Rien de structurel : c'est un appel que l'appelant fait.

## 3. Les blocs `blockGrave` et `blockNamedGrave`

**Voulu.** Poser la tombe nommée et lire l'orientation depuis l'état du bloc
(`GraveyardManagementModule.java:329-331`, `:242-243`).

**Ce que le code fait.** `module::Burial::placed` et
`module::Burial::named_grave_entity` sont deux booléens fournis par l'appelant,
et `facing` arrive en paramètre. `crate::placement::kind::is_named_grave` sait
déjà reconnaître le bloc, et `crate::blocks::decoration` porte la propriété
`facing` et les deux variantes : ce module ne duplique ni l'un ni l'autre.

**Ce qui manque.** Un `setBlockAndUpdate` dans le SDK côté serveur qui rende le
booléen que Java teste (`:330-334`). Le SDK a les écritures de bloc ; c'est leur
`Result` qui manque pour distinguer « refusé » de « posé ».

## 4. Le NBT du citoyen

**Voulu.** Interpréter `citizenData.serializeNBT()` (`GraveManager.java:320`).

**Ce que le code fait.** `data::GraveData` transporte le compound **opaque** :
il est lu, écrit et rendu tel quel, jamais parcouru. C'est ce que fait aussi
`TileEntityGrave`, qui l'écrit sans le lire (`src/tile_entities/grave.rs`), et
c'est ce qui permet à `crate::ai_work_12` de décider *quand* ressusciter sans que
ce module sache *comment*.

**Ce qui manque.** `CitizenData.serializeNBT` / `deserializeCitizen` /
`resurrectCivilianData` (`CitizenManager.java:350-375`), qui appartiennent au
port de `CitizenData` — pas à celui des tombes. `crate::ai_work_12` réduit déjà
la résurrection à `Effect::ForgetGraveData`.

## 5. `Direction.byName`, dont la source n'est pas dans l'arbre

**Voulu.** Reproduire exactement `Direction.byName(String)`
(`GraveyardManagementModule.java:198`).

**Ce que le code fait.** `module::facing_by_name` accepte les six noms de
`Direction.getName()` **dans les deux casses**, et rend `None` pour un nom
inconnu — ce qui est le cas qui compte, puisqu'un `null` fait perdre la place
(`:199-202`). La tolérance est déclarée dans le code et dans `RAPPORT.md`.

**Ce qui manque.** La source de `net.minecraft.core.Direction` (vanilla, hors de
`minecolonies-src`). Si `byName` compare à la casse près, un fichier écrit à la
main avec `NORTH` perd sa place en Java et la garde ici : c'est la seule
divergence connue de ce module, et elle porte sur un fichier que ce mod n'écrit
jamais (`:218` écrit `getName()`, donc en minuscules).

## 6. `IBuildingEventsModule`, quatre accroches que le cimetière n'écrase pas

**Voulu.** Savoir si `GraveyardManagementModule implements IBuildingEventsModule`
(`:43`) ajoute une règle.

**Ce que le code fait.** Non : la classe n'écrase aucune des quatre accroches par
défaut (`onDestroyed`, `onUpgradeComplete`, `onWakeUp`,
`onPlayerEnterBuilding` — `IBuildingEventsModule.java:13-30`). Le port ne les
écrit donc pas, et le dit ici plutôt que d'ajouter quatre méthodes vides.

**Ce qui manque.** Rien. C'est une mesure, pas un manque.

## 7. `WorldUtil.markChunkDirty`

**Voulu.** Écrire le `setChanged()` de la tombe nommée
(`AbstractTileEntityNamedGrave.java:48`).

**Ce que le code fait.** `crate::tile_entities::named_grave` porte déjà la
donnée et son `merge` ; le marquage du chunk est un appel d'hôte, et le slot de
tick du port le fait pour les block entities de ce port.

**Ce qui manque.** Rien de neuf : c'est le même `setChanged` que
`crate::tile_entities::tick` gère déjà.
