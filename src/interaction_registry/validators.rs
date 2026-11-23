//! Who validates an interaction: three maps keyed by inquiry, and which map each
//! kind of interaction consults.
//!
//! Java reference: `api/colony/interactionhandling/InteractionValidatorRegistry.java`
//! (120 lines: three static maps and their `put`s), the 54 registrations of
//! `apiimp/initializer/InteractionValidatorInitializer.java:52-376`, and the four
//! `loadValidator` overrides that decide which map a reloaded handler looks in —
//! `ServerCitizenInteraction.java:214-217` (standard),
//! `PosBasedInteraction.java:129-132` (pos), `RequestBasedInteraction.java:191-194`
//! (token), `QuestDialogueInteraction.java:268-272` (no lookup at all: `isValid` is
//! overridden).
//!
//! **This is the resolution half of the registry, and Java gives it no priority.**
//! Asked "who answers an interaction by entity, job, building and distance", the
//! source answers: *nothing here looks at any of that*. The entry registry
//! (`crate::colony_modules::interaction`) maps a **saved type name** to a class; this
//! one maps an **inquiry text** to a predicate, and the predicate is what reads the
//! job, the building and the distance. Priority is a field the creator sets, and the
//! order it produces is the client's sort (`CitizenDataView.java:378-379`, ported in
//! `crate::misc_api::book`) — no registry participates.
//!
//! **A duplicate key is not refused; it is replaced.** `registerStandardPredicate`
//! is `map.put(key, predicate)` (`:75`) and `put` returns the value it dropped,
//! which the caller ignores. The tree proves it: `FURNACE_USER_NO_FUEL` is
//! registered twice (`:54` and `:190`) and `BAKER_HAS_NO_FURNACES_MESSAGE` twice
//! (`:57` and `:221`) — 54 registrations, 52 distinct keys — and it is the second
//! predicate that answers. [`Registry::install`] returns the replaced value so the
//! caller can see what Java throws away.
//!
//! **A key with arguments never matches.** The key is a `Component` and the map is
//! a `HashMap<Component, …>`, so Java compares contents *and* arguments
//! (`Component.equals`). Every one of the 54 registrations is a bare
//! `Component.translatable(KEY)` — measured over the initializer — while the
//! lookups at `ServerCitizenInteraction.java:216` and `:46` pass the **inquiry**,
//! which may carry arguments. So an interaction whose inquiry has a `%s` in it
//! finds no validator, `loadValidator` installs `null`, and `isValid`
//! (`:104-107`) answers `false` at the next tick — the option silently disappears.
//! [`key`] reproduces the first half of that (a component with arguments has no
//! key) and the module doc of `crate::interaction_registry::dispatch` the second.

use std::collections::BTreeMap;

use crate::colony_modules::interaction::TypeKey;
use crate::network::common::Component;

/// Which of the three maps a key lives in (`InteractionValidatorRegistry.java:22-32`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: three maps in Java, one per predicate arity
pub enum Map {
    /// `map`, `Predicate<ICitizenData>` (`:22`) — the citizen alone.
    Standard,
    /// `posMap`, `BiPredicate<ICitizenData, BlockPos>` (`:27`) — the citizen and a
    /// position.
    Pos,
    /// `tokenMap`, `BiPredicate<ICitizenData, IToken<?>>` (`:32`) — the citizen and a
    /// request.
    Token,
}

impl Map {
    /// Every map, in the order the class declares them.
    pub const ALL: &'static [Map] = &[Map::Standard, Map::Pos, Map::Token];

    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "validator.standard",
            Self::Pos => "validator.pos",
            Self::Token => "validator.token",
        }
    }
}

/// The map a reloaded handler looks in — its class's `loadValidator` override.
///
/// | Kind | Map | Source |
/// | --- | --- | --- |
/// | `standard`, `simplenotification`, `recruitment` | [`Map::Standard`] | `ServerCitizenInteraction.java:214-217` |
/// | `pos` | [`Map::Pos`] | `PosBasedInteraction.java:129-132` |
/// | `request` | [`Map::Token`] | `RequestBasedInteraction.java:191-194` |
/// | `quest`, `questaction` | [`Map::Standard`] — and the answer is **unused** | `:208` reads it, `:268-272` overrides `isValid` |
pub fn map_for(kind: TypeKey) -> Map {
    match kind {
        TypeKey::Standard | TypeKey::SimpleNotification | TypeKey::Recruitment => Map::Standard,
        TypeKey::Pos => Map::Pos,
        TypeKey::Request => Map::Token,
        // A quest dialogue really does call `ServerCitizenInteraction.loadValidator`
        // through `super.deserializeNBT` (`:239`), so it consults the standard map —
        // with a `null` validator id, which finds nothing — and then ignores the
        // field entirely because its `isValid` never reads it.
        TypeKey::Quest | TypeKey::QuestAction => Map::Standard,
    }
}

/// The map key of a component, or `None` when Java could not match it either.
///
/// A `Component` is a key only as an argumentless translatable: the registrations are
/// all `Component.translatable(KEY)` with no argument, and `Component.equals`
/// compares the argument list, so a component carrying one is a different key.
pub fn key(component: &Component) -> Option<&str> {
    if component.translatable && component.arguments.is_empty() {
        Some(component.text.as_str())
    } else {
        None
    }
}

/// The three maps, one instance of each, as `InteractionValidatorRegistry` holds
/// them statically.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry<V> {
    standard: BTreeMap<String, V>,
    pos: BTreeMap<String, V>,
    token: BTreeMap<String, V>,
}

impl<V> Registry<V> {
    pub fn new() -> Registry<V> {
        Registry {
            standard: BTreeMap::new(),
            pos: BTreeMap::new(),
            token: BTreeMap::new(),
        }
    }

    fn at(&mut self, map: Map) -> &mut BTreeMap<String, V> {
        match map {
            Map::Standard => &mut self.standard,
            Map::Pos => &mut self.pos,
            Map::Token => &mut self.token,
        }
    }

    fn read(&self, map: Map) -> &BTreeMap<String, V> {
        match map {
            Map::Standard => &self.standard,
            Map::Pos => &self.pos,
            Map::Token => &self.token,
        }
    }

    /// `registerStandardPredicate` / `…PosBased…` / `…TokenBased…` (`:73-98`) — one
    /// `put`, and the value it replaced comes back.
    ///
    /// Java discards it (`:75`, `:85`, `:95`): registering the same key twice is
    /// silent and the second predicate wins. Returning it costs nothing and makes
    /// the two measured duplicates of the mod visible instead of invisible.
    pub fn install(&mut self, map: Map, key: &str, value: V) -> Option<V> {
        self.at(map).insert(key.to_owned(), value)
    }

    /// `map.get(key)` (`:40-43`, `:51-54`, `:62-65`) — `None` for a miss, which is
    /// the `null` `loadValidator` installs.
    pub fn get(&self, map: Map, key: &str) -> Option<&V> {
        self.read(map).get(key)
    }

    /// `hasValidator` (`:106-109`): **any** of the three maps.
    pub fn has(&self, key: &str) -> bool {
        Map::ALL.iter().any(|map| self.get(*map, key).is_some())
    }

    /// How many keys one map holds.
    pub fn len(&self, map: Map) -> usize {
        self.read(map).len()
    }

    /// How many keys the three maps hold together.
    pub fn total(&self) -> usize {
        self.standard.len() + self.pos.len() + self.token.len()
    }

    /// The predicate a reloaded handler of this kind would find for this id —
    /// `loadValidator` and the lookup at the constructor, in one call.
    pub fn resolve(&self, kind: TypeKey, id: &Component) -> Option<&V> {
        let key = key(id)?;
        self.get(map_for(kind), key)
    }
}

/// What a predicate reads. A registration is one row of this and a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the facts the 54 predicates read, measured over the initializer
pub enum Fact {
    /// The citizen's job (`getJob()`, or `isChild()`, `getSaturation()`).
    Job,
    /// The citizen's work building and its modules.
    WorkBuilding,
    /// The citizen's home building and its level.
    HomeBuilding,
    /// A building of the colony looked up by class or by position.
    ColonyBuilding,
    /// A distance between two positions (`BlockPosUtil.getDistance`).
    Distance,
    /// The citizen's own inventory.
    Inventory,
    /// The citizen's disease handler.
    Disease,
    /// The daily happiness modifiers.
    Happiness,
    /// The world: rain, block loaded, block state.
    World,
    /// The colony's raider manager.
    Raid,
    /// The request system, by token.
    Request,
    /// The citizen's entity being spawned.
    Entity,
}

impl Fact {
    pub fn name(self) -> &'static str {
        match self {
            Self::Job => "job",
            Self::WorkBuilding => "work-building",
            Self::HomeBuilding => "home-building",
            Self::ColonyBuilding => "colony-building",
            Self::Distance => "distance",
            Self::Inventory => "inventory",
            Self::Disease => "disease",
            Self::Happiness => "happiness",
            Self::World => "world",
            Self::Raid => "raid",
            Self::Request => "request",
            Self::Entity => "entity",
        }
    }
}

/// One `register…Predicate` call: the key it is filed under, which map, and what
/// its body reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    /// The full translation key, as `Component.translatable` would carry it.
    pub key: &'static str,
    pub map: Map,
    pub reads: &'static [Fact],
    /// `fichier.java:ligne` of the call.
    pub source: &'static str,
}

macro_rules! reg {
    ($key:expr, $map:ident, [$($fact:ident),*], $source:expr) => {
        Registration {
            key: $key,
            map: Map::$map,
            reads: &[$(Fact::$fact),*],
            source: $source,
        }
    };
}

/// The 54 registrations of the initializer, in its order, with the key each one is
/// filed under.
///
/// **Two keys appear twice** — [`DUPLICATES`] lists them — and the second
/// registration is the one that answers, because the map is a `put`.
pub const REGISTRATIONS: &[Registration] = &[
    reg!("com.minecolonies.coremod.furnaceuser.nofuel", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:54-56"),
    reg!("com.minecolonies.coremod.bakery.nofurnace", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:57-58"),
    reg!("com.minecolonies.coremod.ai.wrongfood", Standard, [Inventory, HomeBuilding, WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:59-63"),
    reg!("com.minecolonies.coremod.ai.betterfood", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:64-65"),
    reg!("com.minecolonies.coremod.ai.betterfood.children", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:66-67"),
    reg!("com.minecolonies.coremod.ai.norestaurant", Standard, [ColonyBuilding, Inventory, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:68-71"),
    reg!("com.minecolonies.coremod.ai.nohospital", Standard, [ColonyBuilding, Disease, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:72-74"),
    reg!("com.minecolonies.coremod.ai.waitingforcure", Standard, [Disease, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:75-76"),
    reg!("com.minecolonies.coremod.job.deliveryman.workerchestfull", Pos, [Job, ColonyBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:78-98"),
    reg!("com.minecolonies.coremod.job.deliveryman.nowarehouse", Standard, [Job, WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:99-106"),
    reg!("entity.farmer.nofreefields", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:108-109"),
    reg!("entity.miner.invalidmineshaft", Standard, [WorkBuilding, Job], "apiimp/initializer/InteractionValidatorInitializer.java:111-112"),
    reg!("entity.worker.inventoryfullchestfull", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:114-115"),
    reg!("com.minecolonies.coremod.request.toolow", Pos, [WorkBuilding, World], "apiimp/initializer/InteractionValidatorInitializer.java:116-133"),
    reg!("com.minecolonies.requestsystem.playerresolver.normal", Token, [Request], "apiimp/initializer/InteractionValidatorInitializer.java:134-143"),
    reg!("com.minecolonies.coremod.furnaceuser.noore", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:145-160"),
    reg!("entity.cavalry.nohorse", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:162-171"),
    reg!("com.minecolonies.coremod.healer.fullinv", Standard, [Disease, Inventory, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:173-176"),
    reg!("com.minecolonies.coremod.school.nocarpet", Standard, [WorkBuilding, Job, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:177-180"),
    reg!("entity.fisherman.messagewatertoofar", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:181-183"),
    reg!("entity.fisherman.messagesuboptimalpond", Pos, [Job, Distance], "apiimp/initializer/InteractionValidatorInitializer.java:184-189"),
    reg!("com.minecolonies.coremod.furnaceuser.nofuel", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:190-193"),
    reg!("com.minecolonies.coremod.furnaceuser.nofood", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:192-201"),
    reg!("com.minecolonies.coremod.netherminer.nofood", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:202-211"),
    reg!("com.minecolonies.coremod.sifter.nomesh", Standard, [WorkBuilding, Inventory], "apiimp/initializer/InteractionValidatorInitializer.java:212-220"),
    reg!("com.minecolonies.coremod.bakery.nofurnace", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:221-223"),
    reg!("entity.beekeeper.messagenohives", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:224-225"),
    reg!("entity.beekeeper.messagenobees", Standard, [WorkBuilding, Job], "apiimp/initializer/InteractionValidatorInitializer.java:226-228"),
    reg!("com.minecolonies.coremod.enchanter.nodrainingsset", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:229-231"),
    reg!("com.minecolonies.coremod.florist.noplantground", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:232-234"),
    reg!("com.minecolonies.coremod.florist.noflowers", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:235-237"),
    reg!("com.minecolonies.coremod.florist.nocompost", Standard, [WorkBuilding, Inventory, World], "apiimp/initializer/InteractionValidatorInitializer.java:238-249"),
    reg!("entity.miner.messagerequiresbetterhut", Standard, [WorkBuilding, Job, World], "apiimp/initializer/InteractionValidatorInitializer.java:250-261"),
    reg!("com.minecolonies.coremod.worker.ai.exception", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:262-263"),
    reg!("com.minecolonies.coremod.entity.citizen.demands.homelessness", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:265-267"),
    reg!("com.minecolonies.coremod.entity.citizen.no.homelessness", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:268-271"),
    reg!("com.minecolonies.coremod.entity.citizen.demands.unemployment", Standard, [Job, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:272-273"),
    reg!("com.minecolonies.coremod.entity.citizen.no.unemployment", Standard, [Job, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:274-277"),
    reg!("com.minecolonies.coremod.entity.citizen.demands.idleatjob", Standard, [Job, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:278-279"),
    reg!("com.minecolonies.coremod.entity.citizen.no.idleatjob", Standard, [Job, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:280-283"),
    reg!("com.minecolonies.coremod.entity.citizen.no.slepttonight", Standard, [Job, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:284-286"),
    reg!("com.minecolonies.coremod.entity.citizen.no.foodquality.urgent", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:287-300"),
    reg!("com.minecolonies.coremod.entity.citizen.no.fooddiversity.urgent", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:301-314"),
    reg!("com.minecolonies.coremod.entity.citizen.no.foodquality", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:315-329"),
    reg!("com.minecolonies.coremod.entity.citizen.no.fooddiversity", Standard, [HomeBuilding, Happiness], "apiimp/initializer/InteractionValidatorInitializer.java:330-344"),
    reg!("com.minecolonies.coremod.beekeeper.noflowers", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:345-348"),
    reg!("com.minecolonies.coremod.entity.citizen.raining", Standard, [World, Raid, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:349-353"),
    reg!("com.minecolonies.coremod.entity.citizen.raid", Standard, [Raid, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:354-356"),
    reg!("com.minecolonies.coremod.entity.citizen.sleeping", Standard, [Entity], "apiimp/initializer/InteractionValidatorInitializer.java:357-359"),
    reg!("com.minecolonies.coremod.entity.citizen.mourning", Standard, [Raid, Entity], "apiimp/initializer/InteractionValidatorInitializer.java:360-363"),
    reg!("com.minecolonies.coremod.gui.chat.noguardnearwork", Standard, [WorkBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:364-366"),
    reg!("com.minecolonies.coremod.gui.chat.noguardnearhome", Standard, [HomeBuilding], "apiimp/initializer/InteractionValidatorInitializer.java:367-369"),
    reg!("com.minecolonies.coremod.quarrier.noquarry", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:370-372"),
    reg!("com.minecolonies.coremod.quarrier.finishedquarry", Standard, [Job], "apiimp/initializer/InteractionValidatorInitializer.java:373-375"),
];

/// The keys registered more than once, with the two lines of each: the first is
/// dropped by the second (`:75`), which is why the mod's own table cannot be read
/// as "the list of rules that apply".
pub const DUPLICATES: &[(&str, &[&str])] = &[
    (
        "com.minecolonies.coremod.furnaceuser.nofuel",
        &["apiimp/initializer/InteractionValidatorInitializer.java:54-56", "apiimp/initializer/InteractionValidatorInitializer.java:190-193"],
    ),
    (
        "com.minecolonies.coremod.bakery.nofurnace",
        &["apiimp/initializer/InteractionValidatorInitializer.java:57-58", "apiimp/initializer/InteractionValidatorInitializer.java:221-223"],
    ),
];

/// `EntityAIWorkFisherman.SUBOPTIMAL_POND_COMPLAINT_DISTANCE`
/// (`core/entity/ai/workers/production/agriculture/EntityAIWorkFisherman.java:80`).
pub const SUBOPTIMAL_POND_COMPLAINT_DISTANCE: i32 = 12;

/// The six predicates this module ports whole, each on the facts its body reads.
///
/// The other 48 are classified in [`REGISTRATIONS`] and not ported: their bodies
/// reach into a job class, a building module or the request system, which are
/// other modules' business — `MANQUANT.md` §2 says which and why.
///
/// **Every one of them answers "the complaint is still true", not "the interaction
/// is valid"**: `isValid` (`ServerCitizenInteraction.java:104-107`) is exactly the
/// predicate's answer, so `true` keeps the option.

/// `:181-183` — a fisherman whose pond list is empty.
pub fn water_too_far(is_fisherman: bool, ponds: usize) -> bool {
    is_fisherman && ponds == 0
}

/// `:184-189` with `:80`'s distance — a fisherman and a pond within twelve blocks.
pub fn suboptimal_pond(is_fisherman: bool, distance: i32) -> bool {
    is_fisherman && distance <= SUBOPTIMAL_POND_COMPLAINT_DISTANCE
}

/// `:224-225` — a beekeeper's hut with no hive.
pub fn no_hives(is_beekeeper: bool, hives: usize) -> bool {
    is_beekeeper && hives == 0
}

/// `:162-171` — a cavalry guard without its mount.
pub fn cavalry_without_mount(is_cavalry: bool, missing_mount: bool) -> bool {
    is_cavalry && missing_mount
}

/// `:364-366` and `:367-369` — a work or home building with no guard hut near.
/// `building` is `None` for a citizen without that building, and Java answers
/// `false` there, not `true`.
pub fn guard_hut_far(building: Option<bool>) -> bool {
    matches!(building, Some(false))
}

/// `:134-143` — the request chain still needs a player.
pub fn request_needs_player(needs_player: bool) -> bool {
    needs_player
}

#[cfg(test)]
mod tests {
    use super::*;

    const INIT: &str = "apiimp/initializer/InteractionValidatorInitializer.java";

    fn inquiry(key: &str) -> Component {
        Component::translatable(key)
    }

    #[test]
    fn the_initializer_registers_54_predicates_and_two_keys_twice() {
        assert_eq!(REGISTRATIONS.len(), 54);
        let mut keys: Vec<&str> = REGISTRATIONS.iter().map(|row| row.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 52, "54 registrations, 52 distinct keys");
        // And the two collisions are the ones DUPLICATES names, with both lines each.
        assert_eq!(DUPLICATES.len(), 2);
        for (key, lines) in DUPLICATES {
            assert_eq!(lines.len(), 2, "{key}");
            let sources: Vec<&str> = REGISTRATIONS
                .iter()
                .filter(|row| row.key == *key)
                .map(|row| row.source)
                .collect();
            assert_eq!(sources.len(), 2, "{key} is registered twice");
            assert_eq!(&sources[..], &lines[..], "{key}");
        }
    }

    #[test]
    fn the_three_maps_hold_fifty_fifty_three_and_one() {
        let count = |map: Map| REGISTRATIONS.iter().filter(|row| row.map == map).count();
        assert_eq!(count(Map::Standard), 50);
        assert_eq!(count(Map::Pos), 3);
        assert_eq!(count(Map::Token), 1);
        assert_eq!(count(Map::Standard) + count(Map::Pos) + count(Map::Token), 54);
        // The one token predicate is the request resolver, and the three pos ones are
        // the deliveryman chest, the tool level and the pond.
        let pos: Vec<&str> = REGISTRATIONS.iter().filter(|r| r.map == Map::Pos).map(|r| r.key).collect();
        assert_eq!(
            pos,
            vec![
                "com.minecolonies.coremod.job.deliveryman.workerchestfull",
                "com.minecolonies.coremod.request.toolow",
                "entity.fisherman.messagesuboptimalpond",
            ]
        );
    }

    #[test]
    fn every_row_names_a_line_and_at_least_one_fact() {
        for row in REGISTRATIONS {
            assert!(row.source.starts_with(INIT), "{}", row.key);
            assert!(row.source.len() > INIT.len(), "{} has a line", row.key);
            assert!(!row.reads.is_empty(), "{} reads something", row.key);
            for fact in row.reads {
                assert!(!fact.name().is_empty());
            }
            // Every key is a translation key, not prose: the mod's own prefixes.
            assert!(
                row.key.starts_with("com.minecolonies.") || row.key.starts_with("entity."),
                "{} is not a translation key",
                row.key
            );
        }
        // The nine facts of the enum are all used by at least one row.
        for fact in [
            Fact::Job,
            Fact::WorkBuilding,
            Fact::HomeBuilding,
            Fact::ColonyBuilding,
            Fact::Distance,
            Fact::Inventory,
            Fact::Disease,
            Fact::Happiness,
            Fact::World,
            Fact::Raid,
            Fact::Request,
            Fact::Entity,
        ] {
            assert!(
                REGISTRATIONS.iter().any(|row| row.reads.contains(&fact)),
                "{:?} is unused",
                fact
            );
        }
    }

    #[test]
    fn a_second_registration_replaces_the_first_instead_of_being_refused() {
        // `:75` is `map.put`, so this is what the mod does twice by accident.
        let mut registry: Registry<bool> = Registry::new();
        assert_eq!(registry.install(Map::Standard, "k", true), None);
        assert_eq!(registry.install(Map::Standard, "k", false), Some(true));
        assert_eq!(registry.get(Map::Standard, "k"), Some(&false));
        assert_eq!(registry.len(Map::Standard), 1);
        assert_eq!(registry.total(), 1);
        // The two real duplicates, installed in the mod's order: the second body wins.
        let mut mod_table: Registry<&str> = Registry::new();
        for row in REGISTRATIONS {
            let _ = mod_table.install(row.map, row.key, row.source);
        }
        assert_eq!(mod_table.total(), 52);
        assert_eq!(
            mod_table.get(Map::Standard, "com.minecolonies.coremod.furnaceuser.nofuel"),
            Some(&"apiimp/initializer/InteractionValidatorInitializer.java:190-193")
        );
        assert_eq!(
            mod_table.get(Map::Standard, "com.minecolonies.coremod.bakery.nofurnace"),
            Some(&"apiimp/initializer/InteractionValidatorInitializer.java:221-223")
        );
    }

    #[test]
    fn a_key_with_arguments_matches_nothing() {
        // `Component.equals` compares the arguments, and all 54 keys are bare.
        assert_eq!(key(&inquiry("com.minecolonies.coremod.ai.wrongfood")), Some("com.minecolonies.coremod.ai.wrongfood"));
        let with_argument = inquiry("com.minecolonies.coremod.ai.wrongfood").with_argument("bread");
        assert_eq!(key(&with_argument), None);
        let literal = Component::literal("com.minecolonies.coremod.ai.wrongfood");
        assert_eq!(key(&literal), None);

        let mut registry: Registry<bool> = Registry::new();
        registry.install(Map::Standard, "com.minecolonies.coremod.ai.wrongfood", true);
        assert_eq!(registry.resolve(TypeKey::Standard, &inquiry("com.minecolonies.coremod.ai.wrongfood")), Some(&true));
        // The same inquiry with an argument is a different `Component` in Java, and the
        // lookup misses — which is how a reloaded option loses its validator.
        assert_eq!(registry.resolve(TypeKey::Standard, &with_argument), None);
        assert_eq!(registry.resolve(TypeKey::Standard, &literal), None);
        assert!(registry.has("com.minecolonies.coremod.ai.wrongfood"));
    }

    #[test]
    fn has_validator_is_the_union_of_the_three_maps() {
        // `:106-109`. The caller is the happiness handler (`CitizenHappinessHandler.java:124`,
        // `:128`), which only asks whether a complaint *can* be raised — it never runs
        // the predicate.
        let mut registry: Registry<bool> = Registry::new();
        registry.install(Map::Pos, "p", true);
        registry.install(Map::Token, "t", true);
        assert!(registry.has("p"));
        assert!(registry.has("t"));
        assert!(!registry.has("s"));
        assert_eq!(registry.get(Map::Standard, "p"), None, "the maps stay separate");
        assert_eq!(registry.len(Map::Token), 1);
    }

    #[test]
    fn each_kind_consults_the_map_its_class_overrides() {
        assert_eq!(map_for(TypeKey::Standard), Map::Standard);
        assert_eq!(map_for(TypeKey::SimpleNotification), Map::Standard);
        assert_eq!(map_for(TypeKey::Recruitment), Map::Standard);
        assert_eq!(map_for(TypeKey::Pos), Map::Pos);
        assert_eq!(map_for(TypeKey::Request), Map::Token);
        // A quest loads through the standard map and ignores what it finds.
        assert_eq!(map_for(TypeKey::Quest), Map::Standard);
        assert_eq!(map_for(TypeKey::QuestAction), Map::Standard);

        // The consequence: a pos key filed under Pos is invisible to a standard
        // interaction built with the same id, and vice versa.
        let mut registry: Registry<bool> = Registry::new();
        registry.install(Map::Pos, "entity.fisherman.messagesuboptimalpond", true);
        let id = inquiry("entity.fisherman.messagesuboptimalpond");
        assert_eq!(registry.resolve(TypeKey::Pos, &id), Some(&true));
        assert_eq!(registry.resolve(TypeKey::Standard, &id), None);
    }

    #[test]
    fn the_port_predicts_water_too_far_and_no_hives() {
        assert!(water_too_far(true, 0));
        assert!(!water_too_far(true, 1));
        assert!(!water_too_far(false, 0), "a non-fisherman has no pond complaint");
        assert!(no_hives(true, 0));
        assert!(!no_hives(true, 2));
        assert!(!no_hives(false, 0));
    }

    #[test]
    fn the_pond_distance_is_twelve_inclusive() {
        assert_eq!(SUBOPTIMAL_POND_COMPLAINT_DISTANCE, 12);
        assert!(suboptimal_pond(true, 12), "`<=` at `:187`");
        assert!(!suboptimal_pond(true, 13));
        assert!(!suboptimal_pond(false, 1));
    }

    #[test]
    fn a_guard_hut_complaint_needs_a_building_to_look_from() {
        assert!(guard_hut_far(Some(false)));
        assert!(!guard_hut_far(Some(true)));
        // `citizen.getWorkBuilding() != null && …` (`:364`): no building, no complaint.
        assert!(!guard_hut_far(None));
        assert!(cavalry_without_mount(true, true));
        assert!(!cavalry_without_mount(true, false));
        assert!(!cavalry_without_mount(false, true));
        assert!(request_needs_player(true));
        assert!(!request_needs_player(false));
    }
}
