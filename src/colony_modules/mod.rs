//! Les **contrats** de conteneur et de registre : ranger un module par sa clé, le
//! retrouver, et refuser par un nom quand la clé ne dit rien.
//!
//! Java, cinq dossiers, **9 fichiers, 486 lignes** :
//!
//! | Dossier | Fichiers | Lignes |
//! | --- | ---: | ---: |
//! | `api/colony/modules/` | 2 | 267 |
//! | `api/colony/buildingextensions/modules/` | 1 | 16 |
//! | `api/colony/buildings/modules/stat/` | 1 | 17 |
//! | `api/colony/interactionhandling/registry/` | 2 | 113 |
//! | `api/entity/ai/statemachine/transitions/` | 3 | 73 |
//!
//! | Fichier | Question |
//! | --- | --- |
//! | [`container`] | ranger un module, le retrouver par clé ou par famille, refuser un doublon |
//! | [`building_container`] | côté hutte : la clé, l'identifiant d'exécution, la table du genre |
//! | [`stat`] | la statistique qu'un module déclare, et le pli que l'appelant fait dessus |
//! | [`interaction`] | sept clés de réponse, six classes, et ce qu'une clé inconnue devient |
//! | [`transition`] | ce qu'une transition répond, ce qu'un événement ajoute, ce qu'il retire |
//!
//! **Pas une seconde hiérarchie.** `crate::building::Building::attach_module` refuse déjà
//! un doublon par clé, `crate::building::behaviour::modules` porte les 157 producteurs et
//! les 54 lignes d'attachement, `crate::colony_buildings` porte ce que chaque module range,
//! `crate::ai::state` porte la machine. Ce module ajoute les quatre choses que ces tables
//! ne peuvent pas dire : l'ordre est une règle, la clé et l'identifiant d'exécution sont
//! deux choses, un refus a un nom là où Java rend `null` ou lève, et le registre
//! d'interactions n'existait pas.
//!
//! **Aucune API du SDK n'est appelée** : pas de monde, pas d'horloge, pas de fichier. Les
//! manques mesurés sont dans `MANQUANT.md`, les quatre prémisses fausses dans `RAPPORT.md`.

pub mod building_container;
pub mod container;
pub mod interaction;
pub mod minimum_stock;
pub mod stat;
pub mod transition;

/// Une classe Java de cette tranche, et où elle est portée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassEntry {
    /// Le chemin Java, sous `src/main/java/com/minecolonies/`.
    pub java: &'static str,
    /// Le nombre de lignes du fichier, compté.
    pub lines: usize,
    /// L'élément Rust qui la porte : `module::Item`.
    pub ported_as: &'static str,
}

/// Les **neuf** classes de la tranche, une ligne chacune.
pub const CLASSES: &[ClassEntry] = &[
    ClassEntry { java: "api/colony/modules/IModuleContainer.java", lines: 226,
                 ported_as: "container::Container" },
    ClassEntry { java: "api/colony/modules/IBuildingModuleContainer.java", lines: 41,
                 ported_as: "building_container::BuildingContainer" },
    ClassEntry { java: "api/colony/buildingextensions/modules/IBuildingExtensionModule.java", lines: 16,
                 ported_as: "container::ExtensionModule" },
    ClassEntry { java: "api/colony/buildings/modules/stat/IStat.java", lines: 17,
                 ported_as: "stat::Stat" },
    ClassEntry { java: "api/colony/interactionhandling/registry/InteractionResponseHandlerEntry.java",
                 lines: 83, ported_as: "interaction::Entry" },
    ClassEntry { java: "api/colony/interactionhandling/registry/IInteractionResponseHandlerDataManager.java",
                 lines: 30, ported_as: "interaction::Registry::create_from" },
    ClassEntry { java: "api/entity/ai/statemachine/transitions/IStateMachineTransition.java", lines: 40,
                 ported_as: "transition::state_of" },
    ClassEntry { java: "api/entity/ai/statemachine/transitions/IStateMachineEvent.java", lines: 17,
                 ported_as: "transition::EventType" },
    ClassEntry { java: "api/entity/ai/statemachine/transitions/IStateMachineOneTimeEvent.java", lines: 16,
                 ported_as: "transition::Removal" },
];

/// Les cinq dossiers sources : (chemin, fichiers, lignes).
pub const SOURCES: &[(&str, usize, usize)] = &[
    ("api/colony/modules/", 2, 267),
    ("api/colony/buildingextensions/modules/", 1, 16),
    ("api/colony/buildings/modules/stat/", 1, 17),
    ("api/colony/interactionhandling/registry/", 2, 113),
    ("api/entity/ai/statemachine/transitions/", 3, 73),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_classes_and_four_hundred_and_eighty_six_lines() {
        assert_eq!(CLASSES.len(), 9);
        assert_eq!(CLASSES.iter().map(|entry| entry.lines).sum::<usize>(), 486);
        assert_eq!(SOURCES.len(), 5);
        assert_eq!(SOURCES.iter().map(|(_, files, _)| files).sum::<usize>(), 9);
        assert_eq!(SOURCES.iter().map(|(_, _, lines)| lines).sum::<usize>(), 486);
    }

    #[test]
    fn every_class_has_its_own_entry_and_a_real_home() {
        // Le test qui compte : chaque classe du Java a son entrée, ou une ligne de
        // RAPPORT.md qui dit pourquoi elle n'en a pas. Les neuf en ont une.
        let mut homes: Vec<&str> = CLASSES.iter().map(|entry| entry.ported_as).collect();
        homes.sort_unstable();
        homes.dedup();
        assert_eq!(homes.len(), 9, "deux classes se partagent une entrée");
        let modules = ["container", "building_container", "interaction", "stat", "transition"];
        for entry in CLASSES {
            let module = entry.ported_as.split("::").next().expect("un module");
            assert!(modules.contains(&module), "{} : {module} n'est pas un fichier", entry.java);
            assert!(entry.java.ends_with(".java") && entry.lines > 0);
        }
    }

    #[test]
    fn the_lines_of_each_source_directory_add_up_to_the_class_table() {
        for &(directory, files, lines) in SOURCES {
            let counted: Vec<&ClassEntry> = CLASSES
                .iter()
                .filter(|entry| entry.java.starts_with(directory))
                .collect();
            assert_eq!(counted.len(), files, "{directory}");
            assert_eq!(counted.iter().map(|entry| entry.lines).sum::<usize>(), lines, "{directory}");
        }
    }
}
