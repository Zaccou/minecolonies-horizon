//! Les 209 membres des dix-sept interfaces, un par ligne, à leur ligne Java.
//!
//! Source unique : `minecolonies-src/src/main/java/com/minecolonies/api/colony/
//! managers/interfaces/*.java` — **17 fichiers, 1 909 lignes**, relevé le
//! 23/11/2026. Chaque ligne de ce fichier porte `(interface, ligne, nom, rendu)` ;
//! le nom est celui du Java, la ligne est celle de la **déclaration** (le
//! `javadoc` est au-dessus), et le rendu est le type écrit dans la signature.
//!
//! **Pourquoi une table et pas des objets.** Une interface Java est un contrat
//! que seuls les appelants lisent : personne d'autre ne l'implémente ici. Écrire
//! un `trait` par interface rendrait 209 signatures que rien n'appelle, et
//! qu'aucune règle ne pourrait contredire ; une table, elle, se **compte** — d'où
//! les tests de `api`, qui vérifient que ce fichier dit bien ce que le Java dit.
//!
//! **Les trois sortes de membres, et pourquoi la distinction est gardée.**
//! `191` abstraits, `17` `default`, `1` `static`. Les `default` sont ceux dont le
//! corps existe dans l'interface : dix portent une règle (les quatre
//! `getBestBuilding`, le `getBuilding` typé, `getRandomBuilding`,
//! `getFirstBuildingMatching`, `hasBuilding`, `getOffsetTicks`) et **sept ne font
//! que déléguer** (`crate::manager_views::delegation`). Les confondre ferait
//! croire que `getOffsetTicks` est un simple renvoi, ou que `isTravelling(donnée)`
//! porte quelque chose.
//!
//! Le `static` est `IStatisticsManager.aggregateStats` (`:105-120`) — la seule
//! règle de l'ensemble des dix-sept qui ne passe par aucune instance.

use super::api::Iface;
use super::api::Iface::*;

/// Le type de retour d'un membre, tel que Java l'écrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: les cinq primitives utiles ici, plus tout le reste en `Object`
pub enum Returns {
    /// `void`.
    Void,
    /// `boolean`.
    Bool,
    /// `int`.
    Int,
    /// `float` — un seul membre : `IAnimalDataView.getCombatCooldown` (`:38`).
    Float,
    /// `double` — un seul membre : `ICitizenManager.maxCitizensFromResearch` (`:102`).
    Double,
    /// Tout objet, générique compris, écrit comme Java l'écrit.
    Object(&'static str),
}

impl Returns {
    /// La même chose, en Java.
    pub fn java(self) -> &'static str {
        match self {
            Returns::Void => "void",
            Returns::Bool => "boolean",
            Returns::Int => "int",
            Returns::Float => "float",
            Returns::Double => "double",
            Returns::Object(name) => name,
        }
    }

    /// Ce que rend une méthode qui ne rend rien.
    pub fn is_void(self) -> bool {
        self == Returns::Void
    }
}

/// D'où vient le corps du membre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: trois formes de déclaration, il n'y en a pas d'autre en Java
pub enum Kind {
    /// Pas de corps : le contrat seul.
    Abstract,
    /// `default` : un corps dans l'interface.
    Default,
    /// `static` : un corps, sans instance.
    Static,
}

impl Kind {
    /// Le mot Java, ou `""` pour un abstrait.
    pub fn java(self) -> &'static str {
        match self {
            Kind::Abstract => "",
            Kind::Default => "default",
            Kind::Static => "static",
        }
    }
}

/// Un membre d'une interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: ce port's own value, not a `mod_api` type
pub struct Method {
    pub of: Iface,
    /// La ligne de la déclaration dans le fichier Java de `of`.
    pub line: u32,
    pub name: &'static str,
    pub returns: Returns,
    pub kind: Kind,
}

impl Method {
    /// `IAnimalManager.java:41` — la citation que demande une règle portée.
    pub fn cite(&self) -> String {
        format!("{}:{}", self.of.java_file(), self.line)
    }
}

const fn m(of: Iface, line: u32, name: &'static str, returns: Returns) -> Method {
    Method {
        of,
        line,
        name,
        returns,
        kind: Kind::Abstract,
    }
}

const fn d(of: Iface, line: u32, name: &'static str, returns: Returns) -> Method {
    Method {
        of,
        line,
        name,
        returns,
        kind: Kind::Default,
    }
}

const fn s(of: Iface, line: u32, name: &'static str, returns: Returns) -> Method {
    Method {
        of,
        line,
        name,
        returns,
        kind: Kind::Static,
    }
}

use Returns::{Bool, Double, Float, Int, Object, Void};

/// Combien de membres les dix-sept fichiers déclarent, relevé à la main.
/// [`METHODS`] doit en compter autant : un test le vérifie, ligne par ligne.
pub const METHOD_COUNT: usize = 209;

/// Les 209 membres, interface par interface, dans l'ordre des fichiers.
pub static METHODS: &[Method] = &[
    // IAnimalDataView.java (40 lignes) — 4 membres.
    m(AnimalData, 16, "deserialize", Void),
    m(AnimalData, 23, "getId", Int),
    m(AnimalData, 31, "getHomeBuilding", Object("BlockPos")),
    m(AnimalData, 38, "getCombatCooldown", Float),
    // IAnimalManager.java (105 lignes) — 13 membres.
    m(AnimalManager, 26, "getCurrentAnimalCount", Int),
    m(AnimalManager, 33, "registerAnimal", Void),
    m(AnimalManager, 41, "getAnimal", Object("IAnimalData")),
    m(AnimalManager, 46, "getAnimals", Object("List<IAnimalData>")),
    m(AnimalManager, 52, "getAnimalsOfClassByHome", Object("List<IAnimalData>")),
    m(AnimalManager, 59, "createAndRegisterAnimalData", Object("IAnimalData")),
    m(AnimalManager, 66, "read", Void),
    m(AnimalManager, 73, "write", Void),
    m(AnimalManager, 80, "onColonyTick", Void),
    m(AnimalManager, 87, "tickAnimalData", Bool),
    m(AnimalManager, 92, "markDirty", Void),
    m(AnimalManager, 97, "clearDirty", Void),
    m(AnimalManager, 105, "sendPackets", Void),
    // ICitizenManager.java (185 lignes) — 25 membres, dont 2 `default`.
    m(CitizenManager, 22, "spawnOrCreateCitizen", Void),
    d(CitizenManager, 31, "spawnOrCreateCitizen", Object("ICitizenData")),
    d(CitizenManager, 44, "spawnOrCreateCitizen", Object("ICitizenData")),
    m(CitizenManager, 55, "getJoblessCitizen", Object("ICitizenData")),
    m(CitizenManager, 60, "calculateMaxCitizens", Void),
    m(CitizenManager, 63, "createAndRegisterCivilianData", Object("ICitizenData")),
    m(CitizenManager, 74, "resurrectCivilianData", Object("ICitizenData")),
    m(CitizenManager, 81, "getCitizens", Object("List<ICitizenData>")),
    m(CitizenManager, 88, "getMaxCitizens", Int),
    m(CitizenManager, 95, "getPotentialMaxCitizens", Int),
    m(CitizenManager, 102, "maxCitizensFromResearch", Double),
    m(CitizenManager, 109, "getCurrentCitizenCount", Int),
    m(CitizenManager, 116, "setMaxCitizens", Void),
    m(CitizenManager, 123, "setPotentialMaxCitizens", Void),
    m(CitizenManager, 128, "checkCitizensForHappiness", Void),
    m(CitizenManager, 133, "tickCitizenData", Bool),
    m(CitizenManager, 140, "updateCitizenMourn", Void),
    m(CitizenManager, 147, "updateCitizenSleep", Void),
    m(CitizenManager, 154, "getRandomCitizen", Object("ICitizenData")),
    m(CitizenManager, 161, "injectModifier", Void),
    m(CitizenManager, 166, "onCitizenSleep", Void),
    m(CitizenManager, 169, "getCivilian", Object("ICitizenData")),
    m(CitizenManager, 174, "onWakeUp", Void),
    m(CitizenManager, 179, "afterBuildingLoad", Void),
    m(CitizenManager, 184, "onFlagChange", Void),
    // IColonyPackageManager.java (98 lignes) — 14 membres.
    m(ColonyPackage, 18, "getLastContactInHours", Int),
    m(ColonyPackage, 25, "setLastContactInHours", Void),
    m(ColonyPackage, 32, "getCloseSubscribers", Object("Set<ServerPlayer>")),
    m(ColonyPackage, 37, "updateSubscribers", Void),
    m(ColonyPackage, 42, "updateAwayTime", Void),
    m(ColonyPackage, 47, "sendColonyViewPackets", Void),
    m(ColonyPackage, 52, "sendPermissionsPackets", Void),
    m(ColonyPackage, 57, "sendWorkOrderPackets", Void),
    m(ColonyPackage, 62, "setDirty", Void),
    m(ColonyPackage, 69, "addCloseSubscriber", Void),
    m(ColonyPackage, 76, "addImportantColonyPlayer", Void),
    m(ColonyPackage, 83, "removeImportantColonyPlayer", Void),
    m(ColonyPackage, 90, "removeCloseSubscriber", Void),
    m(ColonyPackage, 97, "getImportantColonyPlayers", Object("Set<ServerPlayer>")),
    // ICommonRegisteredStructureManager.java (248 lignes) — 15 membres, dont 9 `default`.
    m(CommonStructures, 33, "getTownHall", Object("T")),
    m(CommonStructures, 40, "hasWarehouse", Bool),
    d(CommonStructures, 48, "getBuilding", Object("B")),
    m(CommonStructures, 59, "getBuildings", Object("Map<BlockPos, B>")),
    m(CommonStructures, 66, "hasTownHall", Bool),
    d(CommonStructures, 75, "getBuilding", Object("BB")),
    d(CommonStructures, 95, "getBestBuilding", Object("BlockPos")),
    d(CommonStructures, 108, "getBestBuilding", Object("BlockPos")),
    d(CommonStructures, 120, "getBestBuilding", Object("BlockPos")),
    d(CommonStructures, 133, "getBestBuilding", Object("BlockPos")),
    d(CommonStructures, 161, "getRandomBuilding", Object("BlockPos")),
    d(CommonStructures, 188, "getFirstBuildingMatching", Object("B")),
    d(CommonStructures, 207, "hasBuilding", Bool),
    m(CommonStructures, 241, "getBuildingExtensions", Object("List<IBuildingExtension>")),
    m(CommonStructures, 247, "getColony", Object("IColony")),
    // IEntityManager.java (116 lignes) — 13 membres.
    m(EntityManager, 26, "registerCivilian", Void),
    m(EntityManager, 33, "unregisterCivilian", Void),
    m(EntityManager, 40, "read", Void),
    m(EntityManager, 47, "write", Void),
    m(EntityManager, 55, "sendPackets", Void),
    m(EntityManager, 65, "getCivilianDataMap", Object("Map<Integer, ICivilianData>")),
    m(EntityManager, 73, "getCivilian", Object("T")),
    m(EntityManager, 84, "spawnOrCreateCivilian", Object("T")),
    m(EntityManager, 91, "createAndRegisterCivilianData", Object("ICivilianData")),
    m(EntityManager, 98, "removeCivilian", Void),
    m(EntityManager, 103, "markDirty", Void),
    m(EntityManager, 108, "clearDirty", Void),
    m(EntityManager, 115, "onColonyTick", Void),
    // IEventDescriptionManager.java (33 lignes) — 3 membres.
    m(EventDescription, 21, "addEventDescription", Void),
    m(EventDescription, 26, "computeNews", Void),
    m(EventDescription, 32, "serialize", Void),
    // IEventManager.java (112 lignes) — 13 membres.
    m(EventManager, 23, "addEvent", Void),
    m(EventManager, 30, "getAndTakeNextEventID", Int),
    m(EventManager, 38, "registerEntity", Void),
    m(EventManager, 46, "unregisterEntity", Void),
    m(EventManager, 54, "onEntityDeath", Void),
    m(EventManager, 59, "onNightFall", Void),
    m(EventManager, 67, "onTileEntityBreak", Void),
    m(EventManager, 75, "onColonyTick", Void),
    m(EventManager, 83, "getEventByID", Object("IColonyEvent")),
    m(EventManager, 90, "getEvents", Object("Map<Integer, IColonyEvent>")),
    m(EventManager, 97, "readFromNBT", Void),
    m(EventManager, 104, "writeToNBT", Void),
    m(EventManager, 111, "getStructureManager", Object("IEventStructureManager")),
    // IEventStructureManager.java (43 lignes) — 4 membres.
    m(EventStructure, 21, "spawnTemporaryStructure", Bool),
    m(EventStructure, 28, "loadBackupForEvent", Void),
    m(EventStructure, 35, "readFromNBT", Void),
    m(EventStructure, 42, "writeToNBT", Void),
    // IGraveManager.java (94 lignes) — 10 membres.
    m(GraveManager, 22, "read", Void),
    m(GraveManager, 29, "write", Void),
    m(GraveManager, 36, "onColonyTick", Void),
    m(GraveManager, 44, "reserveGrave", Bool),
    m(GraveManager, 51, "unReserveGrave", Void),
    m(GraveManager, 58, "reserveNextFreeGrave", Object("BlockPos")),
    m(GraveManager, 70, "createCitizenGrave", Object("BlockPos")),
    m(GraveManager, 78, "getGraves", Object("Map<BlockPos, Boolean>")),
    m(GraveManager, 86, "addNewGrave", Bool),
    m(GraveManager, 93, "removeGrave", Void),
    // IManagedAnimal.java (69 lignes) — 11 membres, dont 1 `default`.
    m(ManagedAnimal, 16, "getEntity", Object("T")),
    m(ManagedAnimal, 21, "getColonyIdAccessor", Object("EntityDataAccessor<Integer>")),
    m(ManagedAnimal, 26, "getAnimalIdAccessor", Object("EntityDataAccessor<Integer>")),
    m(ManagedAnimal, 31, "getManagedAnimalId", Int),
    m(ManagedAnimal, 36, "setManagedAnimalId", Void),
    m(ManagedAnimal, 41, "getColonyId", Int),
    m(ManagedAnimal, 46, "setColonyId", Void),
    m(ManagedAnimal, 51, "getAnimalData", Object("IAnimalData")),
    m(ManagedAnimal, 56, "getAnimalDataView", Object("IAnimalDataView")),
    m(ManagedAnimal, 61, "setAnimalData", Void),
    d(ManagedAnimal, 66, "getOffsetTicks", Int),
    // IRaiderManager.java (208 lignes) — 25 membres.
    m(RaiderManager, 32, "canHaveRaiderEvents", Bool),
    m(RaiderManager, 39, "willRaidTonight", Bool),
    m(RaiderManager, 46, "setCanHaveRaiderEvents", Void),
    m(RaiderManager, 53, "setRaidNextNight", Void),
    m(RaiderManager, 60, "areSpiesEnabled", Bool),
    m(RaiderManager, 67, "setSpiesEnabled", Void),
    m(RaiderManager, 74, "raiderEvent", Object("RaidSpawnResult")),
    m(RaiderManager, 81, "calculateSpawnLocation", Object("BlockPos")),
    m(RaiderManager, 88, "getLastSpawnPoints", Object("List<BlockPos>")),
    m(RaiderManager, 96, "calculateRaiderAmount", Int),
    m(RaiderManager, 103, "isRaided", Bool),
    m(RaiderManager, 108, "onNightFall", Void),
    m(RaiderManager, 115, "getNightsSinceLastRaid", Int),
    m(RaiderManager, 122, "setNightsSinceLastRaid", Void),
    m(RaiderManager, 129, "canRaid", Bool),
    m(RaiderManager, 136, "getColonyRaidLevel", Int),
    m(RaiderManager, 143, "getRandomBuilding", Object("BlockPos")),
    m(RaiderManager, 150, "getRaidDifficultyModifier", Double),
    m(RaiderManager, 156, "onLostCitizen", Void),
    m(RaiderManager, 162, "write", Void),
    m(RaiderManager, 168, "read", Void),
    m(RaiderManager, 175, "getLostCitizen", Int),
    m(RaiderManager, 182, "onRaiderDeath", Void),
    m(RaiderManager, 184, "onRaidEventFinished", Void),
    m(RaiderManager, 189, "setPassThroughRaid", Void),
    // IRegisteredStructureManager.java (286 lignes) — 35 membres, aucun `default`.
    m(RegisteredStructures, 38, "read", Void),
    m(RegisteredStructures, 45, "write", Void),
    m(RegisteredStructures, 50, "clearDirty", Void),
    m(RegisteredStructures, 58, "sendPackets", Void),
    m(RegisteredStructures, 65, "onColonyTick", Void),
    m(RegisteredStructures, 72, "cleanUpBuildings", Void),
    m(RegisteredStructures, 79, "getLeisureSites", Object("List<BlockPos>")),
    m(RegisteredStructures, 86, "addLeisureSite", Void),
    m(RegisteredStructures, 93, "removeLeisureSite", Void),
    m(RegisteredStructures, 102, "getClosestWarehouseInColony", Object("IWareHouse")),
    m(RegisteredStructures, 109, "getMysticalSiteMaxBuildingLevel", Int),
    m(RegisteredStructures, 116, "hasMysticalSite", Bool),
    m(RegisteredStructures, 124, "removeBuilding", Void),
    m(RegisteredStructures, 129, "markBuildingsDirty", Void),
    m(RegisteredStructures, 134, "markBuildingExtensionsDirty", Void),
    m(RegisteredStructures, 144, "addNewBuilding", Object("IBuilding")),
    m(RegisteredStructures, 152, "hasGuardBuildingNear", Bool),
    m(RegisteredStructures, 160, "guardBuildingChangedAt", Void),
    m(RegisteredStructures, 167, "setTownHall", Void),
    m(RegisteredStructures, 174, "removeWareHouse", Void),
    m(RegisteredStructures, 181, "getWareHouses", Object("List<IWareHouse>")),
    m(RegisteredStructures, 188, "removeMysticalSite", Void),
    m(RegisteredStructures, 195, "getMysticalSites", Object("List<IMysticalSite>")),
    m(RegisteredStructures, 205, "canPlaceAt", Bool),
    m(RegisteredStructures, 213, "keepChunkColonyLoaded", Bool),
    m(RegisteredStructures, 220, "getHouseWithSpareBed", Object("IBuilding")),
    m(RegisteredStructures, 228, "onBuildingUpgradeComplete", Void),
    m(RegisteredStructures, 235, "getRandomLeisureSite", Object("BlockPos")),
    m(RegisteredStructures, 243, "getMatchingBuildingExtension", Object("Optional<IBuildingExtension>")),
    m(RegisteredStructures, 252, "addBuildingExtension", Bool),
    m(RegisteredStructures, 259, "removeBuildingExtension", Void),
    m(RegisteredStructures, 266, "getMatchingBuildingExtension", Object("IBuildingExtension")),
    m(RegisteredStructures, 273, "addBuildingExtensionIfMissing", Void),
    m(RegisteredStructures, 279, "clearPendingPrestigeCalc", Void),
    m(RegisteredStructures, 285, "getColonyPrestige", Int),
    // IReproductionManager.java (16 lignes) — 1 membre.
    m(Reproduction, 15, "onColonyTick", Void),
    // IStatisticsManager.java (121 lignes) — 12 membres, dont 1 `static`.
    m(Statistics, 24, "increment", Void),
    m(Statistics, 33, "incrementBy", Void),
    m(Statistics, 40, "getStatTotal", Int),
    m(Statistics, 49, "getStatsInPeriod", Int),
    m(Statistics, 57, "serialize", Void),
    m(Statistics, 63, "deserialize", Void),
    m(Statistics, 70, "readFromNBT", Void),
    m(Statistics, 77, "writeToNBT", Void),
    m(Statistics, 84, "getStatTypes", Object("Set<String>")),
    m(Statistics, 91, "getStatEntries", Object("Set<Map.Entry<String, Int2IntLinkedOpenHashMap>>")),
    m(Statistics, 97, "clear", Void),
    s(Statistics, 105, "aggregateStats", Void),
    // ITravellingManager.java (117 lignes) — 10 membres, dont 5 `default`.
    d(Travelling, 20, "isTravelling", Bool),
    d(Travelling, 31, "isTravelling", Bool),
    m(Travelling, 42, "isTravelling", Bool),
    d(Travelling, 50, "getTravellingTargetFor", Object("Optional<BlockPos>")),
    m(Travelling, 61, "getTravellingTargetFor", Object("Optional<BlockPos>")),
    d(Travelling, 73, "startTravellingTo", Void),
    m(Travelling, 88, "startTravellingTo", Void),
    d(Travelling, 98, "finishTravellingFor", Void),
    m(Travelling, 111, "finishTravellingFor", Void),
    m(Travelling, 116, "recallAllTravellingCitizens", Void),
    // IVisitorManager.java (18 lignes) — 1 membre.
    m(Visitor, 17, "getVisitor", Object("T")),
];

/// Les membres d'une interface, dans l'ordre de déclaration.
pub fn declares(of: Iface) -> impl Iterator<Item = &'static Method> {
    METHODS.iter().filter(move |method| method.of == of)
}

/// Le membre déclaré à cette ligne, s'il y en a un.
pub fn at(of: Iface, line: u32) -> Option<&'static Method> {
    METHODS
        .iter()
        .find(|method| method.of == of && method.line == line)
}

/// Le **premier** membre de ce nom — une surcharge est un autre membre, pas un
/// autre nom : `getBestBuilding` en a quatre, `spawnOrCreateCitizen` trois.
pub fn find(of: Iface, name: &str) -> Option<&'static Method> {
    METHODS
        .iter()
        .find(|method| method.of == of && method.name == name)
}

/// Combien de surcharges portent ce nom.
pub fn overloads(of: Iface, name: &str) -> usize {
    declares(of).filter(|method| method.name == name).count()
}

/// Combien de membres les dix-sept déclarent, au total.
pub fn count() -> usize {
    METHODS.len()
}
