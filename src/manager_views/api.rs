//! Les dix-sept interfaces comme **fiches** : à qui elles appartiennent en Java,
//! qui répond de leurs règles dans le port, et ce qu'il reste ouvert.
//!
//! Une ligne par interface, et rien d'autre : le fichier, ses lignes, le nombre de
//! membres qu'il déclare, la classe Java qui l'implémente **et sa ligne**, le
//! module du port qui en porte les règles. Les compteurs de couverture ne sont
//! pas écrits ici : ils se **calculent** depuis [`super::wiring`], sinon deux
//! tables diraient la même chose et pourraient diverger.
//!
//! **La mesure qui décide de tout, et elle contredit le brief.** Le brief compte
//! les interfaces « qui apparaissent dans le port » et en trouve sept. Compté le
//! 23/11/2026 sur `src/`, elles sont **huit** — et ce nombre ne dit rien de
//! l'essentiel : `IEventStructureManager`, `ITravellingManager` et
//! `IReproductionManager` n'apparaissent **nulle part** et sont pourtant portées
//! à 100 %. Un module peut porter un gestionnaire sans jamais nommer son
//! interface ; l'inverse se voit aussi (`IRaiderManager` est nommé dans quatre
//! fichiers pour vingt-et-un membres sur vingt-cinq). C'est pourquoi la colonne
//! qui compte ici est `answered`, membre par membre, et non `mentioned`.
//!
//! [`NAMES_MENTIONED`] garde les huit noms mesurés : c'est une donnée du dépôt au
//! 23/11/2026, pas une règle, et un test la fige pour que la prochaine mesure
//! parte de là.

use super::methods;
use super::wiring;

/// Les dix-sept interfaces de `api/colony/managers/interfaces/`.
///
/// Le discriminant est l'indice dans [`SHEETS`] : c'est ce qui permet à
/// [`Iface::sheet`] d'indexer sans `unwrap` ni `match` de dix-sept branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: les dix-sept fichiers du dossier, mesurés le 23/11/2026
pub enum Iface {
    /// `IAnimalDataView.java`
    AnimalData = 0,
    /// `IAnimalManager.java`
    AnimalManager = 1,
    /// `ICitizenManager.java`
    CitizenManager = 2,
    /// `IColonyPackageManager.java`
    ColonyPackage = 3,
    /// `ICommonRegisteredStructureManager.java`
    CommonStructures = 4,
    /// `IEntityManager.java`
    EntityManager = 5,
    /// `IEventDescriptionManager.java`
    EventDescription = 6,
    /// `IEventManager.java`
    EventManager = 7,
    /// `IEventStructureManager.java`
    EventStructure = 8,
    /// `IGraveManager.java`
    GraveManager = 9,
    /// `IManagedAnimal.java`
    ManagedAnimal = 10,
    /// `IRaiderManager.java`
    RaiderManager = 11,
    /// `IRegisteredStructureManager.java`
    RegisteredStructures = 12,
    /// `IReproductionManager.java`
    Reproduction = 13,
    /// `IStatisticsManager.java`
    Statistics = 14,
    /// `ITravellingManager.java`
    Travelling = 15,
    /// `IVisitorManager.java`
    Visitor = 16,
}

/// Combien il y a d'interfaces dans le dossier.
pub const COUNT: usize = 17;

/// La classe Java qui implémente une interface, et où elle le dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: un gestionnaire de `core/colony/managers/`, ou autre chose
pub enum Implemented {
    /// Un `*Manager` de `core/colony/managers/` (ou `events/raid/` pour le raid).
    Manager { file: &'static str, at: u32 },
    /// Une classe qui n'est **pas** un gestionnaire : une entité, une vue client.
    Outside { file: &'static str, at: u32 },
}

impl Implemented {
    /// Le fichier Java, sans le numéro de ligne.
    pub fn file(self) -> &'static str {
        match self {
            Implemented::Manager { file, .. } | Implemented::Outside { file, .. } => file,
        }
    }

    /// La ligne du `implements`.
    pub fn at(self) -> u32 {
        match self {
            Implemented::Manager { at, .. } | Implemented::Outside { at, .. } => at,
        }
    }

    /// `true` quand un vrai gestionnaire de colonie l'implémente.
    pub fn is_manager(self) -> bool {
        matches!(self, Implemented::Manager { .. })
    }
}

/// Une fiche : ce que le fichier Java contient, et qui le porte ici.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: ce port's own value, not a `mod_api` type
pub struct Sheet {
    pub of: Iface,
    /// Le nombre de lignes du fichier, mesuré par `wc -l`.
    pub java_lines: u32,
    /// Le nombre de membres Java déclare, relevé à la main.
    pub declared_java: usize,
    /// Qui l'implémente côté Java.
    pub implemented_by: Implemented,
    /// Le module du port qui porte ses règles, quand il y en a un.
    pub answered_by: Option<&'static str>,
    /// Le second porteur, quand Java a deux implémentations de la même interface.
    pub also_answered_by: Option<&'static str>,
    /// L'interface mère, quand celle-ci n'est qu'un ajout (`extends`).
    pub extends: Option<Iface>,
}

/// Les dix-sept fiches, **dans l'ordre des discriminants de [`Iface`]**.
pub static SHEETS: &[Sheet] = &[
    Sheet {
        of: Iface::AnimalData,
        java_lines: 40,
        declared_java: 4,
        implemented_by: Implemented::Outside {
            file: "core/colony/AnimalDataView.java",
            at: 13,
        },
        answered_by: None,
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::AnimalManager,
        java_lines: 105,
        declared_java: 13,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/AnimalManager.java",
            at: 32,
        },
        answered_by: Some("crate::manager_03::animal"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::CitizenManager,
        java_lines: 185,
        declared_java: 25,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/CitizenManager.java",
            at: 59,
        },
        answered_by: Some("crate::manager_04::citizens"),
        also_answered_by: None,
        extends: Some(Iface::EntityManager),
    },
    Sheet {
        of: Iface::ColonyPackage,
        java_lines: 98,
        declared_java: 14,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/ColonyPackageManager.java",
            at: 29,
        },
        answered_by: Some("crate::manager_04::subscribers"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::CommonStructures,
        java_lines: 248,
        declared_java: 15,
        // Pas de classe à son nom : c'est `RegisteredStructureManager` qui
        // l'implémente, par `IRegisteredStructureManager` (`:31`, `:56`).
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/RegisteredStructureManager.java",
            at: 56,
        },
        answered_by: Some("crate::manager_05::registry"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::EntityManager,
        java_lines: 116,
        declared_java: 13,
        // Deux implémentations, et ce n'est pas un détail : `VisitorManager`
        // répond `getCivilian` avec des visiteurs (`VisitorManager.java:220`).
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/CitizenManager.java",
            at: 59,
        },
        answered_by: Some("crate::manager_04::citizens"),
        also_answered_by: Some("crate::manager_07::visitors"),
        extends: None,
    },
    Sheet {
        of: Iface::EventDescription,
        java_lines: 33,
        declared_java: 3,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/EventDescriptionManager.java",
            at: 30,
        },
        answered_by: Some("crate::manager_04::events"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::EventManager,
        java_lines: 112,
        declared_java: 13,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/EventManager.java",
            at: 32,
        },
        answered_by: Some("crate::manager_05::events"),
        also_answered_by: Some("crate::events::raid"),
        extends: None,
    },
    Sheet {
        of: Iface::EventStructure,
        java_lines: 43,
        declared_java: 4,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/EventStructureManager.java",
            at: 43,
        },
        answered_by: Some("crate::manager_05::structure"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::GraveManager,
        java_lines: 94,
        declared_java: 10,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/GraveManager.java",
            at: 41,
        },
        answered_by: Some("crate::manager_05::graves"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::ManagedAnimal,
        java_lines: 69,
        declared_java: 11,
        // Une entité, pas un gestionnaire : `CavalryHorseEntity` est le seul
        // implémenteur du dossier (`:83`).
        implemented_by: Implemented::Outside {
            file: "core/entity/other/cavalry/CavalryHorseEntity.java",
            at: 83,
        },
        answered_by: None,
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::RaiderManager,
        java_lines: 208,
        declared_java: 25,
        implemented_by: Implemented::Manager {
            file: "core/colony/events/raid/RaidManager.java",
            at: 76,
        },
        answered_by: Some("crate::manager_03::raid"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::RegisteredStructures,
        java_lines: 286,
        declared_java: 35,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/RegisteredStructureManager.java",
            at: 56,
        },
        answered_by: Some("crate::manager_05::registry"),
        also_answered_by: None,
        extends: Some(Iface::CommonStructures),
    },
    Sheet {
        of: Iface::Reproduction,
        java_lines: 16,
        declared_java: 1,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/ReproductionManager.java",
            at: 33,
        },
        answered_by: Some("crate::manager_06::reproduction"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::Statistics,
        java_lines: 121,
        declared_java: 12,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/StatisticsManager.java",
            at: 22,
        },
        answered_by: Some("crate::advancements::stats"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::Travelling,
        java_lines: 117,
        declared_java: 10,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/TravellingManager.java",
            at: 30,
        },
        answered_by: Some("crate::manager_06::travelling"),
        also_answered_by: None,
        extends: None,
    },
    Sheet {
        of: Iface::Visitor,
        java_lines: 18,
        declared_java: 1,
        implemented_by: Implemented::Manager {
            file: "core/colony/managers/VisitorManager.java",
            at: 38,
        },
        answered_by: Some("crate::manager_07::visitors"),
        also_answered_by: None,
        extends: Some(Iface::EntityManager),
    },
];

/// Qui porte une interface dans le port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: un module, ou un châssis qui n'existe pas encore
pub enum Owner {
    /// Le module qui répond de ses règles.
    Module(&'static str),
    /// Aucun module : l'interface demande un châssis neuf.
    Chassis,
}

impl Owner {
    /// Le nom du module, ou `"chassis"` pour la fiche sans porteur.
    pub fn name(self) -> &'static str {
        match self {
            Owner::Module(name) => name,
            Owner::Chassis => "chassis",
        }
    }

    /// `true` quand aucun module ne peut être convoqué.
    pub fn is_chassis(self) -> bool {
        matches!(self, Owner::Chassis)
    }
}

/// Ce qu'il reste à faire d'une interface, calculé depuis [`super::wiring`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: trois verdicts, et ils couvrent les trois cas de compte
pub enum State {
    /// Chaque membre déclaré a une réponse portée.
    Covered,
    /// Chaque membre est compté, mais certains sont refusés nommément (paquet,
    /// poignée d'entité) : rien n'est ouvert, tout n'est pas répondable.
    WireOnly,
    /// Au moins un membre n'a ni réponse ni refus.
    Partial,
}

impl State {
    /// Le mot d'un rapport.
    pub fn name(self) -> &'static str {
        match self {
            State::Covered => "couvert",
            State::WireOnly => "couvert sauf le fil",
            State::Partial => "partiel",
        }
    }
}

/// Les huit noms d'interface qui apparaissent dans `src/` — **hors ce module** —
/// mesurés le 23/11/2026 par `grep -rl <nom> src/`.
///
/// **Le brief en annonçait sept.** Ce n'est pas un détail de comptage : la liste
/// ci-dessous contient `ICommonRegisteredStructureManager`, cité par **neuf
/// fichiers** de `research/`, `manager_07` et `job_views`, alors qu'aucune de ces
/// citations ne porte une de ses quinze méthodes ; et elle ne contient pas
/// `ITravellingManager`, porté en entier par `manager_06::travelling`. Nommer
/// n'est pas porter — c'est la raison d'être de [`super::wiring`].
pub const NAMES_MENTIONED: [Iface; 8] = [
    Iface::CitizenManager,
    Iface::ColonyPackage,
    Iface::CommonStructures,
    Iface::EventManager,
    Iface::ManagedAnimal,
    Iface::RaiderManager,
    Iface::RegisteredStructures,
    Iface::Statistics,
];

impl Iface {
    /// Les dix-sept, dans l'ordre des discriminants.
    pub const ALL: [Iface; COUNT] = [
        Iface::AnimalData,
        Iface::AnimalManager,
        Iface::CitizenManager,
        Iface::ColonyPackage,
        Iface::CommonStructures,
        Iface::EntityManager,
        Iface::EventDescription,
        Iface::EventManager,
        Iface::EventStructure,
        Iface::GraveManager,
        Iface::ManagedAnimal,
        Iface::RaiderManager,
        Iface::RegisteredStructures,
        Iface::Reproduction,
        Iface::Statistics,
        Iface::Travelling,
        Iface::Visitor,
    ];

    /// L'indice dans [`SHEETS`], qui est aussi l'indice dans [`Iface::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// La fiche de cette interface. Indexer est sûr : un test vérifie que
    /// `SHEETS[i].of.index() == i` pour les dix-sept.
    pub fn sheet(self) -> &'static Sheet {
        &SHEETS[self.index()]
    }

    /// `IAnimalManager.java`.
    pub fn java_file(self) -> &'static str {
        match self {
            Iface::AnimalData => "IAnimalDataView.java",
            Iface::AnimalManager => "IAnimalManager.java",
            Iface::CitizenManager => "ICitizenManager.java",
            Iface::ColonyPackage => "IColonyPackageManager.java",
            Iface::CommonStructures => "ICommonRegisteredStructureManager.java",
            Iface::EntityManager => "IEntityManager.java",
            Iface::EventDescription => "IEventDescriptionManager.java",
            Iface::EventManager => "IEventManager.java",
            Iface::EventStructure => "IEventStructureManager.java",
            Iface::GraveManager => "IGraveManager.java",
            Iface::ManagedAnimal => "IManagedAnimal.java",
            Iface::RaiderManager => "IRaiderManager.java",
            Iface::RegisteredStructures => "IRegisteredStructureManager.java",
            Iface::Reproduction => "IReproductionManager.java",
            Iface::Statistics => "IStatisticsManager.java",
            Iface::Travelling => "ITravellingManager.java",
            Iface::Visitor => "IVisitorManager.java",
        }
    }

    /// Le chemin du fichier depuis la racine des sources Java.
    pub fn java_path(self) -> String {
        format!(
            "api/colony/managers/interfaces/{}",
            self.java_file()
        )
    }

    /// Le nombre de lignes du fichier (`wc -l`).
    pub fn java_lines(self) -> u32 {
        self.sheet().java_lines
    }

    /// Ce que le fichier déclare, relevé à la main.
    pub fn declared_java(self) -> usize {
        self.sheet().declared_java
    }

    /// Ce que la table de [`super::methods`] en déclare.
    pub fn declared(self) -> usize {
        methods::declares(self).count()
    }

    /// Qui l'implémente côté Java.
    pub fn implemented_by(self) -> Implemented {
        self.sheet().implemented_by
    }

    /// Qui en porte les règles ici.
    pub fn owner(self) -> Owner {
        match self.sheet().answered_by {
            Some(module) => Owner::Module(module),
            None => Owner::Chassis,
        }
    }

    /// L'interface mère, quand il y en a une.
    pub fn extends(self) -> Option<Iface> {
        self.sheet().extends
    }

    /// Combien de ses membres ont une réponse portée.
    pub fn answered(self) -> usize {
        wiring::answered(self)
    }

    /// Combien sont refusés nommément (le fil, la poignée d'entité).
    pub fn refused(self) -> usize {
        wiring::refused(self)
    }

    /// Combien n'ont ni réponse ni refus.
    pub fn open(self) -> usize {
        wiring::open(self)
    }

    /// Le verdict, dérivé des trois compteurs.
    pub fn state(self) -> State {
        if self.open() > 0 {
            State::Partial
        } else if self.refused() > 0 {
            State::WireOnly
        } else {
            State::Covered
        }
    }

    /// `true` quand l'interface est paramétrée (`<B extends ICommonBuilding, T>`).
    pub fn is_generic(self) -> bool {
        matches!(self, Iface::CommonStructures | Iface::RegisteredStructures)
    }

    /// `true` quand un gestionnaire Java l'implémente — donc quand le port peut
    /// désigner un module plutôt qu'un châssis.
    pub fn has_manager(self) -> bool {
        self.implemented_by().is_manager()
    }
}

/// Le total des lignes des dix-sept fichiers, mesuré : 1 909.
pub fn total_java_lines() -> u32 {
    Iface::ALL.iter().map(|iface| iface.java_lines()).sum()
}

/// Le total des membres déclarés par la table : 209.
pub fn total_declared() -> usize {
    methods::count()
}
