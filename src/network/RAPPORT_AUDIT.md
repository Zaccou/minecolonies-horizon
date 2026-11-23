# Audit de fidélité — `src/network` contre le Java

Périmètre : la relecture de `src/network` (16 fichiers `.rs`) contre
`core/network/messages/` et `api/network/` de `minecolonies-src`. **Aucun message neuf
n'a été porté** : cette passe vérifie, corrige ce qu'une ligne Java contredit, et
nomme ce qui manque. Rien n'a été écrit hors de `src/network/`.

**Aucune compilation n'a été lancée par moi.** La consigne de la mission est explicite
(l'orchestrateur compile et renvoie les erreurs exactes ; un build lancé depuis une
session met l'hôte en famine E/S). Les corrections sont donc relues à la main et
vérifiées par script, pas par `cargo test`. Les trois seules modifications qui peuvent
casser un test sont signalées en §4.5 avec le test concerné.

---

## 1. Méthode

Pour chaque message, dans cet ordre :

1. **Extraire le Java par script**, pas à l'œil : pour chacun des 128 fichiers de
   `core/network/messages/`, des 4 de `core/debug/messages/` et des 2 qui sont
   enregistrés depuis `core/research/` et `core/colony/crafting/`, le script
   `/tmp/audit/extract_java.py` ouvre le corps de `toBytes` / `toBytesOverride` et
   rend la **liste ordonnée** des appels `buf.writeX(...)` avec leur argument.
2. **Extraire le Rust par script** : `/tmp/audit/extract_rust.py` rend, pour chacun des
   135 `impl Message for`, la **liste ordonnée** des clés insérées dans `to_compound`
   (`("clé".into(), …)` et `data.insert(…)`).
3. **Re-dériver la règle depuis le Java avant de lire le Rust** : ordre, filtre,
   borne, constante, cas vide. C'est l'étape qui compte — les scripts ne font que
   proposer des candidats.
4. **Comparer**, puis **ouvrir le Java** à chaque divergence signalée pour trancher
   (`sed -n`, lecture des lignes citées).
5. **Corriger le Rust** seulement là où une ligne Java le contredit, en citant cette
   ligne au-dessus du code.

Deux vérifications structurelles ont été faites par script sur les 129 fichiers de
message du répertoire : la **forme d'enveloppe** (`/tmp/audit/envelopes.py` : un message qui étend
`AbstractColonyServerMessage` doit commencer par l'enveloppe colonie, un message de
bâtiment par l'enveloppe bâtiment, un message qui n'étend rien ne doit pas en avoir —
**0 anomalie**) et la **table des portes de permission** (`/tmp/audit/rules.py` :
`permissionNeeded()` / `ownerOnly()` de chaque classe contre `Message::RULE` — les
quatre overrides de Java sont les quatre du port).

Les citations `fichier.java:ligne` sont comptées et vérifiées par
`/tmp/audit/cites.py` (existence du fichier, borne de ligne) et
`/tmp/audit/citecheck.py` (la plage citée contient-elle du code qui parle du champ ?).

---

## 2. L'arithmétique, mesurée

| Mesure | Valeur | Comment |
| --- | ---: | --- |
| Identifiants réseau enregistrés | **139** (`0` à `138`) | `NetworkChannel.java:284` (id `0`, `SplitPacketMessage`) + `:114-279` (`++idx`) |
| Fichiers `.java` enregistrés | **130** | 129 classes de premier niveau + `PermissionsMessage.java` (9 classes imbriquées) |
| Dont **hors** `core/network/messages/` | **6** | `core/research/`, `core/colony/crafting/`, `core/debug/messages/` |
| Fichiers `.java` dans `core/network/messages/` | **128** | `find … -name '*.java' | wc -l` |
| Types portés | **134** | 133 classes **enregistrées** + `OpenBuildWindow` (base abstraite, non enregistrée) |
| Lignes de citation dans le port | **222** | après corrections, toutes vers un fichier existant et une ligne existante |

**Le compte du port est juste, mais il ne mesurait pas la même chose que le canal.**
`census.rs` recompte les 128 fichiers du répertoire (`125 + 1 + 2 = 128`,
`125 + 9 = 134` lignes) : c'est exact pour ce répertoire. Ce que le canal enregistre,
lui, est plus large de **six classes** qui vivent ailleurs dans l'arbre — et ces six
n'ont **aucun type dans le port** (§3, lignes `absent`).

---

## 3. Tableau de verdicts — 141 lignes, une par message

`fidèle` = l'ordre, les types et le cadrage des champs correspondent au Java ;
`divergent-corrigé` = une ligne Java contredisait le port, corrigé en §4 ;
`absent` = la classe est enregistrée par `NetworkChannel` et n'a pas de type ici.

| # | Rust | Java | verdict |
| ---: | --- | --- | --- |
| 1 | `AddMinimumStockToBuildingModule` | `AddMinimumStockToBuildingModuleMessage` | fidèle |
| 2 | `AddRemoveRecipe` | `AddRemoveRecipeMessage` | fidèle |
| 3 | `AdjustSkillCitizen` | `AdjustSkillCitizenMessage` | fidèle |
| 4 | `AlterRestaurantMenuItem` | `AlterRestaurantMenuItemMessage` | fidèle |
| 5 | `AssignField` | `AssignFieldMessage` | divergent-corrigé |
| 6 | `AssignFilterableEntity` | `AssignFilterableEntityMessage` | fidèle |
| 7 | `AssignFilterableItem` | `AssignFilterableItemMessage` | fidèle |
| 8 | `AssignUnassign` | `AssignUnassignMessage` | fidèle |
| 9 | `AssignmentMode` | `AssignmentModeMessage` | fidèle |
| 10 | `BlockParticleEffect` | `BlockParticleEffectMessage` | fidèle |
| 11 | `BuildPickUp` | `BuildPickUpMessage` | fidèle |
| 12 | `BuildRequest` | `BuildRequestMessage` | fidèle |
| 13 | `BuilderSelectWorkOrder` | `BuilderSelectWorkOrderMessage` | fidèle |
| 14 | `BuildingHiringMode` | `BuildingHiringModeMessage` | fidèle |
| 15 | `BuildingSetStyle` | `BuildingSetStyleMessage` | fidèle |
| 16 | `ChangeDeliveryPriority` | `ChangeDeliveryPriorityMessage` | fidèle |
| 17 | `ChangeFreeToInteractBlock` | `ChangeFreeToInteractBlockMessage` | fidèle |
| 18 | `ChangeRecipePriority` | `ChangeRecipePriorityMessage` | fidèle |
| 19 | `CircleParticleEffect` | `CircleParticleEffectMessage` | divergent-corrigé |
| 20 | `ClickGuiButtonTrigger` | `ClickGuiButtonTriggerMessage` | fidèle |
| 21 | `ColonyAbandonOwn` | `ColonyAbandonOwnMessage` | fidèle |
| 22 | `ColonyDeleteOwn` | `ColonyDeleteOwnMessage` | fidèle |
| 23 | `ColonyFlagChange` | `ColonyFlagChangeMessage` | fidèle |
| 24 | `ColonyList` | `ColonyListMessage` | fidèle |
| 25 | `ColonyNameStyle` | `ColonyNameStyleMessage` | fidèle |
| 26 | `ColonyStructureStyle` | `ColonyStructureStyleMessage` | fidèle |
| 27 | `ColonyTextureStyle` | `ColonyTextureStyleMessage` | fidèle |
| 28 | `ColonyView` | `ColonyViewMessage` | fidèle |
| 29 | `ColonyViewAnimalViewData` | `ColonyViewAnimalViewDataMessage` | fidèle |
| 30 | `ColonyViewBuildingExtensionsUpdate` | `ColonyViewBuildingExtensionsUpdateMessage` | fidèle |
| 31 | `ColonyViewBuildingView` | `ColonyViewBuildingViewMessage` | fidèle |
| 32 | `ColonyViewCitizenView` | `ColonyViewCitizenViewMessage` | fidèle |
| 33 | `ColonyViewRemove` | `ColonyViewRemoveMessage` | fidèle |
| 34 | `ColonyViewRemoveBuilding` | `ColonyViewRemoveBuildingMessage` | fidèle |
| 35 | `ColonyViewRemoveCitizen` | `ColonyViewRemoveCitizenMessage` | fidèle |
| 36 | `ColonyViewRemoveWorkOrder` | `ColonyViewRemoveWorkOrderMessage` | fidèle |
| 37 | `ColonyViewResearchManagerView` | `ColonyViewResearchManagerViewMessage` | fidèle |
| 38 | `ColonyViewWorkOrder` | `ColonyViewWorkOrderMessage` | fidèle |
| 39 | `ColonyVisitorViewData` | `ColonyVisitorViewDataMessage` | fidèle |
| 40 | `CompostParticle` | `CompostParticleMessage` | fidèle |
| 41 | `CourierHiringMode` | `CourierHiringModeMessage` | fidèle |
| 42 | `CreateColony` | `CreateColonyMessage` | fidèle |
| 43 | — | `CustomRecipeManagerMessage` (`core/colony/crafting/`) | absent |
| 44 | — | `DebugEnableMessage` (`core/debug/messages/`) | absent |
| 45 | — | `DebugEnablePathfindingMessage` (`core/debug/messages/`) | absent |
| 46 | — | `DebugOutputMessage` (`core/debug/messages/`) | absent |
| 47 | `DecorationBuildRequest` | `DecorationBuildRequestMessage` | fidèle |
| 48 | `DirectPlace` | `DirectPlaceMessage` | fidèle |
| 49 | `EditRankType` | `PermissionsMessage.EditRankType` | divergent-corrigé |
| 50 | `EnchanterWorkerSet` | `EnchanterWorkerSetMessage` | fidèle |
| 51 | `FarmFieldPlotResize` | `FarmFieldPlotResizeMessage` | fidèle |
| 52 | `FarmFieldRegistration` | `FarmFieldRegistrationMessage` | fidèle |
| 53 | `FarmFieldUpdateSeed` | `FarmFieldUpdateSeedMessage` | fidèle |
| 54 | `ForcePickup` | `ForcePickupMessage` | fidèle |
| 55 | `GetColonyInfo` | `GetColonyInfoMessage` | fidèle |
| 56 | `GiveTool` | `GiveToolMessage` | fidèle |
| 57 | `GlobalDiseaseSync` | `GlobalDiseaseSyncMessage` | fidèle |
| 58 | `GlobalQuestSync` | `GlobalQuestSyncMessage` | fidèle |
| 59 | — | `GlobalResearchTreeMessage` (`core/research/`) | absent |
| 60 | `GuardSetMinePos` | `GuardSetMinePosMessage` | fidèle |
| 61 | `HireFire` | `HireFireMessage` | fidèle |
| 62 | `HireMercenary` | `HireMercenaryMessage` | fidèle |
| 63 | `HireSpies` | `HireSpiesMessage` | fidèle |
| 64 | `HutRename` | `HutRenameMessage` | fidèle |
| 65 | `InteractionClose` | `InteractionClose` | fidèle |
| 66 | `InteractionResponse` | `InteractionResponse` | fidèle |
| 67 | `ItemParticleEffect` | `ItemParticleEffectMessage` | fidèle |
| 68 | `ItemSetting` | `ItemSettingMessage` | fidèle |
| 69 | `LocalizedParticleEffect` | `LocalizedParticleEffectMessage` | fidèle |
| 70 | `MarkBuildingDirty` | `MarkBuildingDirtyMessage` | fidèle |
| 71 | `MarkStoryReadOnItem` | `MarkStoryReadOnItemMessage` | fidèle |
| 72 | `MinerRepairLevel` | `MinerRepairLevelMessage` | fidèle |
| 73 | `MinerSetLevel` | `MinerSetLevelMessage` | fidèle |
| 74 | `AddPlayer` | `PermissionsMessage.AddPlayer` | divergent-corrigé |
| 75 | `AddPlayerOrFakePlayer` | `PermissionsMessage.AddPlayerOrFakePlayer` | divergent-corrigé |
| 76 | `AddRank` | `PermissionsMessage.AddRank` | divergent-corrigé |
| 77 | `ChangePlayerRank` | `PermissionsMessage.ChangePlayerRank` | divergent-corrigé |
| 78 | `Permission` | `PermissionsMessage.Permission` | divergent-corrigé |
| 79 | `PermissionsView` | `PermissionsMessage.View` | divergent-corrigé |
| 80 | `RemovePlayer` | `PermissionsMessage.RemovePlayer` | divergent-corrigé |
| 81 | `RemoveRank` | `PermissionsMessage.RemoveRank` | divergent-corrigé |
| 82 | `OpenBuildWindow` | `OpenBuildWindowMessage` (abstraite, **non enregistrée**) | fidèle (base) |
| 83 | `OpenBuildingUI` | `OpenBuildingUIMessage` | fidèle |
| 84 | `OpenCantFoundColonyWarning` | `OpenCantFoundColonyWarningMessage` | fidèle |
| 85 | `OpenColonyFoundingCovenant` | `OpenColonyFoundingCovenantMessage` | fidèle |
| 86 | `OpenCraftingGUI` | `OpenCraftingGUIMessage` | fidèle |
| 87 | `OpenDecoBuildWindow` | `OpenDecoBuildWindowMessage` | fidèle |
| 88 | `OpenDeleteAbandonColony` | `OpenDeleteAbandonColonyMessage` | fidèle |
| 89 | `OpenGuiWindowTrigger` | `OpenGuiWindowTriggerMessage` | fidèle |
| 90 | `OpenInventory` | `OpenInventoryMessage` | fidèle |
| 91 | `OpenPlantationFieldBuildWindow` | `OpenPlantationFieldBuildWindowMessage` | fidèle |
| 92 | `OpenReactivateColony` | `OpenReactivateColonyMessage` | fidèle |
| 93 | `OpenSuggestionWindow` | `OpenSuggestionWindowMessage` | fidèle |
| 94 | `PauseCitizen` | `PauseCitizenMessage` | fidèle |
| 95 | `PickUpTownhall` | `PickUpTownhallMessage` | fidèle |
| 96 | `PlantationFieldBuildRequest` | `PlantationFieldBuildRequestMessage` | fidèle |
| 97 | `PlayAudio` | `PlayAudioMessage` | fidèle |
| 98 | `PlayMusicAtPos` | `PlayMusicAtPosMessage` | fidèle |
| 99 | `PlaySoundForCitizen` | `PlaySoundForCitizenMessage` | fidèle |
| 100 | `PlayerAssistantBuildRequest` | `PlayerAssistantBuildRequestMessage` | fidèle |
| 101 | `PostBoxRequest` | `PostBoxRequestMessage` | fidèle |
| 102 | `QuarryHiringMode` | `QuarryHiringModeMessage` | fidèle |
| 103 | — | `QueryCitizenAIHistoryMessage` (`core/debug/messages/`) | absent |
| 104 | `ReactivateBuilding` | `ReactivateBuildingMessage` | fidèle |
| 105 | `RecallCitizen` | `RecallCitizenMessage` | fidèle |
| 106 | `RecallCitizenHut` | `RecallCitizenHutMessage` | fidèle |
| 107 | `RecallSingleCitizen` | `RecallSingleCitizenMessage` | fidèle |
| 108 | `RemoveFromRallyingList` | `RemoveFromRallyingListMessage` | fidèle |
| 109 | `RemoveMinimumStockFromBuildingModule` | `RemoveMinimumStockFromBuildingModuleMessage` | fidèle |
| 110 | `ResetFilterableItem` | `ResetFilterableItemMessage` | fidèle |
| 111 | `ResourceScrollSaveWarehouseSnapshot` | `ResourceScrollSaveWarehouseSnapshotMessage` | fidèle |
| 112 | `RestartCitizen` | `RestartCitizenMessage` | fidèle |
| 113 | `SaveStructureNbt` | `SaveStructureNBTMessage` | fidèle |
| 114 | `SleepingParticle` | `SleepingParticleMessage` | fidèle |
| 115 | `SortBuilding` | `SortBuildingMessage` | fidèle |
| 116 | `SplitPacket` | `SplitPacketMessage` | fidèle |
| 117 | `StopMusic` | `StopMusicMessage` | fidèle |
| 118 | `StreamParticleEffect` | `StreamParticleEffectMessage` | divergent-corrigé |
| 119 | `StructureRequest` (base partagée) | `DecorationBuildRequestMessage` + `PlantationFieldBuildRequestMessage` | fidèle |
| 120 | `SwitchBuildingWithTool` | `SwitchBuildingWithToolMessage` | fidèle |
| 121 | `SwitchRecipeCraftingTeaching` | `SwitchRecipeCraftingTeachingMessage` | fidèle |
| 122 | `SyncPath` | `SyncPathMessage` | fidèle |
| 123 | `SyncPathReached` | `SyncPathReachedMessage` | fidèle |
| 124 | `TeamColonyColorChange` | `TeamColonyColorChangeMessage` | fidèle |
| 125 | `TeleportToColony` | `TeleportToColonyMessage` | fidèle |
| 126 | `ToggleBannerRallyGuards` | `ToggleBannerRallyGuardsMessage` | fidèle |
| 127 | `ToggleRecipe` | `ToggleRecipeMessage` | fidèle |
| 128 | `TownHallRename` | `TownHallRenameMessage` | fidèle |
| 129 | `TransferItemsRequest` | `TransferItemsRequestMessage` | fidèle |
| 130 | `TransferItemsToCitizenRequest` | `TransferItemsToCitizenRequestMessage` | fidèle |
| 131 | `TransferRecipeCraftingTeaching` | `TransferRecipeCraftingTeachingMessage` | fidèle |
| 132 | `TriggerConnectionEvent` | `TriggerConnectionEventMessage` | fidèle |
| 133 | `TriggerSetting` | `TriggerSettingMessage` | divergent-corrigé |
| 134 | `TryResearch` | `TryResearchMessage` | fidèle |
| 135 | `UpdateChunkCapability` | `UpdateChunkCapabilityMessage` | fidèle |
| 136 | `UpdateChunkRangeCapability` | `UpdateChunkRangeCapabilityMessage` | fidèle |
| 137 | `UpdateClientWithCompatibility` | `UpdateClientWithCompatibilityMessage` | fidèle |
| 138 | `UpdateRequestState` | `UpdateRequestStateMessage` | fidèle |
| 139 | `UpgradeWarehouse` | `UpgradeWarehouseMessage` | fidèle |
| 140 | `VanillaParticle` | `VanillaParticleMessage` | fidèle |
| 141 | `WorkOrderChange` | `WorkOrderChangeMessage` | fidèle |

(La numérotation court sur 141 lignes : les neuf classes `PermissionsMessage` comptent
pour neuf lignes d'un même fichier, et `StructureRequest` est une base partagée, pas un
message de plus.)

**Répartition : 121 fidèles, 13 divergents-corrigés, 6 absents, 1 base** — 133 classes
enregistrées couvertes sur 139 (`SplitPacket` compté, `OpenBuildWindow` non enregistrée
ajoutée), 134 types dans le port.

---

## 4. Les divergences corrigées

### 4.1 Quatre messages écrivaient leurs champs dans un autre ordre que Java

Chaque cas : la clé existe, le type est bon, **l'ordre ne l'est pas**. Un client Java
qui lit le tampon dans l'ordre de son `fromBytes` lirait un `Int` là où un `Boolean`
l'attend.

| Message | Avant (Rust) | Après (Rust) | Ligne Java |
| --- | --- | --- | --- |
| `AssignField` | `moduleID`, `fieldData`, `assign` | `assign`, `moduleID`, `fieldData` | `AssignFieldMessage.java:62-64` — `buf.writeBoolean(assign); buf.writeInt(moduleID); buf.writeBytes(fieldData);` |
| `CircleParticleEffect` | `type`, `posX`, `posY`, `posZ`, `stage` | `posX`, `posY`, `posZ`, `stage`, `type` | `CircleParticleEffectMessage.java:82-86` — le nom de la particule est écrit **en dernier** |
| `StreamParticleEffect` | `type`, `sPosX`…`maxStage` | `sPosX`…`maxStage`, `type` | `StreamParticleEffectMessage.java:109-119` — idem, après les deux points et les deux étapes |
| `TriggerSetting` | `key`, `value`, `moduleID`, `buildingPos` | `moduleID`, `key`, `value`, `buildingPos` | `TriggerSettingMessage.java:79-84` — `moduleID`, la clé, la valeur de fabrique, la position |

Ces quatre corrections ne changent **que l'ordre d'insertion** : `from_compound` lit par
clé, donc aucune lecture ne dépend de l'ordre. Aucun test ne les couvrait dans un sens
ou dans l'autre — les tests sont des aller-retours, et un aller-retour ne voit pas
l'ordre.

### 4.2 Les neuf classes de `PermissionsMessage` n'utilisaient pas leur propre ordre

C'est la divergence la plus large de l'audit. Les neuf classes **n'étendent pas**
`AbstractColonyServerMessage` (`PermissionsMessage.java:42`, `:111`, `:198`, `:272`,
`:338`, `:419`, `:495`, `:576`, `:642`) et n'écrivent donc pas les deux champs communs
dans l'ordre de la base : elles écrivent **la colonie d'abord, la dimension en
dernier** — alors que la base écrit **la dimension d'abord**
(`AbstractColonyServerMessage.java:85-86`). Le port appelait `common::envelope` pour
les neuf, donc écrivait dimension puis colonie.

| Classe | Avant | Après | Ligne Java |
| --- | --- | --- | --- |
| `PermissionsView` | dimension, colonie, `data` | colonie, dimension, `data` | `:101-104` |
| `Permission` | dimension, colonie, `enable`, `rank`, `action` | colonie, `enable`, `rank`, `action`, dimension | `:172-176` |
| `AddPlayer` | dimension, colonie, `playerName` | colonie, `playerName`, dimension | `:233-235` |
| `AddRank` | dimension, colonie, `rankName` | colonie, `rankName`, dimension | `:311-313` |
| `AddPlayerOrFakePlayer` | dimension, colonie, `playerName`, `id` | colonie, `playerName`, `id`, dimension | `:376-379` |
| `ChangePlayerRank` | dimension, colonie, `playerID`, `rank` | colonie, `playerID`, dimension, `rank` | `:457-460` |
| `RemovePlayer` | dimension, colonie, `playerID` | colonie, `playerID`, dimension | `:530-532` |
| `RemoveRank` | dimension, colonie, `rankId` | colonie, `rankId`, dimension | `:615-617` |
| `EditRankType` | dimension, colonie, `rankId`, `rankType` | colonie, `rankId`, dimension, `rankType` | `:683-686` |

Correction : deux helpers locaux, [`permissions::colony_first`] et
[`permissions::dimension_last`], remplacent `common::envelope` dans ce fichier, et
chaque `to_compound` suit l'ordre de sa classe. `envelope_of` reste utilisé en lecture
(il lit par clé). Le commentaire du module dit maintenant pourquoi `envelope` n'est
**pas** le bon écrivain ici.

### 4.3 La table des compétences était fausse pour sept des onze compétences

`citizens::Skill::complementary()` ne venait pas de `Skill.java`. Re-dérivée du Java :

| Compétence | Java | Port (avant) | Port (après) |
| --- | --- | --- | --- |
| `Athletics` | `Strength` (`:13-15`) | `Strength` | `Some(Strength)` |
| `Dexterity` | `Agility` (`:27-29`) | `Agility` | `Some(Agility)` |
| `Strength` | **`Athletics`** (`:41-43`) | `Dexterity` ✗ | `Some(Athletics)` |
| `Agility` | `Dexterity` (`:55-57`) | `Dexterity` | `Some(Dexterity)` |
| `Stamina` | **`Knowledge`** (`:69-71`) | `Athletics` ✗ | `Some(Knowledge)` |
| `Mana` | **`Focus`** (`:83-85`) | `Knowledge` ✗ | `Some(Focus)` |
| `Adaptability` | **`Creativity`** (`:97-99`) | `Focus` ✗ | `Some(Creativity)` |
| `Focus` | **`Mana`** (`:111-113`) | `Adaptability` ✗ | `Some(Mana)` |
| `Creativity` | **`Adaptability`** (`:125-127`) | `Knowledge` ✗ | `Some(Adaptability)` |
| `Knowledge` | **`Stamina`** (`:139-141`) | `Intelligence` ✗ | `Some(Stamina)` |
| `Intelligence` | **`null`** (`:153-155`, `@Nullable` `:170-171`) | `Knowledge` ✗ | `None` |

La signature passe donc à `Option<Skill>` : Java rend `null` pour `Intelligence`, et
un `Skill` ne pouvait pas le dire. Les deux tests du fichier sont corrigés en
conséquence (c'est le **test** qui était faux : il affirmait
`Athletics.complementary() == Skill::Strength` sans jamais vérifier les dix autres
paires, et sa boucle « aucune compétence ne se complète elle-même » ne pouvait pas
attraper une paire inversée).

### 4.4 Seize citations `fichier.java:ligne` étaient fausses

Comptage par script : **222 citations**, **0** vers un fichier inexistant, **0** hors
bornes après correction, **16 corrigées**. Neuf dépassaient la dernière ligne du
fichier (borne de fin comptée un cran trop loin), deux pointaient une ligne qui ne
parle pas du champ, et cinq pointaient la **lecture** en annonçant une écriture.

| Fichier Rust | Avant | Après | Pourquoi |
| --- | --- | --- | --- |
| `common.rs`, `buildings.rs` | `IRangeRestrictedPacket.java:11` | `:13` | `DEFAULT_RANGE = 15` est à la ligne 13 (`:11` est un commentaire) |
| `common.rs` | `OpenCantFoundColonyWarningMessage.java:98` | `:56` | le fichier fait 68 lignes ; `writeComponent` est à `:56` |
| `common.rs` | `InteractionResponse.java:100` | `:85` | idem : `writeComponent` est à `:85` |
| `sounds.rs` | `SoundSource` ordinal `(:168)` | `:155` (lu `:168`) | `:168` est le `fromBytes` |
| `citizens.rs` | « Java writes the ordinal (`:66`, `:74`) » | écrit `:74`, lu `:66` | `:66` est `Skill.values()[buf.readInt()]` |
| `colony_settings.rs` (5) | `…:16-73`, `:16-60`, `:18-59`, `:17-77`, `:33-151` | `:16-72`, `:16-59`, `:18-58`, `:17-76`, `:33-150` | dernière ligne réelle des cinq fichiers |
| `items.rs` (2) | `ItemSettingMessage.java:13-62`, `SwitchBuildingWithToolMessage.java:16-105` | `:13-61`, `:16-104` | dernière ligne réelle |
| `windows.rs` (3) | `…:14-43`, `:14-44`, `:27-183` | `:14-42`, `:14-43`, `:27-182` | dernière ligne réelle |

Le compte qui compte : sur les 222 citations, **toutes** désignent un fichier et une
ligne qui existent, et **16** désignaient la mauvaise ligne ou une ligne qui ne dit pas
ce que le commentaire annonce. Les autres ont été vérifiées par lecture directe pour
tout ce qui porte une **valeur** (constantes : `DEFAULT_RANGE`, `MAX_NAME_LENGTH`,
`BREAK_BLOCK`, `MAX_RANGE`, `MAX_COLOR_ORDINAL`) ou un **ordre** (les 13 corrections
ci-dessus) ; le reste est vérifié mécaniquement (la plage citée contient du code qui
parle d'un champ) et par échantillon, ce qui est dit en §6.

### 4.5 Ce que ces corrections peuvent casser

Aucune compilation n'a été lancée (consigne). À relire par l'orchestrateur :

- **`citizens.rs`** : la signature `complementary() -> Option<Skill>` change. Elle
  n'était appelée que dans ce fichier (vérifié par `grep` sur `src/` : deux appels, tous
  dans les tests de `citizens.rs`), donc rien d'autre ne casse.
- **`permissions.rs`** : `envelope` n'est plus importé ; `envelope_of`, `int`, `text`,
  `KEY_COLONY`, `KEY_DIMENSION` le sont.
- Les autres corrections ne touchent que l'ordre des insertions et des commentaires.

---

## 5. Les divergences gardées, et pourquoi

| Ce qui diverge de Java | Ligne Java | Pourquoi je le garde |
| --- | --- | --- |
| **`ownerOnly()` inversé** : Java refuse le propriétaire et laisse passer les autres | `AbstractColonyServerMessage.java:132-141` | Aucun message ne met `ownerOnly()` à `true`, donc la branche ne se déclenche jamais. Le port implémente l'intention (`Rule::OwnerOnly`), pas la coquille — déjà dit dans `common::Rule` et `RAPPORT.md` §5. Corriger le port pour reproduire la coquille serait porter un bug dans un domaine où il n'a aucun effet. |
| **Un enum est un nom, pas un ordinal** | ex. `AdjustSkillCitizenMessage.java:74`, `ChangeFreeToInteractBlockMessage.java:99-100` | Java écrit `ordinal()` ; le port écrit le nom. Deux messages changeraient de sens si un enum était réordonné, et `RequestState.java:84-90` dit explicitement pourquoi c'est dangereux. Le nom est stable, l'ordinal ne l'est pas. |
| **Des refus que Java n'a pas** : `reqQuantity >= 1` (`building_modules.rs`, `PostBoxRequest`), `cost >= 0` (`TeleportToColony`), `repetitions >= 0` / `length >= 0` (`PlaySoundForCitizen`), `count >= 0` (`ColonyVisitorViewData`, `ColonyViewAnimalViewData`), `size 0..=20` (`FarmFieldPlotResize`), `recipeLocation >= 0` (`ChangeRecipePriority`, `ToggleRecipe`), `maxStage >= 1` (`StreamParticleEffect`), `colorOrdinal 0..=21` (`TeamColonyColorChange`) | `PostBoxRequestMessage.java:68`, `TeleportToColonyMessage.java:148`, `PlaySoundForCitizenMessage.java:174`, `ColonyVisitorViewDataMessage.java:97`, `FarmFieldPlotResizeMessage.java:74`, `ChangeRecipePriorityMessage.java:70`, `StreamParticleEffectMessage.java:136-138`, `TeamColonyColorChangeMessage.java:69` | **Ce sont des écarts réels, pas des fidélités**, et je les signale comme tels : Java accepte ces valeurs et les traite comme « ne rien faire » (ou lève une exception d'index pour `colorOrdinal`). Trois ont une base Java solide — `size` (Java rejette `< 0` et `> MAX_RANGE`), `maxStage` (Java divise par lui), `colorOrdinal` (Java indexe un tableau) — les autres sont une borne ajoutée. Je ne les ai pas relâchées : accepter une valeur que le port n'a jamais acceptée est un **chemin d'acceptation neuf**, donc du portage, et la mission l'interdit. `PostBoxRequest.req_quantity >= 1` est le seul que je n'arrive pas à rattacher à une ligne Java : il est à relire par l'orchestrateur. |
| **14 charges utiles opaques** (vue de colonie, de bâtiment, de citoyen, ordres, extensions, visiteurs, animaux, compatibilité, quêtes, maladies, champ, réglage, recette, permissions) | voir `MANQUANT.md` §1 | Le producteur de chaque buffer est une classe non portée. Les porter demanderait des milliers de lignes ; les déclarer `Vec<u8>` est honnête. Vérifié : la **taille** des buffers est respectée, sauf pour `ColonyViewBuildingExtensionsUpdate` où Java écrit une longueur par extension et le port une liste (le compte devient la longueur de la liste — même information, forme différente, assumée). |
| **`Map`/`Set` → `Vec`** | `ResourceScrollSaveWarehouseSnapshotMessage.java:95-99`, `SyncPathMessage.java:70-93` | Pas d'ordre garanti côté Java ; le port garde l'ordre d'écriture. |
| **`ItemStack` au lieu de `ItemStorage`** | `AssignFilterableItemMessage.java:62`, `:71` | Les deux booléens de l'enveloppe sont `false` sur ce chemin. |
| **Le côté d'exécution et la portée ne sont pas modélisés** | `IRangeRestrictedPacket.java:13`, `AbstractBuildingServerMessage.java:81-84` | `Rule` porte la porte de permission, pas `getExecutionSide()` ni `isInRange`. Sans joueur, il n'y a pas de contrôle à faire ; c'est dit dans `MANQUANT.md` §8 pour qu'on ne croie pas que `Rule::allows` les remplace. |
| **`UpdateRequestState.itemStack` est un `Option` validé par l'état** | `UpdateRequestStateMessage.java:74-77` | Fidèle : Java n'écrit la pile que si l'état est `OVERRULED`, et le port refuse les deux combinaisons impossibles. |
| **`SaveStructureNbt` en deux clés** (`fileName`, `schematic`) au lieu d'un NBT compressé | `SaveStructureNBTMessage.java:78-93` | Java écrit **un** `CompoundTag` compressé (`NbtIo.writeCompressed`) avec les clés `millies` et `schematic`. Le port n'est pas un fil d'octets (c'est `Compound`), donc il garde les deux valeurs nommées et perd la compression — à dire, pas à cacher. |

---

## 6. Ce que je n'ai pas pu vérifier

1. **Tout ce qui vient de vanilla.** `FriendlyByteBuf.writeUtf` (limite 32767 en unités
   UTF-16), l'ordre de `Direction.get2DDataValue()` (sud 0, ouest 1, nord 2, est 3),
   l'ordre de `Rotation.values()`, le nombre de `ChatFormatting` (22), la sémantique de
   `writeItem` sur une pile vide : ces classes ne sont pas dans l'arbre lu. Le port les
   affirme avec une citation ; je ne peux pas les contredire. **`à vérifier`**.
2. **La sémantique de 186 des 222 citations** : elles sont vérifiées mécaniquement
   (fichier, ligne, présence de code) et un échantillon large est lu à la main, mais
   je n'ai pas ouvert chacune à sa ligne. Celles qui portent une constante, un ordre ou une écriture — une trentaine — ont été lues une par une.
3. **`onExecute`, donc tout l'effet des messages** : qui est refusé, qui reçoit quoi,
   ce qui est muté. Le port ne le prétend pas (pas de `Host`) ; l'audit ne peut donc
   pas dire qu'un message « fait » la même chose que Java, seulement qu'il **porte** la
   même chose.
4. **Le réassemblage de `SplitPacket`** : les cinq champs sont bons
   (`SplitPacketMessage.java` `toBytes`), mais recoller exige la table des messages
   (`NetworkChannel.java:437`, `:464`), absente ici.
5. **Les tests** : aucun n'a été exécuté (pas de compilation). Les 121 messages
   `fidèle` sont fidèles au Java **lu**, pas « verts ». Aucun test n'a été réécrit sauf
   les deux de `Skill`, et pour ceux-là la ligne Java est citée en §4.3.
6. **Les six messages absents** (§3) : leurs champs sont listés dans `MANQUANT.md` §7,
   mais je n'ai pas vérifié leur `onExecute` — ils n'ont pas de type ici, donc rien à
   comparer.

---

## 7. Ce qui reste ouvert pour l'orchestrateur

1. **Porter les six messages enregistrés hors du répertoire** (`MANQUANT.md` §7) : trois
   n'ont besoin d'aucune API (`QueryCitizenAIHistory`, `DebugEnablePathfinding`,
   `DebugEnable`), un a déjà son codec (`DebugOutput`, via `common::Component`), deux
   portent un buffer opaque.
2. **Trancher la borne `PostBoxRequest.req_quantity >= 1`** : elle n'a pas de ligne Java.
3. **`RAPPORT.md`** annonce « 128 fichiers, 134 types » sans dire que le canal en
   enregistre 130 fichiers / 139 identifiants. Le chiffre n'est pas faux, la mesure est
   incomplète ; `MANQUANT.md` §7 le complète désormais.
4. **Aucune compilation lancée** : `cargo test --lib network::` est à faire tourner par
   l'orchestrateur, en particulier `citizens::tests::the_skill_table_is_java_order_and_pairs_each_complement`.
