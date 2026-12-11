//! `IModuleContainer<T>` : ranger des modules dans l'ordre d'attachement, les retrouver
//! par clé ou par famille, refuser un doublon par son nom.
//!
//! Java : `api/colony/modules/IModuleContainer.java` (226 lignes, 3 méthodes dépréciées),
//! `api/colony/buildingextensions/modules/IBuildingExtensionModule.java` (16 lignes).
//! `Class<T>` devient [`Family`] : Rust n'a pas de sous-type à l'exécution, donc le module
//! porte l'étiquette qu'on interroge — ce n'est pas un cast. L'ordre est une règle
//! (`:91-94`, `:181-189` rendent le **premier** de la liste, remplie en ajoutant à la fin,
//! `AbstractBuilding.java:218`) et les trois dépréciées **lèvent** au lieu de rendre
//! `null` (`:186`, `:207`), avec 60+ sites qui les appellent encore.

use std::fmt;

use crate::building::behaviour::entity_list::EntityList;
use crate::colony_buildings::ModuleKey;
use crate::plantation_specific::Crop;

macro_rules! families {
    ($($variant:ident => $java:literal,)*) => {
        /// L'étiquette d'un module, à la place du `Class<T>` de Java.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Family { $($variant,)* }

        impl Family {
            pub const ALL: &'static [Family] = &[$(Family::$variant,)*];
            /// Le nom simple de l'interface Java.
            pub fn java_name(self) -> &'static str {
                match self { $(Family::$variant => $java,)* }
            }
            pub fn from_java(name: &str) -> Option<Family> {
                match name { $($java => Some(Family::$variant),)* _ => None }
            }
        }
    };
}

// Les 16 interfaces serveur de `buildings/modules/`, les 2 de `buildingextensions/`, et le
// type de base que `getClassType()` (`:30`) rend.
families! {
    Any => "IBuildingModule",
    AltersFootprint => "IAltersBuildingFootprint",
    AltersRequiredItems => "IAltersRequiredItems",
    AssignsCitizen => "IAssignsCitizen",
    AssignsJob => "IAssignsJob",
    BuildingEvents => "IBuildingEventsModule",
    Crafting => "ICraftingBuildingModule",
    CreatesResolvers => "ICreatesResolversModule",
    CoreBuildingStats => "IDefinesCoreBuildingStatsModule",
    EntityList => "IEntityListModule",
    HasRequiredItems => "IHasRequiredItemsModule",
    ItemList => "IItemListModule",
    MinimumStock => "IMinimumStockModule",
    ExternalBlocks => "IModuleWithExternalBlocks",
    Persistent => "IPersistentModule",
    Settings => "ISettingsModule",
    Ticking => "ITickingModule",
    BuildingExtension => "IBuildingExtensionModule",
    Plantation => "IPlantationModule",
}

impl fmt::Display for Family {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.java_name())
    }
}

/// Ce qu'un module répond pour entrer dans un [`Container`]. La clé est `&'static str`
/// parce que c'est aussi ce qu'une sauvegarde range (`AbstractBuilding.java:389`).
pub trait ModuleRef {
    fn key(&self) -> &'static str;
    /// Ce qui répond à `clazz.isInstance(module)`.
    fn family(&self) -> Family;
    /// `IBuildingEventsModule.onWakeUp()` (`:24-25`) : corps vide par défaut, comme le
    /// `default` de Java — dispatché par [`Container::on_wake_up`] aux seuls modules
    /// [`Family::BuildingEvents`].
    fn on_wake_up(&mut self) {}
    /// `IBuildingEventsModule.onDestroyed()` (`:12-13`), même patron.
    fn on_destroyed(&mut self) {}
    /// `IBuildingEventsModule.onUpgradeComplete(int)` (`:18-19`) : `newLevel` est le
    /// niveau atteint, un `i32` comme les niveaux du port.
    fn on_upgrade_complete(&mut self, _new_level: i32) {}
}

/// Le filtre d'entités de garde, tel que `getModule(IEntityListModule.class)`
/// le retrouve : un seul producteur le déclare (`GUARD_ENTITY_LIST`,
/// `BuildingModules.java:58-60`), donc la clé est celle du producteur —
/// `guard_entity_list`, la même que le catalogue porte
/// (`src/building/behaviour/modules.rs:168`). Ce n'est **pas** l'identifiant
/// de la liste (`hostiles`, `EntityList::id`) : Java garde les deux strings
/// à part, la clé pour sauver le module, l'identifiant pour le relire — c'est
/// ce couple qui donne un destinataire à `AssignFilterableEntity`.
impl ModuleRef for EntityList {
    fn key(&self) -> &'static str {
        ModuleKey::GuardEntityList.key()
    }
    fn family(&self) -> Family {
        Family::EntityList
    }
}

/// `IBuildingExtensionModule.getBuildingExtension()` (`:12`). Le port n'a qu'une famille
/// d'extensions : les champs d'une plantation, nommés par leur culture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extension {
    pub tag: &'static str,
}

impl Extension {
    pub fn of_field(crop: Crop) -> Extension {
        Extension { tag: crop.field_tag() }
    }
}

/// Un module attaché à une extension et non à un bâtiment.
pub trait ExtensionModule {
    fn building_extension(&self) -> Extension;
}

/// Pourquoi un conteneur a dit non, nommé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Java ne teste pas : `new ModuleProducer("", …)` passe, et `:389` écrit alors une
    /// entrée sans nom qui écrase la précédente.
    EmptyKey,
    /// Clé déjà prise. Java a deux règles : le producteur **lève** à la déclaration
    /// (`BuildingEntry.java:216-221`), `registerModule` journalise et rend la main
    /// (`AbstractBuilding.java:210-219`). Celle-ci est la seconde.
    Duplicate { key: String, held: usize },
    /// Aucun module de ce nom : `null` pour `getModule`, `IllegalArgumentException` pour
    /// les dépréciées (`:186`).
    UnknownKey { key: String },
    /// `getFirstModuleOccurance(clazz)` (`:181-189`).
    NoSuchModule { family: Family },
    /// `getModuleMatching(clazz, predicate)` (`:202-210`) : autre phrase — la seule chose
    /// qui distingue les deux causes dans un log.
    NoSuchModuleMatching { family: Family },
    /// `IBuildingModuleContainer.getModule(int)` (`:33`) rend `null` sans prévenir.
    UnknownProducer { id: u16 },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::EmptyKey => "modules.refusal.empty_key",
            Refusal::Duplicate { .. } => "modules.refusal.duplicate",
            Refusal::UnknownKey { .. } => "modules.refusal.unknown_key",
            Refusal::NoSuchModule { .. } => "modules.refusal.no_such_module",
            Refusal::NoSuchModuleMatching { .. } => "modules.refusal.no_such_module_matching",
            Refusal::UnknownProducer { .. } => "modules.refusal.unknown_producer",
        }
    }
}

/// `IModuleContainer<T>` : une liste ordonnée, filtrée par famille.
#[derive(Clone, Debug)]
pub struct Container<T: ModuleRef> {
    class: Family,
    modules: Vec<T>,
}

impl<T: ModuleRef> Container<T> {
    /// `getClassType()` (`:30`).
    pub fn new(class: Family) -> Container<T> {
        Container { class, modules: Vec::new() }
    }

    pub fn class_type(&self) -> Family {
        self.class
    }

    /// `getModules()` (`:22`), dans l'ordre d'attachement.
    pub fn modules(&self) -> &[T] {
        &self.modules
    }

    pub fn len(&self) -> usize {
        self.modules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    /// Ajouté à la fin (`AbstractBuilding.java:218`) ; refusé sur clé vide ou déjà prise.
    pub fn register(&mut self, module: T) -> Result<(), Refusal> {
        let key = module.key();
        if key.is_empty() {
            return Err(Refusal::EmptyKey);
        }
        if self.get(key).is_some() {
            return Err(Refusal::Duplicate { key: key.to_owned(), held: self.modules.len() });
        }
        self.modules.push(module);
        Ok(())
    }

    /// `getModule(Class)` (`:91-94`) : le premier de la famille, jamais le dernier.
    pub fn first(&self, family: Family) -> Option<&T> {
        self.modules.iter().find(|module| module.family() == family)
    }

    /// La forme qui lève en Java (`:181-189`).
    pub fn first_or_refuse(&self, family: Family) -> Result<&T, Refusal> {
        self.first(family).ok_or(Refusal::NoSuchModule { family })
    }

    /// `getModules(Class)` (`:40-43`) et `getModulesByType` (`:220-223`).
    pub fn all_of(&self, family: Family) -> Vec<&T> {
        self.modules.iter().filter(|module| module.family() == family).collect()
    }

    /// La forme mutable de [`Container::all_of`] : même filtre, même ordre
    /// d'attachement, de quoi appeler un callback qui écrit dans le module.
    pub fn all_of_mut(&mut self, family: Family) -> Vec<&mut T> {
        self.modules.iter_mut().filter(|module| module.family() == family).collect()
    }

    /// `AbstractBuilding.onWakeUp` (`:254-257`) : `getModulesByType(IBuildingEventsModule
    /// .class).forEach(IBuildingEventsModule::onWakeUp)`.
    pub fn on_wake_up(&mut self) {
        for module in self.all_of_mut(Family::BuildingEvents) {
            module.on_wake_up();
        }
    }

    /// `AbstractBuilding.onDestroyed` (`:418-433`, dispatch `:432`), même passe.
    pub fn on_destroyed(&mut self) {
        for module in self.all_of_mut(Family::BuildingEvents) {
            module.on_destroyed();
        }
    }

    /// `AbstractBuilding.onUpgradeComplete(Blueprint, int)` (`:940-968`, dispatch
    /// `:968`) : seul `newLevel` atteint les modules, le plan ne les concerne pas.
    pub fn on_upgrade_complete(&mut self, new_level: i32) {
        for module in self.all_of_mut(Family::BuildingEvents) {
            module.on_upgrade_complete(new_level);
        }
    }

    /// `getModules(Class, Predicate)` (`:66-81`).
    pub fn all_matching(&self, family: Family, predicate: impl Fn(&T) -> bool) -> Vec<&T> {
        self.modules
            .iter()
            .filter(|module| module.family() == family && predicate(module))
            .collect()
    }

    /// `getModule(Class, Predicate)` (`:117-131`).
    pub fn matching(&self, family: Family, predicate: impl Fn(&T) -> bool) -> Option<&T> {
        self.modules
            .iter()
            .find(|module| module.family() == family && predicate(module))
    }

    /// `getModuleMatching` (`:202-210`), la forme qui lève.
    pub fn matching_or_refuse(
        &self,
        family: Family,
        predicate: impl Fn(&T) -> bool,
    ) -> Result<&T, Refusal> {
        self.matching(family, predicate).ok_or(Refusal::NoSuchModuleMatching { family })
    }

    /// `hasModule(Class)` (`:140-143`).
    pub fn has(&self, family: Family) -> bool {
        self.first(family).is_some()
    }

    /// Par clé. Java ne l'a pas sur `IModuleContainer` mais sur le bâtiment, par
    /// identifiant d'exécution (`AbstractBuilding.java:196-201`).
    pub fn get(&self, key: &str) -> Option<&T> {
        self.modules.iter().find(|module| module.key() == key)
    }

    pub fn by_key(&self, key: &str) -> Result<&T, Refusal> {
        self.get(key).ok_or(Refusal::UnknownKey { key: key.to_owned() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Debug, PartialEq, Eq)]
    struct Stub {
        key: &'static str,
        family: Family,
    }

    impl Stub {
        fn new(key: &'static str, family: Family) -> Stub {
            Stub { key, family }
        }
    }

    impl ModuleRef for Stub {
        fn key(&self) -> &'static str {
            self.key
        }
        fn family(&self) -> Family {
            self.family
        }
    }

    /// Un module qui note chaque callback dans un journal partagé — c'est l'ordre
    /// entre deux modules que le journal peut prouver, pas deux compteurs séparés.
    /// Il implémente les callbacks quelle que soit sa famille : si le dispatch le
    /// filtrait mal, le journal le montrerait.
    #[derive(Debug)]
    struct Recording {
        key: &'static str,
        family: Family,
        log: Rc<RefCell<Vec<String>>>,
        upgraded_to: Option<i32>,
    }

    impl Recording {
        fn new(key: &'static str, family: Family, log: Rc<RefCell<Vec<String>>>) -> Recording {
            Recording { key, family, log, upgraded_to: None }
        }

        fn note(&self, entry: String) {
            self.log.borrow_mut().push(entry);
        }
    }

    impl ModuleRef for Recording {
        fn key(&self) -> &'static str {
            self.key
        }
        fn family(&self) -> Family {
            self.family
        }
        fn on_wake_up(&mut self) {
            let entry = format!("wake:{}", self.key);
            self.note(entry);
        }
        fn on_destroyed(&mut self) {
            let entry = format!("destroyed:{}", self.key);
            self.note(entry);
        }
        fn on_upgrade_complete(&mut self, new_level: i32) {
            self.upgraded_to = Some(new_level);
            let entry = format!("upgrade:{}:{new_level}", self.key);
            self.note(entry);
        }
    }

    /// L'ordre d'`AbstractBuilding.java:218` : l'ordre du fichier Java.
    fn container() -> Container<Stub> {
        let mut modules = Container::new(Family::Any);
        for (key, family) in [
            ("min_stock", Family::MinimumStock),
            ("itemlist_ore", Family::ItemList),
            ("itemlist_fuel", Family::ItemList),
            ("stats_module", Family::Any),
        ] {
            modules.register(Stub::new(key, family)).expect("clé libre");
        }
        modules
    }

    #[test]
    fn a_duplicate_is_refused_by_its_name_and_the_count_says_where() {
        let mut modules = container();
        let refusal = modules
            .register(Stub::new("min_stock", Family::MinimumStock))
            .expect_err("déjà prise");
        assert_eq!(refusal, Refusal::Duplicate { key: "min_stock".to_owned(), held: 4 });
        assert_eq!(refusal.name(), "modules.refusal.duplicate");
        assert_eq!(modules.len(), 4, "le refus n'a rien rangé");
        assert_eq!(modules.register(Stub::new("", Family::Any)), Err(Refusal::EmptyKey));
    }

    #[test]
    fn the_first_module_of_a_family_is_the_first_attached_not_the_last() {
        let modules = container();
        assert_eq!(modules.first(Family::ItemList).map(|m| m.key), Some("itemlist_ore"));
        assert_eq!(
            modules.all_of(Family::ItemList).iter().map(|m| m.key).collect::<Vec<_>>(),
            vec!["itemlist_ore", "itemlist_fuel"],
            "itemlist_fuel est attaché après et ne doit pas gagner"
        );
    }

    #[test]
    fn the_throwing_forms_answer_the_same_module_as_the_option_forms() {
        let modules = container();
        // Deux méthodes, deux contrats : `getModule` rend `null` sur une famille absente
        // (`:90-94`, `@Nullable`), `getFirstModuleOccurance` lève (`:179-189`, `@NotNull`).
        // Donc deux formes en Rust, et le `.ok()` ci-dessous remet la forme qui refuse dans
        // celle qui n'a rien à refuser — c'est le seul terrain où Java répond pareil.
        assert_eq!(
            modules.first_or_refuse(Family::ItemList).ok().map(|m| m.key),
            modules.first(Family::ItemList).map(|m| m.key)
        );
        assert_eq!(
            modules.first_or_refuse(Family::ItemList).map(|m| m.key),
            Ok("itemlist_ore"),
            "la forme qui refuse nomme le même module que la forme ordinaire"
        );
        // Et les deux formes qui lèvent se distinguent par leur refus, comme `:186` et
        // `:207` se distinguent par leur phrase.
        assert_eq!(
            modules.first_or_refuse(Family::CoreBuildingStats),
            Err(Refusal::NoSuchModule { family: Family::CoreBuildingStats })
        );
        // Absence ordinaire, du même cas : `None`, pas de refus à lire.
        assert_eq!(modules.first(Family::CoreBuildingStats).map(|m| m.key), None);
        let refusal = modules
            .matching_or_refuse(Family::ItemList, |m| m.key == "itemlist_sapling")
            .expect_err("aucune liste de pousses");
        assert_eq!(refusal, Refusal::NoSuchModuleMatching { family: Family::ItemList });
        assert_ne!(refusal.name(), "modules.refusal.no_such_module");
    }

    #[test]
    fn a_predicate_lookup_walks_the_whole_list_and_takes_the_first_match() {
        let modules = container();
        // `BuildingLumberjack.java:130` : le prédicat, pas la famille seule.
        assert_eq!(
            modules.matching(Family::ItemList, |m| m.key.ends_with("fuel")).map(|m| m.key),
            Some("itemlist_fuel")
        );
        assert_eq!(modules.all_matching(Family::ItemList, |m| !m.key.is_empty()).len(), 2);
    }

    #[test]
    fn a_key_lookup_refuses_by_name_and_finds_what_java_saves_by_key() {
        let modules = container();
        assert_eq!(modules.by_key("stats_module").map(|m| m.family), Ok(Family::Any));
        assert_eq!(
            modules.by_key("druid_tower_work"),
            Err(Refusal::UnknownKey { key: "druid_tower_work".to_owned() })
        );
        assert_eq!(modules.has(Family::Crafting), modules.first(Family::Crafting).is_some());
    }

    #[test]
    fn the_class_type_is_what_the_container_was_declared_as() {
        let modules: Container<Stub> = Container::new(Family::BuildingExtension);
        assert_eq!(modules.class_type(), Family::BuildingExtension);
        assert!(modules.is_empty());
        assert!(modules.first(Family::Any).is_none(), "et il ne devine rien");
    }

    #[test]
    fn nineteen_families_and_no_two_share_a_java_name() {
        assert_eq!(Family::ALL.len(), 19);
        let mut names: Vec<&str> = Family::ALL.iter().map(|f| f.java_name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 19);
        for family in Family::ALL {
            assert_eq!(Family::from_java(family.java_name()), Some(*family), "{family}");
        }
        assert_eq!(Family::from_java("IInteractionResponseHandler"), None);
    }

    #[test]
    fn the_thirteen_plantation_fields_are_thirteen_extensions() {
        // `IPlantationModule` a treize implémentations : un champ est une extension, donc
        // deux cultures ne peuvent pas nommer la même.
        let mut tags: Vec<&str> =
            Crop::ALL.iter().map(|crop| Extension::of_field(*crop).tag).collect();
        assert_eq!(tags.len(), 13);
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), 13);
    }

    #[test]
    fn building_event_callbacks_reach_only_event_modules_in_attach_order_and_carry_the_level() {
        // `AbstractBuilding.java:256,432,968` : `getModulesByType(IBuildingEventsModule
        // .class)` puis le callback — les modules d'une autre famille ne sont jamais
        // dans la liste, même s'ils implémentent les trois méthodes.
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut modules = Container::new(Family::Any);
        for (key, family) in [
            ("first_events", Family::BuildingEvents),
            ("min_stock", Family::MinimumStock),
            ("second_events", Family::BuildingEvents),
        ] {
            modules.register(Recording::new(key, family, log.clone())).expect("clé libre");
        }

        modules.on_wake_up();
        modules.on_destroyed();
        modules.on_upgrade_complete(3);

        assert_eq!(
            *log.borrow(),
            vec![
                "wake:first_events",
                "wake:second_events",
                "destroyed:first_events",
                "destroyed:second_events",
                "upgrade:first_events:3",
                "upgrade:second_events:3",
            ],
            "ordre d'attachement, famille filtrée, niveau transmis"
        );
        assert_eq!(
            modules.by_key("first_events").map(|m| m.upgraded_to),
            Ok(Some(3)),
            "le module reçoit et garde le niveau passé à onUpgradeComplete"
        );
        assert_eq!(
            modules.by_key("second_events").map(|m| m.upgraded_to),
            Ok(Some(3))
        );
        assert_eq!(
            modules.by_key("min_stock").map(|m| m.upgraded_to),
            Ok(None),
            "un module MinimumStock ne reçoit rien, pas même le niveau"
        );
    }

    #[test]
    fn all_of_mut_returns_only_that_family_in_attach_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut modules = Container::new(Family::Any);
        for (key, family) in [
            ("min_stock", Family::MinimumStock),
            ("first_events", Family::BuildingEvents),
            ("second_events", Family::BuildingEvents),
        ] {
            modules.register(Recording::new(key, family, log.clone())).expect("clé libre");
        }

        for module in modules.all_of_mut(Family::BuildingEvents) {
            module.on_wake_up();
        }

        assert_eq!(
            *log.borrow(),
            vec!["wake:first_events", "wake:second_events"],
            "même filtre et même ordre que all_of, en mutable"
        );
    }

    #[test]
    fn a_module_that_implements_no_callback_takes_the_empty_defaults() {
        // Le `default` de Java : un module BuildingEvents qui n'écrit aucun des
        // trois recevant le dispatch ne casse rien et ne change pas.
        let mut modules = Container::new(Family::Any);
        modules
            .register(Stub::new("quiet_events", Family::BuildingEvents))
            .expect("clé libre");

        modules.on_wake_up();
        modules.on_destroyed();
        modules.on_upgrade_complete(2);

        assert_eq!(modules.len(), 1);
        assert_eq!(
            modules.first(Family::BuildingEvents).map(|m| m.key),
            Some("quiet_events")
        );
    }
}
