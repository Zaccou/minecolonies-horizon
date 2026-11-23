//! Les trente-six vérifications de la table, et ce qu'elles interdisent.
//!
//! Aucune ne demande le jeu, une ressource ou un fichier : les dix-sept fiches et
//! les 374 lignes des deux tables sont des constantes. Ce qui est testé ici n'est
//! donc pas un comportement, c'est une **correspondance** — et une correspondance
//! fausse est exactement ce qu'un catalogue de contrat peut produire de pire.
//!
//! Trois familles :
//!
//! 1. **la table dit ce que le Java dit** (tests 1 à 13) : les comptes par
//!    interface, les 1 909 lignes, les 209 membres, les 17 `default`, l'ordre de
//!    déclaration, les types de retour ;
//! 2. **la table de réponses ne ment pas** (14 à 20) : chaque réponse désigne un
//!    membre qui existe, aucun membre n'est répondu deux fois, et la comptabilité
//!    `répondu + refusé + ouvert = déclaré` tient sur les dix-sept ;
//! 3. **les deux règles portées et les raccords sont réels** (21 à 36) : les sept
//!    délégations ne bouclent pas, `offset_ticks` enveloppe comme Java, et les
//!    symboles cités existent bien dans les modules d'à côté (`SpawnResult`,
//!    `Settings`, `Book`, `Stats`).

use super::api::Iface::*;
use super::*;

// --- 1. La table dit ce que le Java dit -------------------------------------

#[test]
fn the_seventeen_interfaces_are_the_seventeen_files() {
    assert_eq!(COUNT, 17, "api/colony/managers/interfaces/ : 17 fichiers .java");
    assert_eq!(Iface::ALL.len(), COUNT);
    let mut files: Vec<&str> = Iface::ALL.iter().map(|iface| iface.java_file()).collect();
    files.sort_unstable();
    files.dedup();
    assert_eq!(files.len(), 17, "deux interfaces nomment le même fichier");
    for (index, iface) in Iface::ALL.iter().enumerate() {
        assert_eq!(iface.index(), index, "{} hors de l'ordre", iface.java_file());
        assert_eq!(
            iface.java_path(),
            format!("api/colony/managers/interfaces/{}", iface.java_file())
        );
    }
}

#[test]
fn the_line_counts_sum_to_the_measured_1909() {
    assert_eq!(total_java_lines(), 1909, "wc -l sur les 17 fichiers");
    assert_eq!(Iface::RaiderManager.java_lines(), 208);
    assert_eq!(Iface::RegisteredStructures.java_lines(), 286);
    assert_eq!(Iface::Reproduction.java_lines(), 16);
}

#[test]
fn each_sheet_sits_at_its_own_index_and_agrees_with_its_iface() {
    assert_eq!(SHEETS.len(), COUNT);
    for (index, sheet) in SHEETS.iter().enumerate() {
        assert_eq!(sheet.of.index(), index, "SHEETS hors de l'ordre");
        assert_eq!(sheet.of.java_lines(), sheet.java_lines);
        assert_eq!(sheet.of.declared_java(), sheet.declared_java);
    }
}

#[test]
fn the_table_declares_exactly_what_java_declares() {
    assert_eq!(METHOD_COUNT, 209, "191 abstraits + 17 default + 1 static");
    assert_eq!(METHODS.len(), METHOD_COUNT);
    assert_eq!(total_declared(), METHOD_COUNT);
    for iface in Iface::ALL {
        assert_eq!(
            iface.declared(),
            iface.declared_java(),
            "{} : la table et le relevé divergent",
            iface.java_file()
        );
    }
}

#[test]
fn every_member_sits_inside_its_file() {
    for method in METHODS {
        assert!(method.line > 0, "{} ligne 0", method.of.java_file());
        assert!(
            method.line <= method.of.java_lines(),
            "{}:{} dépasse le fichier",
            method.of.java_file(),
            method.line
        );
        assert!(!method.name.is_empty(), "{}:{} sans nom", method.of.java_file(), method.line);
        assert!(
            !method.name.ends_with(';'),
            "{}:{} garde son point-virgule",
            method.of.java_file(),
            method.line
        );
    }
}

#[test]
fn the_members_of_one_interface_are_in_declaration_order() {
    for iface in Iface::ALL {
        let lines: Vec<u32> = methods::declares(iface).map(|method| method.line).collect();
        let mut sorted = lines.clone();
        sorted.sort_unstable();
        assert_eq!(lines, sorted, "{} hors de l'ordre", iface.java_file());
    }
}

#[test]
fn no_two_members_share_a_line() {
    for (index, method) in METHODS.iter().enumerate() {
        for other in &METHODS[index + 1..] {
            assert!(
                !(method.of == other.of && method.line == other.line),
                "{}:{} est déclaré deux fois",
                method.of.java_file(),
                method.line
            );
        }
    }
}

#[test]
fn the_seventeen_defaults_and_the_one_static_are_marked() {
    let defaults = METHODS.iter().filter(|m| m.kind == Kind::Default).count();
    let statics = METHODS.iter().filter(|m| m.kind == Kind::Static).count();
    let abstracts = METHODS.iter().filter(|m| m.kind == Kind::Abstract).count();
    assert_eq!(defaults, 17);
    assert_eq!(statics, 1);
    assert_eq!(abstracts, 191);
    assert_eq!(
        methods::at(Statistics, 105).map(|m| m.kind),
        Some(Kind::Static),
        "IStatisticsManager.aggregateStats est la seule règle sans instance"
    );
    assert_eq!(
        methods::at(Travelling, 20).map(|m| m.kind),
        Some(Kind::Default),
        "ITravellingManager.java:20-23"
    );
}

#[test]
fn every_return_type_is_one_java_spells() {
    let primitives = ["void", "boolean", "int", "float", "double"];
    for method in METHODS {
        let java = method.returns.java();
        assert!(!java.is_empty());
        let looks_like_a_type = java
            .chars()
            .next()
            .map(|first| first.is_ascii_uppercase())
            .unwrap_or(false);
        assert!(
            primitives.contains(&java) || looks_like_a_type,
            "{}:{} rend `{java}`",
            method.of.java_file(),
            method.line
        );
        if method.kind == Kind::Static {
            assert!(method.returns.is_void(), "le seul static rend void");
        }
    }
    assert_eq!(
        METHODS.iter().filter(|m| m.returns == Returns::Float).count(),
        1,
        "IAnimalDataView.java:38 getCombatCooldown"
    );
    assert_eq!(
        METHODS.iter().filter(|m| m.returns == Returns::Double).count(),
        2,
        "ICitizenManager.java:102 et IRaiderManager.java:150"
    );
}

#[test]
fn a_member_is_found_by_name_and_its_overloads_are_counted() {
    assert_eq!(methods::overloads(CommonStructures, "getBestBuilding"), 4);
    assert_eq!(methods::overloads(Travelling, "isTravelling"), 3);
    assert_eq!(methods::overloads(CitizenManager, "spawnOrCreateCitizen"), 3);
    assert_eq!(methods::overloads(RegisteredStructures, "getMatchingBuildingExtension"), 2);
    assert_eq!(methods::overloads(CitizenManager, "setMaxCitizens"), 1);
    assert!(methods::find(RaiderManager, "raiderEvent").is_some());
    assert!(methods::find(RaiderManager, "makeItRain").is_none());
}

#[test]
fn the_two_generic_interfaces_are_the_two_java_parameterises() {
    for iface in Iface::ALL {
        let is_generic = matches!(iface, CommonStructures | RegisteredStructures);
        assert_eq!(iface.is_generic(), is_generic, "{}", iface.java_file());
    }
}

#[test]
fn the_two_sheets_without_an_owner_are_the_two_java_does_not_implement_with_a_manager() {
    for iface in Iface::ALL {
        assert_eq!(
            iface.has_manager(),
            !iface.owner().is_chassis(),
            "{} : un gestionnaire Java ou un module, jamais l'un sans l'autre",
            iface.java_file()
        );
    }
    let chassis: Vec<Iface> = Iface::ALL
        .iter()
        .copied()
        .filter(|iface| iface.owner().is_chassis())
        .collect();
    assert_eq!(
        chassis,
        [AnimalData, ManagedAnimal],
        "AnimalDataView.java:13 (vue) et CavalryHorseEntity.java:83 (entité)"
    );
    assert_eq!(
        Iface::ALL.iter().filter(|iface| iface.has_manager()).count(),
        15
    );
    assert!(matches!(
        AnimalData.implemented_by(),
        Implemented::Outside { file, at: 13 } if file.contains("AnimalDataView")
    ));
    assert!(matches!(
        ManagedAnimal.implemented_by(),
        Implemented::Outside { file, at: 83 } if file.contains("CavalryHorseEntity")
    ));
}

#[test]
fn the_fifteen_manager_interfaces_name_a_class_under_core_colony() {
    for iface in Iface::ALL {
        if let Implemented::Manager { file, at } = iface.implemented_by() {
            assert!(file.starts_with("core/colony/"), "{file}");
            assert!(file.ends_with(".java"), "{file}");
            assert!(at > 0, "{}: pas de ligne", iface.java_file());
        }
    }
    assert_eq!(
        RaiderManager.implemented_by().file(),
        "core/colony/events/raid/RaidManager.java",
        "le raid est le seul gestionnaire hors de core/colony/managers/"
    );
    assert_eq!(EntityManager.implemented_by().at(), 59);
    assert_eq!(
        CommonStructures.implemented_by().file(),
        RegisteredStructures.implemented_by().file(),
        "ICommon n'a pas de classe à son nom : c'est IRegistered qui l'implémente"
    );
}

// --- 2. La table de réponses ne ment pas ------------------------------------

#[test]
fn every_answer_names_a_member_that_exists() {
    for answer in ANSWERS {
        assert!(
            methods::at(answer.of, answer.line).is_some(),
            "{}:{} n'est déclaré par personne",
            answer.of.java_file(),
            answer.line
        );
        assert!(
            !answer.home.symbol().is_empty(),
            "{}:{} a une réponse vide",
            answer.of.java_file(),
            answer.line
        );
    }
}

#[test]
fn no_member_is_answered_twice() {
    for (index, answer) in ANSWERS.iter().enumerate() {
        for other in &ANSWERS[index + 1..] {
            assert!(
                !(answer.of == other.of && answer.line == other.line),
                "{}:{} a deux réponses",
                answer.of.java_file(),
                answer.line
            );
        }
    }
}

#[test]
fn the_answer_table_is_the_165_the_report_counts() {
    assert_eq!(ANSWER_COUNT, 165, "155 réponses + 10 refus");
    assert_eq!(ANSWERS.len(), ANSWER_COUNT);
    assert_eq!(wiring::total_answered(), 155);
    assert_eq!(wiring::total_refused(), 10);
    assert_eq!(wiring::total_open(), 44);
    assert_eq!(
        wiring::total_answered() + wiring::total_refused() + wiring::total_open(),
        METHODS.len(),
        "rien ne se perd entre les 209 membres"
    );
}

#[test]
fn the_accounting_holds_interface_by_interface() {
    for iface in Iface::ALL {
        assert_eq!(
            iface.answered() + iface.refused() + iface.open(),
            iface.declared(),
            "{}",
            iface.java_file()
        );
        assert_eq!(
            iface.open(),
            iface.declared() - iface.answered() - iface.refused()
        );
    }
}

#[test]
fn the_six_covered_interfaces_are_whole_and_the_rest_are_not() {
    let covered: Vec<Iface> = Iface::ALL
        .iter()
        .copied()
        .filter(|iface| iface.state() == State::Covered)
        .collect();
    assert_eq!(
        covered,
        [EventManager, EventStructure, GraveManager, Reproduction, Travelling, Visitor]
    );
    for iface in &covered {
        assert_eq!(iface.answered(), iface.declared());
        assert_eq!(iface.refused(), 0);
    }
    assert_eq!(
        Iface::ALL
            .iter()
            .filter(|iface| iface.state() == State::WireOnly)
            .count(),
        3,
        "AnimalData, ColonyPackage, EventDescription : tout compté, rien d'ouvert"
    );
    assert_eq!(
        Iface::ALL
            .iter()
            .filter(|iface| iface.state() == State::Partial)
            .count(),
        8
    );
    // Les trois « couverts sauf le fil » n'ont aucun membre ouvert.
    for iface in [AnimalData, ColonyPackage, EventDescription] {
        assert_eq!(iface.open(), 0);
        assert!(iface.refused() > 0);
    }
}

#[test]
fn summon_returns_the_module_that_owns_the_rules() {
    assert_eq!(summon(Travelling), Ok("crate::manager_06::travelling"));
    assert_eq!(summon(Statistics), Ok("crate::advancements::stats"));
    assert_eq!(summon(EntityManager), Ok("crate::manager_04::citizens"));
    assert_eq!(summon(GraveManager), Ok("crate::manager_05::graves"));
    assert_eq!(EntityManager.sheet().also_answered_by, Some("crate::manager_07::visitors"));
}

#[test]
fn summon_refuses_the_two_interfaces_without_a_chassis() {
    assert_eq!(
        summon(ManagedAnimal),
        Err(Refusal::NoOwner { of: ManagedAnimal })
    );
    assert_eq!(summon(AnimalData), Err(Refusal::NoOwner { of: AnimalData }));
    assert_eq!(Refusal::NoOwner { of: ManagedAnimal }.iface(), ManagedAnimal);
}

#[test]
fn asking_a_member_renders_the_symbol_that_answers_it() {
    let answer = ask(CitizenManager, "getMaxCitizens").expect("ICitizenManager.java:88 est porté");
    assert_eq!(answer.home, Home::Elsewhere("manager_04::citizens::Manager::max"));
    assert_eq!(answer.name(), "getMaxCitizens");
    assert_eq!(answer.line, 88);
    assert!(answer.home.answers());
    assert_eq!(
        ask(Travelling, "recallAllTravellingCitizens").map(|answer| answer.home),
        Ok(Home::Elsewhere("manager_06::travelling::Book::recall"))
    );
}

#[test]
fn asking_a_name_no_interface_declares_is_refused_not_guessed() {
    assert_eq!(
        ask(RaiderManager, "makeItRain"),
        Err(Refusal::NotDeclared { of: RaiderManager })
    );
    assert_eq!(
        ask(Visitor, "getVisitorOfEveryColony"),
        Err(Refusal::NotDeclared { of: Visitor })
    );
}

#[test]
fn asking_a_declared_member_with_no_home_says_so() {
    assert_eq!(
        ask(RaiderManager, "getRandomBuilding"),
        Err(Refusal::NoAnswer { of: RaiderManager }),
        "IRaiderManager.java:143 : le tirage n'est pas porté"
    );
    assert_eq!(
        ask(CommonStructures, "getColony"),
        Err(Refusal::NoAnswer { of: CommonStructures }),
        "ICommonRegisteredStructureManager.java:247"
    );
    assert!(answer_at(CommonStructures, 247).is_none());
}

#[test]
fn asking_a_refused_member_hands_back_the_reason() {
    assert_eq!(
        ask(Statistics, "serialize"),
        Err(Refusal::Refused { of: Statistics, why: WIRE })
    );
    assert_eq!(
        ask(ManagedAnimal, "getColonyIdAccessor"),
        Err(Refusal::Refused { of: ManagedAnimal, why: HANDLE })
    );
    assert_eq!(
        ask(ManagedAnimal, "getEntity"),
        Err(Refusal::Refused { of: ManagedAnimal, why: ENTITY })
    );
    assert_eq!(
        ask(ColonyPackage, "sendColonyViewPackets"),
        Err(Refusal::Refused { of: ColonyPackage, why: WIRE })
    );
}

#[test]
fn every_refusal_is_namespaced_and_no_two_share_a_name() {
    let names = [
        Refusal::NotDeclared { of: Visitor }.name(),
        Refusal::NoAnswer { of: Visitor }.name(),
        Refusal::Refused { of: Visitor, why: WIRE }.name(),
        Refusal::NoOwner { of: Visitor }.name(),
    ];
    for (index, name) in names.iter().enumerate() {
        assert!(name.starts_with("manager_views.refusal."), "{name}");
        for other in &names[index + 1..] {
            assert_ne!(name, other, "deux refus partagent un nom");
        }
    }
}

// --- 3. Les deux règles portées, et les raccords ----------------------------

#[test]
fn the_seven_delegations_are_the_seven_defaults_that_only_forward() {
    assert_eq!(DELEGATIONS.len(), 7);
    let defaults: Vec<(Iface, u32)> = METHODS
        .iter()
        .filter(|method| method.kind == Kind::Default)
        .map(|method| (method.of, method.line))
        .collect();
    for row in DELEGATIONS {
        assert!(
            defaults.contains(&(row.of, row.line)),
            "{}:{} n'est pas un default",
            row.of.java_file(),
            row.line
        );
    }
    assert_eq!(
        DELEGATIONS
            .iter()
            .filter(|row| row.of == Travelling)
            .count(),
        5,
        "ITravellingManager.java:20, :31, :50, :73, :98"
    );
    assert_eq!(
        DELEGATIONS
            .iter()
            .filter(|row| row.of == CitizenManager)
            .count(),
        2,
        "ICitizenManager.java:31, :44"
    );
}

#[test]
fn no_delegation_points_at_another_default() {
    for row in DELEGATIONS {
        let target = row.target().expect("la cible est déclarée");
        assert_eq!(target.name, row.name);
        assert_ne!(
            target.kind,
            Kind::Default,
            "{}:{} renvoie à un default : une chaîne",
            row.of.java_file(),
            row.line
        );
        assert_ne!(target.line, row.line, "un default qui se renvoie à lui-même");
        // Une seule surcharge sans corps porte ce nom : sinon `target()` choisit
        // au hasard entre deux règles.
        assert_eq!(
            methods::declares(row.to)
                .filter(|method| method.name == row.name && method.kind != Kind::Default)
                .count(),
            1,
            "{} est ambigu dans {}",
            row.name,
            row.to.java_file()
        );
    }
    // Les cinq de `ITravellingManager` visent la surcharge `int` du même contrat.
    assert!(
        DELEGATIONS
            .iter()
            .filter(|row| row.of == Travelling)
            .all(|row| row.to == Travelling)
    );
    // Les deux de `ICitizenManager` traversent le contrat `IEntityManager`.
    assert!(
        DELEGATIONS
            .iter()
            .filter(|row| row.of == CitizenManager)
            .all(|row| row.to == EntityManager)
    );
    let first_travelling = delegation(Travelling, 20).expect("ITravellingManager.java:20");
    assert_eq!(first_travelling.name, "isTravelling");
    assert_eq!(
        first_travelling.target().map(|method| method.line),
        Some(42),
        "ITravellingManager.java:42 porte le corps"
    );
    let crossing = delegation(CitizenManager, 31).expect("ICitizenManager.java:31");
    assert_eq!(
        crossing.target().map(|method| method.line),
        Some(84),
        "IEntityManager.java:84 : la cible est dans l'autre contrat"
    );
    assert!(delegation(Travelling, 42).is_none(), ":42 est abstrait");
}

#[test]
fn the_ten_other_defaults_carry_a_body_and_are_not_delegations() {
    let defaults = METHODS
        .iter()
        .filter(|method| method.kind == Kind::Default)
        .count();
    let forwarding = METHODS
        .iter()
        .filter(|method| method.kind == Kind::Default)
        .filter(|method| delegation(method.of, method.line).is_some())
        .count();
    assert_eq!(defaults, 17);
    assert_eq!(forwarding, 7);
    assert_eq!(defaults - forwarding, 10, "neuf bâtiments, plus getOffsetTicks");
    assert!(delegation(ManagedAnimal, 66).is_none());
    assert_eq!(
        ask(ManagedAnimal, "getOffsetTicks").map(|answer| answer.home),
        Ok(Home::Here("manager_views::offset_ticks"))
    );
}

#[test]
fn offset_ticks_is_the_formula_of_imanagedanimal() {
    assert_eq!(
        OFFSET_TICK_MULTIPLIER, 7,
        "{}",
        OFFSET_TICK_MULTIPLIER_SOURCE
    );
    assert_eq!(offset_ticks(0, 0), 0);
    assert_eq!(offset_ticks(100, 0), 100);
    assert_eq!(offset_ticks(0, 3), 21, "IManagedAnimal.java:66-69");
    assert_eq!(offset_ticks(41, 3), 62);
}

#[test]
fn offset_ticks_wraps_like_java_instead_of_panicking() {
    assert_eq!(offset_ticks(i32::MAX, 0), i32::MAX);
    assert_eq!(offset_ticks(i32::MAX, 3), i32::MAX.wrapping_add(21));
    assert_eq!(offset_ticks(0, -1), -7);
}

#[test]
fn the_raid_spawn_result_returned_is_the_one_manager_03_already_holds() {
    use crate::manager_03::raid::SpawnResult;
    let names = [
        SpawnResult::Success,
        SpawnResult::TooSmall,
        SpawnResult::CannotRaid,
        SpawnResult::NoSpawnPoint,
        SpawnResult::Error,
    ]
    .map(SpawnResult::name);
    assert_eq!(names.len(), 5, "IRaiderManager.java:18-25, cinq valeurs");
    assert_eq!(names[0], "raid.spawn.success");
    assert_eq!(
        methods::find(RaiderManager, "raiderEvent").map(|method| method.returns),
        Some(Returns::Object("RaidSpawnResult")),
        "IRaiderManager.java:74"
    );
}

#[test]
fn the_raid_settings_record_keeps_javas_five_fields_and_the_default() {
    use crate::manager_03::raid::Settings;
    // `RaidSettings.defaultRaidSettings()` (`IRaiderManager.java:203-206`) :
    // `new RaidSettings(false, null, true, null, null)`.
    let java_default = Settings {
        forced: false,
        raid_type: None,
        allow_ships: true,
        raider_amount: None,
        location: None,
    };
    assert!(!java_default.forced);
    assert!(java_default.allow_ships, "les navires sont permis par défaut (:205)");
    assert!(java_default.raid_type.is_none());
    assert!(java_default.raider_amount.is_none());
    assert!(java_default.location.is_none());
    assert_eq!(
        methods::find(RaiderManager, "setRaidNextNight").map(|method| method.returns),
        Some(Returns::Void),
        "IRaiderManager.java:53, un `null` accepté pour annuler"
    );
}

#[test]
fn the_travelling_manager_is_five_doors_on_one_rule_and_the_book_holds_it() {
    use crate::manager_06::travelling::Book;
    let book = Book::new();
    assert!(!book.is_travelling(7));
    assert_eq!(book.target_for(7), None);
    assert_eq!(methods::overloads(Travelling, "isTravelling"), 3);
    assert_eq!(wiring::answered(Travelling), 10);
    assert_eq!(Travelling.state(), State::Covered);
}

#[test]
fn the_statistics_manager_is_the_one_advancements_already_counts() {
    use crate::advancements::stats::{BIRTH, Stats};
    let mut stats = Stats::new();
    assert!(stats.increment(BIRTH, 3).is_ok());
    assert!(stats.increment(BIRTH, 3).is_ok());
    assert_eq!(stats.total(BIRTH), 2, "IStatisticsManager.java:40");
    assert_eq!(stats.in_period(BIRTH, 3, 3), 2, "IStatisticsManager.java:49");
    assert_eq!(wiring::answered(Statistics), 9);
    assert_eq!(
        ask(Statistics, "getStatEntries"),
        Err(Refusal::NoAnswer { of: Statistics }),
        ":91 rend la carte jour par jour, que `Stats` ne laisse pas sortir"
    );
}

#[test]
fn the_eight_names_the_brief_counted_as_seven_are_these() {
    assert_eq!(NAMES_MENTIONED.len(), 8, "mesuré le 23/11/2026 sur src/");
    assert_eq!(
        NAMES_MENTIONED,
        [
            CitizenManager,
            ColonyPackage,
            CommonStructures,
            EventManager,
            ManagedAnimal,
            RaiderManager,
            RegisteredStructures,
            Statistics
        ]
    );
    // Les trois portés à 100 % que `src/` ne nomme nulle part.
    for iface in [EventStructure, Travelling, Reproduction] {
        assert!(!NAMES_MENTIONED.contains(&iface), "{}", iface.java_file());
        assert_eq!(iface.state(), State::Covered);
    }
    // Et celle qui est nommée neuf fois sans que la moitié de ses membres suive.
    assert!(NAMES_MENTIONED.contains(&CommonStructures));
    assert_eq!(CommonStructures.state(), State::Partial);
    assert_eq!(CommonStructures.answered(), 7);
}

#[test]
fn the_three_verdicts_partition_the_209_members() {
    let mut interfaces = 0;
    let mut members = 0;
    for state in [State::Covered, State::WireOnly, State::Partial] {
        let of_state: Vec<Iface> = Iface::ALL
            .iter()
            .copied()
            .filter(|iface| iface.state() == state)
            .collect();
        let count: usize = of_state.iter().map(|iface| iface.declared()).sum();
        interfaces += of_state.len();
        members += count;
        match state {
            // Les trois chiffres du tableau de `mod.rs`, relus dans la table.
            State::Covered => {
                assert_eq!(of_state.len(), 6, "6 interfaces couvertes");
                assert_eq!(count, 39);
            }
            State::WireOnly => {
                assert_eq!(of_state.len(), 3);
                assert_eq!(count, 21, "4 + 14 + 3");
            }
            State::Partial => {
                assert_eq!(of_state.len(), 8);
                assert_eq!(count, 149);
            }
        }
    }
    assert_eq!(interfaces, COUNT);
    assert_eq!(members, METHODS.len());
}

#[test]
fn every_static_label_of_the_module_reads_as_its_java() {
    assert_eq!(Kind::Abstract.java(), "");
    assert_eq!(Kind::Default.java(), "default");
    assert_eq!(Kind::Static.java(), "static");
    assert_eq!(Returns::Void.java(), "void");
    assert_eq!(Returns::Bool.java(), "boolean");
    assert_eq!(Returns::Int.java(), "int");
    assert_eq!(Returns::Float.java(), "float");
    assert_eq!(Returns::Double.java(), "double");
    assert_eq!(Returns::Object("ICitizenData").java(), "ICitizenData");
    assert!(Returns::Void.is_void());
    assert!(!Returns::Int.is_void());
    assert_eq!(Owner::Chassis.name(), "chassis");
    assert_eq!(Owner::Module("crate::manager_03::raid").name(), "crate::manager_03::raid");
    assert_eq!(State::Covered.name(), "couvert");
    assert_eq!(State::WireOnly.name(), "couvert sauf le fil");
    assert_eq!(State::Partial.name(), "partiel");
    let grave = methods::at(GraveManager, 70).expect("IGraveManager.java:70");
    assert_eq!(grave.cite(), "IGraveManager.java:70");
    assert_eq!(grave.returns, Returns::Object("BlockPos"));
    assert_eq!(Home::Refused(WIRE).symbol(), WIRE);
    assert!(!Home::Refused(WIRE).answers());
    assert!(Home::Here(DELEGATION).answers());
}
