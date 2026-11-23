//! The object, the proxy that hands it out, and every refusal, named.
//!
//! Java reference: `apiimp/CommonMinecoloniesAPIImpl.java:52-399` (the object),
//! `apiimp/ClientMinecoloniesAPIImpl.java:7-21` (a subclass that overrides one getter
//! and delegates the rest) and `api/MinecoloniesAPIProxy.java:34-244` (the static
//! holder `IMinecoloniesAPI.getInstance()` reaches through, `:37-40`).
//!
//! **The subclass changes one answer.** `Client` extends `Common` (`:7`) and
//! overrides `getModelTypeRegistry` only (`:11-15`); `Common` answers `null` there
//! (`:167`). Its `onRegistryNewRegistry` override (`:17-21`) only calls `super`, which
//! is why there is one registry path here and not two. [`Flavor`] is that one bit.
//!
//! **What the port keeps from the proxy, and what it changes.** Java's `apiInstance`
//! is a plain field (`:38`) that `setApiInstance` overwrites in silence (`:49-52`) and
//! every getter dereferences (`:55-244`), so a read before the write is a
//! `NullPointerException` naming nothing: [`Proxy`] names it
//! ([`Refusal::NotInitialised`]) and **refuses** the second write
//! ([`Refusal::AlreadyInitialised`]) rather than replacing an object a mod may hold.
//! `RAPPORT.md` §4 records that divergence.
//!
//! **The order is executed, not described.** [`Api::build`] walks
//! [`EXECUTION_ORDER`](super::slot::EXECUTION_ORDER) and records each step; the tests
//! compare the log with the constant, so a reordering fails a test.

use mod_api::Identifier;

use super::registries::{Registry, REGISTRIES};
use super::slot::{entry, Raccord, Role, Slot, ENTRIES, EXECUTION_ORDER, MOD_ID};

/// Which of the two Java classes this object is (`core/MineColonies.java:171-172`, two
/// mutually exclusive `DistExecutor` calls, so one instance per process).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java has exactly two dists
pub enum Flavor {
    /// `CommonMinecoloniesAPIImpl` — the dedicated server.
    Common,
    /// `ClientMinecoloniesAPIImpl` — the client, which adds the model registry.
    Client,
}

impl Flavor {
    /// The class name, for a log line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "CommonMinecoloniesAPIImpl",
            Self::Client => "ClientMinecoloniesAPIImpl",
        }
    }

    /// Where the class is instantiated.
    pub fn java(self) -> &'static str {
        match self {
            Self::Common => "core/MineColonies.java:172",
            Self::Client => "core/MineColonies.java:171",
        }
    }
}

/// What [`Api::handle`] hands out: the values the assembler owns, and nothing else. A
/// slot answered elsewhere is [`Refusal::Elsewhere`], never a second copy.
pub enum Handle<'a> {
    /// `IColonyManager` — `crate::manager::Manager`.
    Colonies(&'a crate::manager::Manager),
    /// `EventBus` — `crate::events::EventBus`.
    Events(&'a crate::events::EventBus),
    /// `IGlobalResearchTree` — `crate::research::Tree`.
    Research(&'a crate::research::Tree),
    /// One of the 19 registries, as its `RegistryBuilder` specification.
    Registry(&'static Registry),
}

/// Why the root object refused an operation, named. Not a `lang` key: those live in
/// `assets/minecolonies/lang/`.
#[derive(Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// No instance yet: Java's `apiInstance == null` (`MinecoloniesAPIProxy.java:38`).
    NotInitialised,
    /// A second `setApiInstance`. Java overwrites (`:49-52`); the port refuses.
    AlreadyInitialised,
    /// A registry read before `onRegistryNewRegistry`: Java's field is still `null`
    /// (`:58-81`) and its getter hands the null out.
    RegistryNotCreated { name: &'static str },
    /// A second `onRegistryNewRegistry`: Forge refuses a duplicate registry name.
    RegistriesAlreadyCreated,
    /// A registry path `ResourceLocation` would refuse.
    ///
    /// `detail` is the SDK's own message, formatted into a `String` because the
    /// SDK exports `Identifier` but **not** its error type: `mod_api` re-exports
    /// `mod_vocab::*`, whose root exports `horizon_core::identifier::Identifier`
    /// only (`generated/mod_api_exports_root.rs:148`), and `IdentifierError`
    /// appears nowhere in `horizon-mod-api`, `-vocab` or `-runtime`. It still has
    /// to be a `String` and not the SDK type, so the failure keeps its reason
    /// (namespace or path) without naming a type the mod surface does not give
    /// (`MANQUANT.md` M-5).
    BadRegistryName { name: &'static str, detail: String },
    /// A default key that is not a namespaced id in `minecolonies`.
    BadDefaultKey { name: &'static str, key: &'static str },
    /// The 217-row research table did not load (`crate::research::Tree::load`).
    ResearchTree { error: crate::research::LoadError },
    /// Java answers `null` on this side (`CommonMinecoloniesAPIImpl.java:167`).
    NullOnThisSide { slot: Slot },
    /// Not ported: `MANQUANT.md` says what it would need.
    NotPorted { slot: Slot, reason: &'static str },
    /// Ported in another module, which the caller imports itself.
    Elsewhere { slot: Slot, module: &'static str },
    /// A method, not a value: `onRegistryNewRegistry` (`:206-326`).
    NotAValue { slot: Slot },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotInitialised => "api.refusal.not_initialised",
            Self::AlreadyInitialised => "api.refusal.already_initialised",
            Self::RegistryNotCreated { .. } => "api.refusal.registry_not_created",
            Self::RegistriesAlreadyCreated => "api.refusal.registries_already_created",
            Self::BadRegistryName { .. } => "api.refusal.bad_registry_name",
            Self::BadDefaultKey { .. } => "api.refusal.bad_default_key",
            Self::ResearchTree { .. } => "api.refusal.research_tree",
            Self::NullOnThisSide { .. } => "api.refusal.null_on_this_side",
            Self::NotPorted { .. } => "api.refusal.not_ported",
            Self::Elsewhere { .. } => "api.refusal.elsewhere",
            Self::NotAValue { .. } => "api.refusal.not_a_value",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: ", self.code())?;
        match self {
            Self::NotInitialised => formatter.write_str("set_api_instance was never called"),
            Self::AlreadyInitialised => formatter.write_str("an instance is already set"),
            Self::RegistryNotCreated { name } => write!(formatter, "`{name}` is read before onRegistryNewRegistry"),
            Self::RegistriesAlreadyCreated => formatter.write_str("the 19 registries exist"),
            Self::BadRegistryName { name, detail } => write!(formatter, "`{name}`: {detail}"),
            Self::BadDefaultKey { name, key } => write!(formatter, "`{name}` defaults to `{key}`, not a `{}` id", MOD_ID),
            Self::ResearchTree { error } => write!(formatter, "{error}"),
            Self::NullOnThisSide { slot } => write!(formatter, "`{}` is null on this side (:167)", slot.name()),
            Self::NotPorted { slot, reason } => write!(formatter, "`{}`: {reason}", slot.name()),
            Self::Elsewhere { slot, module } => write!(formatter, "`{}` is answered by `{module}`", slot.name()),
            Self::NotAValue { slot } => write!(formatter, "`{}` is a method, not a value", slot.name()),
        }
    }
}

impl std::error::Error for Refusal {}

/// The root object: `CommonMinecoloniesAPIImpl` or `ClientMinecoloniesAPIImpl`.
pub struct Api {
    flavor: Flavor,
    colonies: crate::manager::Manager,
    events: crate::events::EventBus,
    research: Result<crate::research::Tree, crate::research::LoadError>,
    registries_created: bool,
    steps: Vec<&'static str>,
}

impl Api {
    /// The dedicated-server object (`core/MineColonies.java:172`).
    pub fn common() -> Api {
        Api::build(Flavor::Common)
    }

    /// The client object (`:171`): the common one plus the model registry.
    pub fn client() -> Api {
        Api::build(Flavor::Client)
    }

    /// The construction, in [`EXECUTION_ORDER`](super::slot::EXECUTION_ORDER)'s order.
    ///
    /// Seven of the ten fields have no value here (`citizenDataManager`,
    /// `mobAIRegistry`, `pathNavigateRegistry`, `buildingDataManager`,
    /// `jobDataManager`, `guardTypeDataManager`, `interactionDataManager`) and the step
    /// is recorded anyway: the order is a fact about the Java, and [`Api::handle`] is
    /// what says a value is missing.
    fn build(flavor: Flavor) -> Api {
        let mut steps: Vec<&'static str> = Vec::with_capacity(EXECUTION_ORDER.len());
        // `:70` — a `static` field is set at class load, before the first `new`.
        let research = crate::research::Tree::load();
        steps.push(EXECUTION_ORDER[0]);
        // `:54` — `IColonyManager`, the first instance field.
        let colonies = crate::manager::Manager::new();
        steps.push(EXECUTION_ORDER[1]);
        // `:55`, `:56`, `:57`, `:61`, `:62`, `:63`, `:67` — built nowhere in this port.
        for step in EXECUTION_ORDER.iter().take(9).skip(2).copied() {
            steps.push(step);
        }
        // `:83` — the mod event bus, last field, and not `final` in the Java.
        let events = crate::events::EventBus::new();
        steps.push(EXECUTION_ORDER[9]);
        Api { flavor, colonies, events, research, registries_created: false, steps }
    }

    /// Which class this is.
    pub fn flavor(&self) -> Flavor {
        self.flavor
    }

    /// The construction steps taken so far, in order.
    pub fn steps(&self) -> &[&'static str] {
        &self.steps
    }

    /// The colony manager, held.
    pub fn colony_manager(&self) -> &crate::manager::Manager {
        &self.colonies
    }

    /// The mod event bus, held.
    pub fn event_bus(&self) -> &crate::events::EventBus {
        &self.events
    }

    /// The mod event bus, for a subscriber to register on.
    pub fn event_bus_mut(&mut self) -> &mut crate::events::EventBus {
        &mut self.events
    }

    /// The research tree, or the row that did not load.
    pub fn research_tree(&self) -> Result<&crate::research::Tree, Refusal> {
        match self.research.as_ref() {
            Ok(tree) => Ok(tree),
            Err(error) => Err(Refusal::ResearchTree { error: error.clone() }),
        }
    }

    /// Whether `onRegistryNewRegistry` has run: the 19 fields are `null` until it does.
    pub fn registries_created(&self) -> bool {
        self.registries_created
    }

    /// One exposed method, answered or refused by name.
    pub fn handle(&self, slot: Slot) -> Result<Handle<'_>, Refusal> {
        match entry(slot).raccord {
            Raccord::Held(Role::Colonies) => Ok(Handle::Colonies(&self.colonies)),
            Raccord::Held(Role::Events) => Ok(Handle::Events(&self.events)),
            Raccord::Held(Role::Research) => match self.research.as_ref() {
                Ok(tree) => Ok(Handle::Research(tree)),
                Err(error) => Err(Refusal::ResearchTree { error: error.clone() }),
            },
            Raccord::Held(Role::Registry) => {
                let name = match slot.registry_path() {
                    Some(name) => name,
                    None => return Err(Refusal::NotAValue { slot }),
                };
                if !self.registries_created {
                    return Err(Refusal::RegistryNotCreated { name });
                }
                match slot.registry() {
                    Some(registry) => Ok(Handle::Registry(registry)),
                    None => Err(Refusal::RegistryNotCreated { name }),
                }
            }
            Raccord::Ported(module) => Err(Refusal::Elsewhere { slot, module }),
            Raccord::Missing(reason) => Err(Refusal::NotPorted { slot, reason }),
            Raccord::NullsOnServer(module) => match self.flavor {
                Flavor::Common => Err(Refusal::NullOnThisSide { slot }),
                Flavor::Client => Err(Refusal::Elsewhere { slot, module }),
            },
            Raccord::Method => Err(Refusal::NotAValue { slot }),
        }
    }

    /// Every slot this object cannot answer, with the reason: 30 of the 33 before
    /// `on_registry_new_registry`, 11 after (`RAPPORT.md` §3).
    pub fn absents(&self) -> Vec<(Slot, Refusal)> {
        let mut out = Vec::new();
        for slot in Slot::ALL {
            if let Err(refusal) = self.handle(*slot) {
                out.push((*slot, refusal));
            }
        }
        out
    }

    /// `onRegistryNewRegistry` (`:206-326`): validate the 19 names the way
    /// `new ResourceLocation(Constants.MOD_ID, …)` does, then open the slots. Returns
    /// the number of registries, so the caller sees 19 and not a boolean.
    pub fn on_registry_new_registry(&mut self) -> Result<usize, Refusal> {
        if self.registries_created {
            return Err(Refusal::RegistriesAlreadyCreated);
        }
        for registry in REGISTRIES.iter() {
            // The error type is the SDK's and is not nameable here (M-5): its message is
            // kept as text, which is the only thing the mod surface lets a mod carry.
            Identifier::from_parts(MOD_ID, registry.path).map_err(|error| Refusal::BadRegistryName {
                name: registry.path,
                detail: error.to_string(),
            })?;
            if let Some(key) = registry.default.id() {
                let good = Identifier::parse_namespaced(key).is_some_and(|id| id.namespace() == MOD_ID);
                if !good {
                    return Err(Refusal::BadDefaultKey { name: registry.path, key });
                }
            }
        }
        self.registries_created = true;
        self.steps.push(EXECUTION_ORDER[EXECUTION_ORDER.len() - 1]);
        Ok(REGISTRIES.len())
    }
}

/// `MinecoloniesAPIProxy`: the static holder `IMinecoloniesAPI.getInstance()` uses
/// (`MinecoloniesAPIProxy.java:34-47`).
#[derive(Default)]
pub struct Proxy {
    instance: Option<Api>,
}

impl Proxy {
    /// A proxy before anything is set: Java's `apiInstance` is `null` (`:38`).
    pub const fn new() -> Proxy {
        Proxy { instance: None }
    }

    /// `setApiInstance` (`:49-52`). Java assigns and returns; the port assigns once.
    pub fn set_api_instance(&mut self, mut api: Api) -> Result<(), Refusal> {
        if self.instance.is_some() {
            return Err(Refusal::AlreadyInitialised);
        }
        api.steps.push(EXECUTION_ORDER[EXECUTION_ORDER.len() - 2]);
        self.instance = Some(api);
        Ok(())
    }

    /// Whether an instance is set.
    pub fn is_initialised(&self) -> bool {
        self.instance.is_some()
    }

    /// The instance, or [`Refusal::NotInitialised`].
    pub fn api(&self) -> Result<&Api, Refusal> {
        self.instance.as_ref().ok_or(Refusal::NotInitialised)
    }

    /// The instance, mutably, or [`Refusal::NotInitialised`].
    pub fn api_mut(&mut self) -> Result<&mut Api, Refusal> {
        self.instance.as_mut().ok_or(Refusal::NotInitialised)
    }

    /// What `IMinecoloniesAPI.getInstance().getColonyManager()` and its 31 siblings do.
    pub fn handle(&self, slot: Slot) -> Result<Handle<'_>, Refusal> {
        self.api()?.handle(slot)
    }
}

impl std::fmt::Debug for Proxy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Proxy")
            .field("initialised", &self.is_initialised())
            .finish()
    }
}

/// **Compile-time proof that the table tells the truth about the port.** Every
/// `Raccord::Ported("crate::…")` row and all three held values name a Rust type below:
/// a renamed or removed module breaks the build here instead of leaving a string a
/// reader would trust. Nothing is called — the items are named in type position only.
#[allow(dead_code)]
fn modules_the_table_names_exist() {
    let _: Option<crate::manager_01::Views<u8>> = None; // "crate::manager_01"
    let _: Option<crate::manager_02::GuardType> = None; // "crate::manager_02"
    let _: Option<crate::jobs::SavedJob> = None; // "crate::jobs"
    let _: Option<crate::util::furnace::FurnaceRecipes<&'static str>> = None; // "crate::util::furnace"
    let _: Option<crate::model_registry::Registry> = None; // the map `crate::registries::model_type` wraps
    let _: Option<crate::colony_modules::interaction::Registry> = None; // "crate::colony_modules"
    let _: Option<crate::registries::path_navigation::Family> = None; // "crate::registries"
    let _: Option<crate::registries::model_type::CallSite> = None; // "crate::registries"
    let _: Option<crate::manager::Manager> = None; // `Role::Colonies`
    let _: Option<crate::events::EventBus> = None; // `Role::Events`
    let _: Option<crate::research::Tree> = None; // `Role::Research`
    // The two modules the brief names. Neither is a slot: `crate::colony::Colony` is what
    // `crate::manager::Manager` (the `IColonyManager` port) holds, and `crate::requests` is
    // per colony — `IRequestManager` hangs off the colony, not off this object (`§2`). The
    // two types are named so the chain `Manager -> Colony` and `Queue -> Request` is
    // compiled and not merely written down.
    let _: Option<crate::colony::Colony> = None;
    let _: Option<crate::requests::Request> = None;
    // The request system is not a slot of the root object (`RAPPORT.md` §2): it hangs off
    // the colony. Its four committed halves are `crate::requests` (the request and its
    // queue), `crate::requests_factory` (the twelve resolvers), `crate::rs_factory` (the
    // factory controller and its 59 registrations, `StandardFactoryControllerInitializer`)
    // and `crate::rs_management` (the five management interfaces and the data stores).
    // Importing them proves the paths exist against HEAD and pins what they are.
    let _: Option<crate::requests::Queue> = None;
    #[allow(unused_imports)]
    use crate::rs_factory;
    #[allow(unused_imports)]
    use crate::rs_management;
}

/// The table's own count, for the report: 33 rows read out of [`ENTRIES`].
pub fn entry_count() -> usize {
    ENTRIES.len()
}
