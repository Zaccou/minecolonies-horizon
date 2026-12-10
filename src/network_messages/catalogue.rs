//! The catalogue: one row per message, with the side it runs on, the fields it
//! carries, what it does and which Rust type already holds it.
//!
//! **134 rows for 128 files**, the same arithmetic as
//! the census `network` carries: 125 files with one class, one file with nine nested
//! classes (`PermissionsMessage.java:42-723`), and two abstract bases that are not
//! messages and have no row. `the_rows_add_up_to_the_files` holds this table to
//! `network`'s own census, so the two cannot drift apart in silence.
//!
//! **The five columns that are measurements**, each with the line it came from:
//!
//! | Column | What it is | How it was read |
//! | --- | --- | --- |
//! | `file` | the Java file, relative to `core/network/messages/` | `find … -name '*.java'` |
//! | `line` | the `class` declaration | the file itself |
//! | `id` | the number `NetworkChannel` registers the class under | `NetworkChannel.java:111-279`, `:284` |
//! | `side` | where `onExecute` runs | `getExecutionSide`, or the base it inherits |
//! | `fields` | the payload's field names, as Java spells them | the class's own fields |
//!
//! **`id` is the wire number, and it is the one column Java alone can settle.** The
//! channel registers 139 ids: `0` for `SplitPacketMessage`
//! (`NetworkChannel.java:284`) and `1..=138` for the rest, in `++idx` order
//! (`:111-279`). Six of the 139 are classes that live outside
//! `core/network/messages/` and have no row here (`GlobalResearchTree`,
//! `CustomRecipeManager`, `QueryCitizenAIHistory`, `DebugEnablePathfinding`,
//! `DebugOutput`, `DebugEnable`; `MANQUANT.md` §7). The abstract
//! `OpenBuildWindowMessage` is registered nowhere, so its id is `-1`. That gives
//! `133 + 6 = 139` registered ids and `133 + 1 = 134` rows, and the six holes in the
//! table are exactly those six classes.
//!
//! `SplitPacketMessage` is the one class whose id is not in the `++idx` block: its
//! registration is `rawChannel.registerMessage(0, …)` in `setupInternalMessages`
//! (`:284`), which is the number a reassembled message uses to name its own class
//! (`SplitPacketMessage.java:110`).
//!
//! **`fields` is the payload, not the envelope.** Every colony message also carries
//! `dimensionId` and `colonyId`, and every building message a `buildingId`
//! (`AbstractColonyServerMessage.java:26-31,83-89`,
//! `AbstractBuildingServerMessage.java:19,59-67`). Those three are written by the
//! base class and are already [`crate::network::common::envelope`], so repeating them
//! 108 times would say nothing. `-` means the message carries no payload field at all:
//! it exists for its envelope and its side effect (`StopMusicMessage.java:13-45`,
//! `MarkBuildingDirtyMessage.java:15-47`).
//!
//! **Three sides, and the difference matters.** `Side::Client` is a message the
//! client executes; `Side::Server` one the server executes; `Side::Both` one that
//! declares nothing, and `IMessage.getExecutionSide` returns `null` for it
//! (`api/network/IMessage.java:36-44`) — which is not a figure of speech: Forge runs
//! it wherever it lands, and `SplitPacketMessage` relies on that
//! (`SplitPacketMessage.java:131-143`). A `Server` row whose `side_at` is `0` does not
//! declare a side either: it inherits `SERVER` from
//! `AbstractColonyServerMessage.java:112`. `side_at` is the line of the `return`,
//! so a reader can check the claim in one file without a search — except for
//! `OpenDecoBuildWindow` and `OpenPlantationFieldBuildWindow`, which inherit `CLIENT`
//! from `OpenBuildWindowMessage.java:87` (a `final` method, `:84-88`) and are **not**
//! `Both`: they were listed as "wherever it lands" until this audit, and the inherited
//! `final` says otherwise. Their `side_at` is `87` in *that* file, which the row's
//! `file` column cannot show, so the test names the two.
//!
//! **What this table is not.** It is not a codec (that is [`crate::network`]) and not
//! an `onExecute` (that is [`super::effects`], which names the verb and what the layer
//! below must offer). It is the index: which file, which line, which side, which
//! fields, which type — so that a question about one message can be answered without
//! opening 128 files.

use super::effects::Effect;

/// Which side runs a message (`IMessage.getExecutionSide`, `:36-44`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: vanilla's three answers, and `Both` is the default, not a choice
pub enum Side {
    /// `LogicalSide.CLIENT`: the client executes it.
    Client,
    /// `LogicalSide.SERVER`: the server executes it.
    Server,
    /// `null`: no side declared, so it runs wherever it lands.
    Both,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::Client => "client",
            Side::Server => "server",
            Side::Both => "both",
        }
    }
}

/// One message.
pub struct Row {
    /// The Java file, relative to `src/main/java/com/minecolonies/core/network/messages/`.
    pub file: &'static str,
    /// The `class` declaration line in that file.
    pub line: u32,
    /// The class name, without its `Message` suffix (`InteractionClose` has none).
    ///
    /// `PermissionsView` is the one exception: Java calls the nested class
    /// `PermissionsMessage.View` (`PermissionsMessage.java:42`) and the port's Rust
    /// type is `PermissionsView`, because a bare `View` names nothing.
    pub class: &'static str,
    /// The number `NetworkChannel` registers this class under
    /// (`NetworkChannel.java:111-279`, `:284`); `-1` for the abstract
    /// `OpenBuildWindowMessage`, which is not registered.
    pub id: i32,
    /// Where `onExecute` runs.
    pub side: Side,
    /// The line of the `return LogicalSide.…`, `0` when the class declares none —
    /// see the module note on inheritance and on `Both`.
    pub side_at: u32,
    /// The payload's field names, comma-separated, as Java spells them; `-` for none.
    ///
    /// **The order is not the wire order.** The bytes' order is the codec's business and
    /// lives in [`crate::network`] (where it was audited); here the names are listed
    /// roughly as the constructor sets them, which puts `rotation` before `mirror` for
    /// the build windows where Java writes `mirror` first
    /// (`OpenBuildWindowMessage.java:70-71`).
    pub fields: &'static str,
    /// The verb [`super::effects`] names for it.
    pub effect: Effect,
    /// The Rust type of [`crate::network`] that already carries the same fields.
    pub rust: &'static str,
}

macro_rules! row {
    ($file:literal, $line:literal, $class:literal, $id:literal, $side:expr, $side_at:literal, $fields:literal, $effect:expr, $rust:literal) => {
        Row {
            file: $file,
            line: $line,
            class: $class,
            id: $id,
            side: $side,
            side_at: $side_at,
            fields: $fields,
            effect: $effect,
            rust: $rust,
        }
    };
}

/// The 134 rows, in the tree's own order: `PermissionsMessage.java` first (it sorts
/// before `client/`), then `client/`, `server/`, `splitting/`.
pub static CATALOGUE: [Row; 134] = [
    // ── PermissionsMessage.java, the one file with nine classes ────────────────
    row!("PermissionsMessage.java", 42, "PermissionsView", 7, Side::Client, 87, "colonyID,data,dimension", Effect::ClientView, "PermissionsView"),
    row!("PermissionsMessage.java", 111, "Permission", 12, Side::Server, 153, "colonyID,enable,rank,action,dimension", Effect::Permissions, "Permission"),
    row!("PermissionsMessage.java", 198, "AddPlayer", 13, Side::Server, 250, "colonyID,playerName,dimension", Effect::Permissions, "AddPlayer"),
    row!("PermissionsMessage.java", 272, "AddRank", 17, Side::Both, 0, "colonyID,rankName,dimension", Effect::Permissions, "AddRank"),
    row!("PermissionsMessage.java", 338, "AddPlayerOrFakePlayer", 16, Side::Server, 395, "colonyID,playerName,id,dimension", Effect::Permissions, "AddPlayerOrFakePlayer"),
    row!("PermissionsMessage.java", 419, "ChangePlayerRank", 15, Side::Both, 0, "colonyID,playerID,rank,dimension", Effect::Permissions, "ChangePlayerRank"),
    row!("PermissionsMessage.java", 495, "RemovePlayer", 14, Side::Server, 547, "colonyID,playerID,dimension", Effect::Permissions, "RemovePlayer"),
    row!("PermissionsMessage.java", 576, "RemoveRank", 18, Side::Both, 0, "colonyID,rankId,dimension", Effect::Permissions, "RemoveRank"),
    row!("PermissionsMessage.java", 642, "EditRankType", 19, Side::Both, 0, "colonyId,rankId,rankType,dimension", Effect::Permissions, "EditRankType"),
    // ── client/ ────────────────────────────────────────────────────────────────
    row!("client/BlockParticleEffectMessage.java", 20, "BlockParticleEffect", 93, Side::Client, 70, "pos,block,side", Effect::ClientBlockParticles, "BlockParticleEffect"),
    row!("client/CircleParticleEffectMessage.java", 20, "CircleParticleEffect", 100, Side::Client, 93, "type,posX,posY,posZ,stage", Effect::ClientParticles, "CircleParticleEffect"),
    row!("client/CompostParticleMessage.java", 20, "CompostParticle", 94, Side::Client, 67, "pos", Effect::ClientParticles, "CompostParticle"),
    row!("client/GlobalQuestSyncMessage.java", 17, "GlobalQuestSync", 116, Side::Client, 60, "questBuffer", Effect::ClientManager, "GlobalQuestSync"),
    row!("client/ItemParticleEffectMessage.java", 22, "ItemParticleEffect", 95, Side::Client, 121, "stack,rotationPitch,rotationYaw,eyeHeight,posX,posY,posZ", Effect::ClientParticles, "ItemParticleEffect"),
    row!("client/LocalizedParticleEffectMessage.java", 22, "LocalizedParticleEffect", 96, Side::Client, 86, "stack,posX,posY,posZ", Effect::ClientParticles, "LocalizedParticleEffect"),
    row!("client/OpenBuildWindowMessage.java", 16, "OpenBuildWindow", -1, Side::Client, 87, "pos,path,packName,rotation,mirror", Effect::OpenScreen, "OpenBuildWindow"),
    row!("client/OpenCantFoundColonyWarningMessage.java", 14, "OpenCantFoundColonyWarning", 120, Side::Both, 0, "townHallPos,warningMessageTranslationKey,displayConfigTooltip", Effect::OpenScreen, "OpenCantFoundColonyWarning"),
    row!("client/OpenColonyFoundingCovenantMessage.java", 12, "OpenColonyFoundingCovenant", 118, Side::Both, 0, "closestName,closestDistance,townHallPos", Effect::OpenScreen, "OpenColonyFoundingCovenant"),
    row!("client/OpenDecoBuildWindowMessage.java", 14, "OpenDecoBuildWindow", 113, Side::Client, 87, "pos,path,packName,rotation,mirror", Effect::OpenScreen, "OpenDecoBuildWindow"),
    row!("client/OpenDeleteAbandonColonyMessage.java", 12, "OpenDeleteAbandonColony", 121, Side::Both, 0, "currentTownHallPos,oldColonyPos,oldColonyName,oldColonyId", Effect::OpenScreen, "OpenDeleteAbandonColony"),
    row!("client/OpenPlantationFieldBuildWindowMessage.java", 14, "OpenPlantationFieldBuildWindow", 114, Side::Client, 87, "pos,path,packName,rotation,mirror", Effect::OpenScreen, "OpenPlantationFieldBuildWindow"),
    row!("client/OpenReactivateColonyMessage.java", 12, "OpenReactivateColony", 122, Side::Both, 0, "closestName,closestDistance,townHallPos", Effect::OpenScreen, "OpenReactivateColony"),
    row!("client/OpenSuggestionWindowMessage.java", 19, "OpenSuggestionWindow", 98, Side::Client, 79, "state,pos,stack", Effect::OpenScreen, "OpenSuggestionWindow"),
    row!("client/PlayAudioMessage.java", 27, "PlayAudio", 105, Side::Client, 85, "soundEvent,category", Effect::ClientSound, "PlayAudio"),
    row!("client/SaveStructureNBTMessage.java", 27, "SaveStructureNBT", 115, Side::Client, 97, "compoundNBT,fileName", Effect::ClientFile, "SaveStructureNbt"),
    row!("client/SleepingParticleMessage.java", 16, "SleepingParticle", 102, Side::Client, 57, "x,y,z", Effect::ClientParticles, "SleepingParticle"),
    row!("client/StopMusicMessage.java", 13, "StopMusic", 104, Side::Client, 36, "-", Effect::ClientStopSound, "StopMusic"),
    row!("client/StreamParticleEffectMessage.java", 20, "StreamParticleEffect", 101, Side::Client, 126, "type,sPosX,sPosY,sPosZ,ePosX,ePosY,ePosZ,stage,maxStage", Effect::ClientParticles, "StreamParticleEffect"),
    row!("client/SyncPathMessage.java", 19, "SyncPath", 109, Side::Client, 151, "lastDebugNodesVisited,lastDebugNodesNotVisited,lastDebugNodesPath,debugNodesVisitedLater,debugNodesOrgPath,debugNodesExtra", Effect::ClientDebug, "SyncPath"),
    row!("client/SyncPathReachedMessage.java", 17, "SyncPathReached", 110, Side::Client, 58, "reached", Effect::ClientDebug, "SyncPathReached"),
    row!("client/UpdateChunkCapabilityMessage.java", 23, "UpdateChunkCapability", 10, Side::Client, 69, "chunkCapData", Effect::ClientChunkClaim, "UpdateChunkCapability"),
    row!("client/UpdateChunkRangeCapabilityMessage.java", 27, "UpdateChunkRangeCapability", 97, Side::Client, 96, "caps", Effect::ClientChunkClaim, "UpdateChunkRangeCapability"),
    row!("client/UpdateClientWithCompatibilityMessage.java", 18, "UpdateClientWithCompatibility", 99, Side::Client, 60, "buffer", Effect::ClientManager, "UpdateClientWithCompatibility"),
    row!("client/VanillaParticleMessage.java", 24, "VanillaParticle", 103, Side::Client, 70, "x,y,z,type", Effect::ClientParticles, "VanillaParticle"),
    row!("client/colony/ColonyListMessage.java", 19, "ColonyList", 130, Side::Both, 0, "id,center,name,citizencount,owner,prestige", Effect::ClientMap, "ColonyList"),
    row!("client/colony/ColonyViewAnimalViewDataMessage.java", 26, "ColonyViewAnimalViewData", 108, Side::Client, 106, "colonyId,dimension,animals,animalBuf,refresh", Effect::ClientView, "ColonyViewAnimalViewData"),
    row!("client/colony/ColonyViewBuildingExtensionsUpdateMessage.java", 26, "ColonyViewBuildingExtensionsUpdate", 6, Side::Client, 101, "colonyId,dimension,extensions", Effect::ClientView, "ColonyViewBuildingExtensionsUpdate"),
    row!("client/colony/ColonyViewBuildingViewMessage.java", 21, "ColonyViewBuildingView", 4, Side::Client, 89, "colonyId,buildingId,buildingData,dimension", Effect::ClientView, "ColonyViewBuildingView"),
    row!("client/colony/ColonyViewCitizenViewMessage.java", 21, "ColonyViewCitizenView", 2, Side::Client, 79, "colonyId,citizenId,citizenBuffer,dimension", Effect::ClientView, "ColonyViewCitizenView"),
    row!("client/colony/ColonyViewMessage.java", 22, "ColonyView", 1, Side::Client, 90, "colonyId,isNewSubscription,colonyBuffer,dim", Effect::ClientView, "ColonyView"),
    row!("client/colony/ColonyViewRemoveBuildingMessage.java", 17, "ColonyViewRemoveBuilding", 5, Side::Client, 60, "colonyId,buildingId", Effect::ClientView, "ColonyViewRemoveBuilding"),
    row!("client/colony/ColonyViewRemoveCitizenMessage.java", 16, "ColonyViewRemoveCitizen", 3, Side::Client, 59, "colonyId,citizenId", Effect::ClientView, "ColonyViewRemoveCitizen"),
    row!("client/colony/ColonyViewRemoveMessage.java", 17, "ColonyViewRemove", 36, Side::Client, 51, "id,dimension", Effect::ClientView, "ColonyViewRemove"),
    row!("client/colony/ColonyViewRemoveWorkOrderMessage.java", 16, "ColonyViewRemoveWorkOrder", 9, Side::Client, 60, "colonyId,workOrderId", Effect::ClientView, "ColonyViewRemoveWorkOrder"),
    row!("client/colony/ColonyViewResearchManagerViewMessage.java", 23, "ColonyViewResearchManagerView", 11, Side::Client, 81, "colonyId,researchManagerData,dimension", Effect::ClientView, "ColonyViewResearchManagerView"),
    row!("client/colony/ColonyViewWorkOrderMessage.java", 24, "ColonyViewWorkOrder", 8, Side::Client, 79, "colonyId,dimension,workOrderBuffer", Effect::ClientView, "ColonyViewWorkOrder"),
    row!("client/colony/ColonyVisitorViewDataMessage.java", 25, "ColonyVisitorViewData", 107, Side::Client, 105, "colonyId,dimension,visitors,visitorBuf,refresh", Effect::ClientView, "ColonyVisitorViewData"),
    row!("client/colony/GlobalDiseaseSyncMessage.java", 17, "GlobalDiseaseSync", 117, Side::Client, 59, "buffer", Effect::ClientManager, "GlobalDiseaseSync"),
    row!("client/colony/OpenBuildingUIMessage.java", 22, "OpenBuildingUI", 119, Side::Client, 73, "colonyId,buildingId,dimension", Effect::OpenScreen, "OpenBuildingUI"),
    row!("client/colony/PlayMusicAtPosMessage.java", 23, "PlayMusicAtPos", 106, Side::Client, 97, "soundEvent,pos,dimensionID,volume,pitch", Effect::ClientSound, "PlayMusicAtPos"),
    row!("client/colony/PlaySoundForCitizenMessage.java", 29, "PlaySoundForCitizen", 112, Side::Client, 182, "entityid,soundEvent,soundSource,pos,dimensionID,volume,pitch,length,repetitions", Effect::ClientSound, "PlaySoundForCitizen"),
    row!("server/ClickGuiButtonTriggerMessage.java", 12, "ClickGuiButtonTrigger", 125, Side::Server, 57, "buttonId,resource", Effect::Advancement, "ClickGuiButtonTrigger"),
    row!("server/CreateColonyMessage.java", 36, "CreateColony", 34, Side::Server, 101, "townHall,claim,colonyName,packName,pathName", Effect::ColonyWrite, "CreateColony"),
    row!("server/DecorationBuildRequestMessage.java", 37, "DecorationBuildRequest", 62, Side::Server, 138, "pos,packName,path,rotation,mirror,dimension,workOrderType,builder", Effect::WorkOrders, "DecorationBuildRequest"),
    row!("server/DirectPlaceMessage.java", 38, "DirectPlace", 63, Side::Server, 108, "state,pos,stack", Effect::BlockWrite, "DirectPlace"),
    row!("server/GetColonyInfoMessage.java", 33, "GetColonyInfo", 89, Side::Server, 66, "pos", Effect::OpenScreen, "GetColonyInfo"),
    row!("server/ItemSettingMessage.java", 13, "ItemSetting", 138, Side::Both, 0, "settingName,settingValue", Effect::PlayerItem, "ItemSetting"),
    row!("server/MarkStoryReadOnItemMessage.java", 19, "MarkStoryReadOnItem", 91, Side::Server, 61, "hand", Effect::PlayerItem, "MarkStoryReadOnItem"),
    row!("server/OpenGuiWindowTriggerMessage.java", 12, "OpenGuiWindowTrigger", 124, Side::Server, 49, "resource", Effect::Advancement, "OpenGuiWindowTrigger"),
    row!("server/PickUpTownhallMessage.java", 24, "PickUpTownhall", 90, Side::Server, 57, "pos", Effect::BlockWrite, "PickUpTownhall"),
    row!("server/PlantationFieldBuildRequestMessage.java", 37, "PlantationFieldBuildRequest", 82, Side::Server, 146, "pos,packName,path,rotation,mirror,dimension,workOrderType,builder", Effect::WorkOrders, "PlantationFieldBuildRequest"),
    row!("server/PlayerAssistantBuildRequestMessage.java", 17, "PlayerAssistantBuildRequest", 133, Side::Server, 0, "workorderID,interactPos", Effect::BlockWrite, "PlayerAssistantBuildRequest"),
    row!("server/ReactivateBuildingMessage.java", 23, "ReactivateBuilding", 111, Side::Server, 75, "pos", Effect::BuildingWrite, "ReactivateBuilding"),
    row!("server/RemoveFromRallyingListMessage.java", 24, "RemoveFromRallyingList", 126, Side::Server, 75, "banner,location", Effect::PlayerItem, "RemoveFromRallyingList"),
    row!("server/ResourceScrollSaveWarehouseSnapshotMessage.java", 23, "ResourceScrollSaveWarehouseSnapshot", 131, Side::Server, 107, "builderPos,snapshot,workOrderHash", Effect::PlayerItem, "ResourceScrollSaveWarehouseSnapshot"),
    row!("server/SwitchBuildingWithToolMessage.java", 16, "SwitchBuildingWithTool", 79, Side::Server, 68, "stack", Effect::PlayerItem, "SwitchBuildingWithTool"),
    row!("server/SwitchRecipeCraftingTeachingMessage.java", 14, "SwitchRecipeCraftingTeaching", 132, Side::Server, 38, "-", Effect::PlayerContainer, "SwitchRecipeCraftingTeaching"),
    row!("server/ToggleBannerRallyGuardsMessage.java", 22, "ToggleBannerRallyGuards", 127, Side::Server, 64, "banner", Effect::PlayerItem, "ToggleBannerRallyGuards"),
    row!("server/TransferRecipeCraftingTeachingMessage.java", 21, "TransferRecipeCraftingTeaching", 123, Side::Server, 82, "complete,itemStacks", Effect::PlayerContainer, "TransferRecipeCraftingTeaching"),
    row!("server/colony/ChangeFreeToInteractBlockMessage.java", 24, "ChangeFreeToInteractBlock", 33, Side::Server, 0, "pos,block,type,mode", Effect::ColonySetting, "ChangeFreeToInteractBlock"),
    row!("server/colony/ColonyAbandonOwnMessage.java", 18, "ColonyAbandonOwn", 38, Side::Server, 36, "-", Effect::ColonySetting, "ColonyAbandonOwn"),
    row!("server/colony/ColonyDeleteOwnMessage.java", 19, "ColonyDeleteOwn", 35, Side::Server, 37, "-", Effect::ColonyWrite, "ColonyDeleteOwn"),
    row!("server/colony/ColonyFlagChangeMessage.java", 18, "ColonyFlagChange", 53, Side::Server, 0, "patterns", Effect::ColonySetting, "ColonyFlagChange"),
    row!("server/colony/ColonyNameStyleMessage.java", 11, "ColonyNameStyle", 87, Side::Server, 0, "style", Effect::ColonySetting, "ColonyNameStyle"),
    row!("server/colony/ColonyStructureStyleMessage.java", 11, "ColonyStructureStyle", 54, Side::Server, 0, "pack", Effect::ColonySetting, "ColonyStructureStyle"),
    row!("server/colony/ColonyTextureStyleMessage.java", 11, "ColonyTextureStyle", 80, Side::Server, 0, "style", Effect::ColonySetting, "ColonyTextureStyle"),
    row!("server/colony/HireMercenaryMessage.java", 16, "HireMercenary", 59, Side::Server, 0, "-", Effect::SpawnEntity, "HireMercenary"),
    row!("server/colony/HireSpiesMessage.java", 18, "HireSpies", 68, Side::Server, 0, "-", Effect::ColonySetting, "HireSpies"),
    row!("server/colony/InteractionClose.java", 16, "InteractionClose", 88, Side::Server, 0, "citizenId,key", Effect::CitizenWrite, "InteractionClose"),
    row!("server/colony/InteractionResponse.java", 16, "InteractionResponse", 66, Side::Server, 0, "citizenId,key,responseId", Effect::CitizenWrite, "InteractionResponse"),
    row!("server/colony/OpenInventoryMessage.java", 27, "OpenInventory", 21, Side::Server, 0, "name,inventoryType,entityID,tePos", Effect::OpenContainer, "OpenInventory"),
    row!("server/colony/TeamColonyColorChangeMessage.java", 16, "TeamColonyColorChange", 52, Side::Server, 0, "colorOrdinal", Effect::ColonySetting, "TeamColonyColorChange"),
    row!("server/colony/TeleportToColonyMessage.java", 33, "TeleportToColony", 64, Side::Server, 0, "originColonyId,cost,pos", Effect::Teleport, "TeleportToColony"),
    row!("server/colony/TownHallRenameMessage.java", 15, "TownHallRename", 22, Side::Server, 0, "name", Effect::ColonySetting, "TownHallRename"),
    row!("server/colony/TriggerConnectionEventMessage.java", 17, "TriggerConnectionEvent", 39, Side::Server, 0, "connectionEventData,targetColonyId", Effect::ColonySetting, "TriggerConnectionEvent"),
    row!("server/colony/UpdateRequestStateMessage.java", 17, "UpdateRequestState", 48, Side::Server, 0, "itemStack,state", Effect::RequestState, "UpdateRequestState"),
    row!("server/colony/WorkOrderChangeMessage.java", 13, "WorkOrderChange", 26, Side::Server, 0, "workOrderId,priority,removeWorkOrder", Effect::WorkOrders, "WorkOrderChange"),
    row!("server/colony/building/AddMinimumStockToBuildingModuleMessage.java", 16, "AddMinimumStockToBuildingModule", 69, Side::Server, 0, "itemStack,quantity", Effect::ModuleWrite, "AddMinimumStockToBuildingModule"),
    row!("server/colony/building/AlterRestaurantMenuItemMessage.java", 16, "AlterRestaurantMenuItem", 92, Side::Server, 0, "itemStack,id,add", Effect::ModuleWrite, "AlterRestaurantMenuItem"),
    row!("server/colony/building/AssignFilterableEntityMessage.java", 16, "AssignFilterableEntity", 77, Side::Server, 0, "assign,entity,id", Effect::ModuleWrite, "AssignFilterableEntity"),
    row!("server/colony/building/AssignFilterableItemMessage.java", 16, "AssignFilterableItem", 51, Side::Server, 0, "assign,item,id", Effect::ModuleWrite, "AssignFilterableItem"),
    row!("server/colony/building/BuildPickUpMessage.java", 15, "BuildPickUp", 78, Side::Server, 0, "-", Effect::BuildingWrite, "BuildPickUp"),
    row!("server/colony/building/BuildRequestMessage.java", 18, "BuildRequest", 20, Side::Server, 0, "mode,builder", Effect::BuildingWrite, "BuildRequest"),
    row!("server/colony/building/BuildingSetStyleMessage.java", 14, "BuildingSetStyle", 49, Side::Server, 0, "structurePack", Effect::BuildingWrite, "BuildingSetStyle"),
    row!("server/colony/building/ChangeDeliveryPriorityMessage.java", 13, "ChangeDeliveryPriority", 44, Side::Server, 0, "up", Effect::BuildingWrite, "ChangeDeliveryPriority"),
    row!("server/colony/building/CourierHiringModeMessage.java", 16, "CourierHiringMode", 84, Side::Server, 0, "id,mode", Effect::ModuleWrite, "CourierHiringMode"),
    row!("server/colony/building/ForcePickupMessage.java", 21, "ForcePickup", 45, Side::Server, 0, "-", Effect::BuildingWrite, "ForcePickup"),
    row!("server/colony/building/GiveToolMessage.java", 23, "GiveTool", 37, Side::Server, 0, "item", Effect::PlayerItem, "GiveTool"),
    row!("server/colony/building/HireFireMessage.java", 16, "HireFire", 25, Side::Server, 0, "hire,citizenID,moduleId", Effect::ModuleWrite, "HireFire"),
    row!("server/colony/building/HutRenameMessage.java", 14, "HutRename", 60, Side::Server, 0, "name", Effect::BuildingWrite, "HutRename"),
    row!("server/colony/building/MarkBuildingDirtyMessage.java", 15, "MarkBuildingDirty", 32, Side::Server, 0, "-", Effect::BuildingWrite, "MarkBuildingDirty"),
    row!("server/colony/building/OpenCraftingGUIMessage.java", 27, "OpenCraftingGUI", 41, Side::Server, 0, "id", Effect::OpenContainer, "OpenCraftingGUI"),
    row!("server/colony/building/QuarryHiringModeMessage.java", 16, "QuarryHiringMode", 85, Side::Server, 0, "mode,moduleID", Effect::ModuleWrite, "QuarryHiringMode"),
    row!("server/colony/building/RecallCitizenHutMessage.java", 27, "RecallCitizenHut", 30, Side::Server, 0, "-", Effect::Teleport, "RecallCitizenHut"),
    row!("server/colony/building/RemoveMinimumStockFromBuildingModuleMessage.java", 16, "RemoveMinimumStockFromBuildingModule", 70, Side::Server, 0, "moduleId,itemStack", Effect::ModuleWrite, "RemoveMinimumStockFromBuildingModule"),
    row!("server/colony/building/ResetFilterableItemMessage.java", 15, "ResetFilterableItem", 83, Side::Server, 0, "id", Effect::ModuleWrite, "ResetFilterableItem"),
    row!("server/colony/building/TransferItemsRequestMessage.java", 29, "TransferItemsRequest", 31, Side::Server, 0, "itemStack,quantity,attemptResolve", Effect::ModuleWrite, "TransferItemsRequest"),
    row!("server/colony/building/TriggerSettingMessage.java", 24, "TriggerSetting", 76, Side::Server, 0, "key,value,moduleID,buildingPos", Effect::ModuleWrite, "TriggerSetting"),
    row!("server/colony/building/builder/BuilderSelectWorkOrderMessage.java", 11, "BuilderSelectWorkOrder", 75, Side::Server, 0, "workOrder", Effect::WorkOrders, "BuilderSelectWorkOrder"),
    row!("server/colony/building/enchanter/EnchanterWorkerSetMessage.java", 16, "EnchanterWorkerSet", 65, Side::Server, 0, "worker,add", Effect::ModuleWrite, "EnchanterWorkerSet"),
    row!("server/colony/building/fields/AssignFieldMessage.java", 18, "AssignField", 27, Side::Server, 0, "moduleID,fieldData,assign", Effect::ModuleWrite, "AssignField"),
    row!("server/colony/building/fields/AssignmentModeMessage.java", 15, "AssignmentMode", 28, Side::Server, 0, "id,assignmentMode", Effect::ModuleWrite, "AssignmentMode"),
    row!("server/colony/building/fields/FarmFieldPlotResizeMessage.java", 22, "FarmFieldPlotResize", 71, Side::Both, 0, "size,direction,position", Effect::ModuleWrite, "FarmFieldPlotResize"),
    row!("server/colony/building/fields/FarmFieldRegistrationMessage.java", 17, "FarmFieldRegistration", 72, Side::Server, 0, "position", Effect::ModuleWrite, "FarmFieldRegistration"),
    row!("server/colony/building/fields/FarmFieldUpdateSeedMessage.java", 16, "FarmFieldUpdateSeed", 73, Side::Server, 0, "newSeed,position", Effect::ModuleWrite, "FarmFieldUpdateSeed"),
    row!("server/colony/building/guard/GuardSetMinePosMessage.java", 16, "GuardSetMinePos", 29, Side::Server, 0, "minePos,hasMinePos", Effect::ModuleWrite, "GuardSetMinePos"),
    row!("server/colony/building/home/AssignUnassignMessage.java", 20, "AssignUnassign", 40, Side::Server, 0, "assign,citizenID,jobEntry", Effect::ModuleWrite, "AssignUnassign"),
    row!("server/colony/building/miner/MinerRepairLevelMessage.java", 15, "MinerRepairLevel", 81, Side::Server, 0, "level", Effect::ModuleWrite, "MinerRepairLevel"),
    row!("server/colony/building/miner/MinerSetLevelMessage.java", 15, "MinerSetLevel", 23, Side::Server, 0, "level", Effect::ModuleWrite, "MinerSetLevel"),
    row!("server/colony/building/postbox/PostBoxRequestMessage.java", 16, "PostBoxRequest", 58, Side::Server, 0, "itemStack,deliverAvailable,reqQuantity", Effect::RequestState, "PostBoxRequest"),
    row!("server/colony/building/university/TryResearchMessage.java", 18, "TryResearch", 67, Side::Server, 0, "researchId,branch,reset", Effect::ModuleWrite, "TryResearch"),
    row!("server/colony/building/warehouse/SortBuildingMessage.java", 17, "SortBuilding", 57, Side::Server, 0, "-", Effect::BuildingWrite, "SortBuilding"),
    row!("server/colony/building/warehouse/UpgradeWarehouseMessage.java", 18, "UpgradeWarehouse", 46, Side::Server, 0, "-", Effect::BuildingWrite, "UpgradeWarehouse"),
    row!("server/colony/building/worker/AddRemoveRecipeMessage.java", 35, "AddRemoveRecipe", 42, Side::Server, 0, "remove,storage,id", Effect::ModuleWrite, "AddRemoveRecipe"),
    row!("server/colony/building/worker/BuildingHiringModeMessage.java", 16, "BuildingHiringMode", 61, Side::Server, 0, "mode,moduleId", Effect::ModuleWrite, "BuildingHiringMode"),
    row!("server/colony/building/worker/ChangeRecipePriorityMessage.java", 15, "ChangeRecipePriority", 43, Side::Server, 0, "recipeLocation,up,id,fullMove", Effect::ModuleWrite, "ChangeRecipePriority"),
    row!("server/colony/building/worker/RecallCitizenMessage.java", 30, "RecallCitizen", 24, Side::Server, 0, "-", Effect::Teleport, "RecallCitizen"),
    row!("server/colony/building/worker/ToggleRecipeMessage.java", 15, "ToggleRecipe", 86, Side::Server, 0, "recipeLocation,id", Effect::ModuleWrite, "ToggleRecipe"),
    row!("server/colony/citizen/AdjustSkillCitizenMessage.java", 20, "AdjustSkillCitizen", 74, Side::Server, 0, "citizenId,quantity,skill", Effect::CitizenWrite, "AdjustSkillCitizen"),
    row!("server/colony/citizen/PauseCitizenMessage.java", 14, "PauseCitizen", 55, Side::Server, 0, "citizenID", Effect::CitizenWrite, "PauseCitizen"),
    row!("server/colony/citizen/RecallSingleCitizenMessage.java", 24, "RecallSingleCitizen", 50, Side::Server, 0, "citizenId", Effect::Teleport, "RecallSingleCitizen"),
    row!("server/colony/citizen/RestartCitizenMessage.java", 18, "RestartCitizen", 56, Side::Server, 0, "citizenID", Effect::CitizenWrite, "RestartCitizen"),
    row!("server/colony/citizen/TransferItemsToCitizenRequestMessage.java", 26, "TransferItemsToCitizenRequest", 47, Side::Server, 0, "citizenId,itemStack,quantity", Effect::CitizenWrite, "TransferItemsToCitizenRequest"),
    row!("splitting/SplitPacketMessage.java", 21, "SplitPacket", 0, Side::Both, 0, "communicationId,packetIndex,terminator,innerMessageId,payload", Effect::Dispatch, "SplitPacket"),
];

/// The row of a class, by the name this table spells it.
pub fn of_class(class: &str) -> Option<&'static Row> {
    CATALOGUE.iter().find(|row| row.class == class)
}

/// The row whose wire number is `id`, which is what a reassembled fragment carries
/// (`SplitPacketMessage.java:110`) and what a router reads.
pub fn of_id(id: i32) -> Option<&'static Row> {
    CATALOGUE.iter().find(|row| row.id == id)
}

/// The wire numbers `NetworkChannel` registers but no row here covers: six classes
/// registered from outside `core/network/messages/` (`GlobalResearchTree` is 128; the
/// test `the_ids_are_the_ones_network_channel_registers` derives this list as the
/// complement of the rows in `0..=138`, so the two cannot drift apart).
const UNROWED_REGISTERED: [i32; 6] = [128, 129, 134, 135, 136, 137];

/// Whether `NetworkChannel` registers a class under `id` — the table
/// `SplitPacketMessage.java:110` reads (`getMessagesTypes().get(innerMessageId)`):
/// `0` for `SplitPacketMessage` (`NetworkChannel.java:284`) and `1..=138` by `++idx`
/// (`NetworkChannel.java:111-279`). A row is not proof of registration: the abstract
/// `OpenBuildWindow` carries id `-1` here and is registered nowhere.
pub(crate) fn registered(id: i32) -> bool {
    UNROWED_REGISTERED.contains(&id) || of_id(id).is_some_and(|row| row.id >= 0)
}

/// The rows of a file. Nine for `PermissionsMessage.java`, one for the rest.
pub fn of_file(file: &str) -> Vec<&'static Row> {
    CATALOGUE.iter().filter(|row| row.file == file).collect()
}

/// The row that names a Rust type of [`crate::network`].
pub fn of_rust(rust: &str) -> Option<&'static Row> {
    CATALOGUE.iter().find(|row| row.rust == rust)
}

/// Every row that runs on a side.
pub fn on(side: Side) -> Vec<&'static Row> {
    CATALOGUE.iter().filter(|row| row.side == side).collect()
}

/// Every row whose `onExecute` does `effect`.
pub fn doing(effect: Effect) -> Vec<&'static Row> {
    CATALOGUE.iter().filter(|row| row.effect == effect).collect()
}

/// The distinct files the table names, sorted: 126 of them, the tree's 128 less the
/// two abstract bases, which carry no message and have no row.
pub fn files() -> Vec<&'static str> {
    let mut files: Vec<&'static str> = CATALOGUE.iter().map(|row| row.file).collect();
    files.sort_unstable();
    files.dedup();
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_messages::census::network_types;
    use crate::network_messages::effects;

    /// 125 files with one class, one with nine, and the two abstract bases which are
    /// not messages: `125 + 1 + 2 = 128` files, `125 + 9 = 134` rows.
    #[test]
    fn the_rows_add_up_to_the_files() {
        assert_eq!(CATALOGUE.len(), 134, "125 single-class files plus nine nested");
        assert_eq!(
            files().len(),
            126,
            "126 message files: the tree's 128 less the two abstract bases"
        );
        assert_eq!(of_file("PermissionsMessage.java").len(), 9);
        for file in files() {
            if file != "PermissionsMessage.java" {
                assert_eq!(of_file(file).len(), 1, "{file} has one class");
            }
        }
    }

    /// The two tables are the same table: a file `network` holds a type for is a file
    /// with a row here, and the Rust type is the one `network` names.
    #[test]
    fn every_row_names_a_type_that_network_holds() {
        let types = network_types();
        for row in &CATALOGUE {
            assert!(
                types.contains(&row.rust),
                "{} names {} which network does not have",
                row.class,
                row.rust
            );
        }
    }

    #[test]
    fn every_rust_type_network_holds_has_a_row() {
        for name in network_types() {
            assert!(
                of_rust(name).is_some(),
                "{name} is in network and in no catalogue row"
            );
        }
    }

    #[test]
    fn no_two_rows_claim_the_same_class() {
        for (index, row) in CATALOGUE.iter().enumerate() {
            for other in CATALOGUE.iter().skip(index + 1) {
                assert_ne!(row.class, other.class, "{} is claimed twice", row.class);
            }
        }
    }

    #[test]
    fn the_rows_are_sorted_by_file_then_line() {
        let mut sorted: Vec<(&str, u32)> = CATALOGUE.iter().map(|r| (r.file, r.line)).collect();
        let original = sorted.clone();
        sorted.sort_unstable();
        assert_eq!(original, sorted, "a row is out of the tree's order");
    }

    #[test]
    fn the_sides_are_thirty_eight_eighty_four_and_twelve() {
        // 38 client (36 declaring, 2 inheriting CLIENT from OpenBuildWindowMessage.java:87),
        // 84 server (22 declaring, 62 inheriting SERVER from
        // AbstractColonyServerMessage.java:112), 12 both.
        assert_eq!(
            on(Side::Client).len(),
            38,
            "36 classes return CLIENT and two inherit it"
        );
        assert_eq!(on(Side::Server).len(), 84);
        assert_eq!(on(Side::Both).len(), 12, "the rest declare null (both sides)");
        assert_eq!(38 + 84 + 12, 134);
        // the two that inherit CLIENT from a final method instead of declaring it
        let inheriting: Vec<&str> = on(Side::Client)
            .into_iter()
            .filter(|row| {
                row.class == "OpenDecoBuildWindow" || row.class == "OpenPlantationFieldBuildWindow"
            })
            .map(|row| row.class)
            .collect();
        assert_eq!(
            inheriting,
            vec!["OpenDecoBuildWindow", "OpenPlantationFieldBuildWindow"],
            "the two build windows inherit their side from a final method"
        );
        for row in on(Side::Client)
            .into_iter()
            .filter(|row| inheriting.contains(&row.class))
        {
            assert_eq!(
                row.side_at, 87,
                "{} inherits CLIENT at OpenBuildWindowMessage.java:87",
                row.class
            );
        }
        assert_eq!(
            on(Side::Server).iter().filter(|row| row.side_at == 0).count(),
            62,
            "62 server messages inherit their side instead of declaring it"
        );
    }

    #[test]
    fn a_declared_side_names_the_line_and_an_inherited_one_says_zero() {
        for row in &CATALOGUE {
            match row.side {
                // declared, or inherited from OpenBuildWindowMessage.java:87 — either
                // way the line exists and the row can be checked in one file
                Side::Client => assert!(row.side_at > 0, "{} runs on the client where?", row.class),
                Side::Both => assert_eq!(row.side_at, 0, "{} declares a side and Both", row.class),
                // a server message either declares SERVER or inherits it from
                // AbstractColonyServerMessage.java:112, which is `side_at == 0`
                Side::Server => {}
            }
        }
        assert_eq!(
            on(Side::Server).into_iter().filter(|row| row.side_at > 0).count(),
            22,
            "22 server messages declare their side; the other 62 inherit it"
        );
        // the five inherited ones, named so the arithmetic above is checkable
        let inherited: Vec<&str> = on(Side::Server)
            .into_iter()
            .filter(|row| row.side_at == 0)
            .map(|row| row.class)
            .collect();
        assert_eq!(
            inherited,
            vec![
                "PlayerAssistantBuildRequest",
                "ChangeFreeToInteractBlock",
                "ColonyFlagChange",
                "ColonyNameStyle",
                "ColonyStructureStyle",
                "ColonyTextureStyle",
                "HireMercenary",
                "HireSpies",
                "InteractionClose",
                "InteractionResponse",
                "OpenInventory",
                "TeamColonyColorChange",
                "TeleportToColony",
                "TownHallRename",
                "TriggerConnectionEvent",
                "UpdateRequestState",
                "WorkOrderChange",
                "AddMinimumStockToBuildingModule",
                "AlterRestaurantMenuItem",
                "AssignFilterableEntity",
                "AssignFilterableItem",
                "BuildPickUp",
                "BuildRequest",
                "BuildingSetStyle",
                "ChangeDeliveryPriority",
                "CourierHiringMode",
                "ForcePickup",
                "GiveTool",
                "HireFire",
                "HutRename",
                "MarkBuildingDirty",
                "OpenCraftingGUI",
                "QuarryHiringMode",
                "RecallCitizenHut",
                "RemoveMinimumStockFromBuildingModule",
                "ResetFilterableItem",
                "TransferItemsRequest",
                "TriggerSetting",
                "BuilderSelectWorkOrder",
                "EnchanterWorkerSet",
                "AssignField",
                "AssignmentMode",
                "FarmFieldRegistration",
                "FarmFieldUpdateSeed",
                "GuardSetMinePos",
                "AssignUnassign",
                "MinerRepairLevel",
                "MinerSetLevel",
                "PostBoxRequest",
                "TryResearch",
                "SortBuilding",
                "UpgradeWarehouse",
                "AddRemoveRecipe",
                "BuildingHiringMode",
                "ChangeRecipePriority",
                "RecallCitizen",
                "ToggleRecipe",
                "AdjustSkillCitizen",
                "PauseCitizen",
                "RecallSingleCitizen",
                "RestartCitizen",
                "TransferItemsToCitizenRequest",
            ]
        );
    }

    #[test]
    fn a_client_row_does_what_only_a_client_can_do() {
        for row in on(Side::Client) {
            assert!(
                row.effect.is_client(),
                "{} runs on the client and does {}",
                row.class,
                row.effect.name()
            );
        }
    }

    #[test]
    fn a_server_row_that_is_not_dispatch_does_what_only_a_server_can_do() {
        for row in on(Side::Server) {
            assert!(
                !row.effect.is_client() || row.effect == Effect::OpenScreen,
                "{} runs on the server and does {}",
                row.class,
                row.effect.name()
            );
        }
    }

    /// `GetColonyInfoMessage` is the one server message whose act is on the client: it
    /// answers the player with one of the four founding windows
    /// (`GetColonyInfoMessage.java:88,98,102,106,110,123`).
    #[test]
    fn the_server_that_opens_a_window_is_get_colony_info_alone() {
        let openers: Vec<&str> = doing(Effect::OpenScreen)
            .into_iter()
            .filter(|row| row.side == Side::Server)
            .map(|row| row.class)
            .collect();
        assert_eq!(openers, vec!["GetColonyInfo"]);
    }

    #[test]
    fn every_effect_of_the_vocabulary_is_used_by_a_row() {
        for effect in Effect::ALL {
            assert!(
                !doing(effect).is_empty(),
                "{} is a verb no message uses",
                effect.name()
            );
        }
    }

    #[test]
    fn the_client_rows_are_the_thirty_eight_readers_counted_by_kind() {
        let views = doing(Effect::ClientView).len();
        assert_eq!(views, 13, "the colony view, its eleven companions and the permission pane");
        assert_eq!(doing(Effect::ClientParticles).len(), 7, "seven spawn a particle type");
        assert_eq!(
            doing(Effect::ClientBlockParticles).len(),
            1,
            "one asks for a block state's own break particles"
        );
        assert_eq!(doing(Effect::ClientSound).len(), 3, "two jingles and a citizen voice");
        assert_eq!(doing(Effect::ClientStopSound).len(), 1, "the one stop-all");
        assert_eq!(doing(Effect::ClientDebug).len(), 2, "the two path debug messages");
        assert_eq!(doing(Effect::ClientChunkClaim).len(), 2, "one chunk, one range");
        assert_eq!(doing(Effect::ClientManager).len(), 3, "compatibility, quests, diseases");
        assert_eq!(doing(Effect::ClientFile).len(), 1, "the saved schematic");
        assert_eq!(doing(Effect::ClientMap).len(), 1, "the colony list");
    }

    /// A `-` row carries nothing but its envelope. The list is short because five rows
    /// used to lie: `CreateColony` writes five fields (`:80-84`), `GetColonyInfo` and
    /// `PickUpTownhall` one each (`:53`, `:44`), and the two build windows inherit the
    /// five of `OpenBuildWindowMessage` (`:67-71`).
    #[test]
    fn the_empty_payloads_are_the_thirteen_that_say_so() {
        let empty: Vec<&str> = CATALOGUE
            .iter()
            .filter(|row| row.fields == "-")
            .map(|row| row.class)
            .collect();
        assert_eq!(
            empty,
            vec![
                "StopMusic",
                "SwitchRecipeCraftingTeaching",
                "ColonyAbandonOwn",
                "ColonyDeleteOwn",
                "HireMercenary",
                "HireSpies",
                "BuildPickUp",
                "ForcePickup",
                "MarkBuildingDirty",
                "RecallCitizenHut",
                "SortBuilding",
                "UpgradeWarehouse",
                "RecallCitizen",
            ],
            "a row with no field is a message carried by its envelope alone"
        );
    }

    /// The five rows this audit corrected, each against the `toBytes` that writes them.
    #[test]
    fn the_five_rows_that_carry_more_than_their_envelope() {
        for (class, fields, source) in [
            (
                "CreateColony",
                "townHall,claim,colonyName,packName,pathName",
                "CreateColonyMessage.java:80-84",
            ),
            ("GetColonyInfo", "pos", "GetColonyInfoMessage.java:53"),
            ("PickUpTownhall", "pos", "PickUpTownhallMessage.java:44"),
            (
                "OpenDecoBuildWindow",
                "pos,path,packName,rotation,mirror",
                "OpenBuildWindowMessage.java:67-71",
            ),
            (
                "OpenPlantationFieldBuildWindow",
                "pos,path,packName,rotation,mirror",
                "OpenBuildWindowMessage.java:67-71",
            ),
        ] {
            let row = of_class(class).unwrap_or_else(|| panic!("{class} has no row"));
            assert_eq!(row.fields, fields, "{class} is written by {source}");
        }
    }

    /// The wire numbers: 139 ids `0..=138` in `NetworkChannel`, 133 of them on a row,
    /// and the six holes are the six classes registered from outside this directory.
    #[test]
    fn the_ids_are_the_ones_network_channel_registers() {
        let mut ids: Vec<i32> = CATALOGUE
            .iter()
            .filter(|row| row.id >= 0)
            .map(|row| row.id)
            .collect();
        assert_eq!(ids.len(), 133, "139 ids, six classes outside this directory");
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 133, "two rows claim the same id");
        assert_eq!(ids.first(), Some(&0));
        assert_eq!(ids.last(), Some(&138));

        // the six holes, named: a class NetworkChannel registers with no row here
        let holes: Vec<i32> = (0..=138)
            .filter(|id| !CATALOGUE.iter().any(|row| row.id == *id))
            .collect();
        assert_eq!(holes, vec![128, 129, 134, 135, 136, 137]);
        assert_eq!(holes, UNROWED_REGISTERED.to_vec());
        assert_eq!(of_class("OpenBuildWindow").map(|row| row.id), Some(-1));

        // the column is usable: a fragment's `innerMessageId` resolves to a row
        assert_eq!(of_id(0).map(|row| row.class), Some("SplitPacket"));
        assert_eq!(of_id(-1).map(|row| row.class), Some("OpenBuildWindow"));
        assert!(of_id(128).is_none(), "GlobalResearchTree has no row");
        for row in &CATALOGUE {
            assert_eq!(of_id(row.id).map(|found| found.class), Some(row.class));
        }

        // anchors a reader can check in NetworkChannel.java without the whole table
        for (class, id, source) in [
            ("SplitPacket", 0, "NetworkChannel.java:284"),
            ("ColonyView", 1, "NetworkChannel.java:114"),
            ("PermissionsView", 7, "NetworkChannel.java:120"),
            ("ItemSetting", 138, "NetworkChannel.java:279"),
        ] {
            assert_eq!(
                of_class(class)
                    .unwrap_or_else(|| panic!("{class} has no row"))
                    .id,
                id,
                "{class} is registered at {source}"
            );
        }
    }

    #[test]
    fn a_row_that_says_what_it_does_also_says_which_type_carries_it() {
        for row in &CATALOGUE {
            assert!(!row.rust.is_empty(), "{} has no Rust type", row.class);
            assert!(row.line > 0, "{} has no line", row.class);
            assert!(row.file.ends_with(".java"), "{} is filed under {}", row.class, row.file);
        }
    }

    #[test]
    fn the_secondary_effects_name_a_class_the_catalogue_holds() {
        for secondary in effects::SECONDARY.iter() {
            assert!(
                of_class(secondary.class).is_some(),
                "{} is a secondary effect of a message that does not exist",
                secondary.class
            );
        }
    }
}
