//! Les tests de la tranche camps.
//!
//! Deux familles : ceux qui tiennent **la jointure** (chaque cellule a ses deux
//! types, ses deux fichiers, son maillage, son œuf, et les trois modules
//! s'accordent), et ceux qui tiennent **le côté camp** (les stats, l'absence de
//! despawn, la boîte, les dégâts).
//!
//! Aucun test ne lit un fichier : tout ce que ce module affirme est compilé.
//! Un test qui aurait besoin du disque testerait l'arbre Java, pas le port.

use super::camp::*;
use super::peuples::*;
use crate::ai::facts::Pos;
use crate::entity_mobs::stats::{apply_variant, InitStats, Variant};
use crate::entity_mobs::types::{from_path, Delay, KINDS, Role, Stock};
use crate::entity_mobs_behaviour::walk::CampMemory;
use crate::entity_mobs_behaviour::Walk;
use crate::raider_models::from_layer;

use super::{CELLULES, CLASSES_JAVA};

/// Une cellule, en clair.
fn t(peuple: Peuple, classe: Classe) -> Troupe {
    Troupe { peuple, classe }
}

/// Compare deux flottants de stats au millionième : les valeurs sont des
/// dixièmes et des multiples de 0,25, donc exactes ; la tolérance est là pour
/// qu'un `0.30000000000000004` ne fasse pas tomber le test.
fn proche(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn assert_stats(stats: InitStats, vie: f64, armure: f64, degats: f64) {
    assert!(proche(stats.max_health, vie), "vie {} != {}", stats.max_health, vie);
    assert!(proche(stats.armor, armure), "armure {} != {}", stats.armor, armure);
    assert!(
        proche(stats.attack_damage, degats),
        "dégâts {} != {}",
        stats.attack_damage,
        degats
    );
}

// ---------------------------------------------------------------------------
// 1. La clé (peuple, classe) et ses 36 types
// ---------------------------------------------------------------------------

#[test]
fn six_peoples_three_classes_eighteen_cells() {
    assert_eq!(Peuple::TOUS.len(), 6);
    assert_eq!(Classe::TOUTES.len(), 3);
    assert_eq!(Troupe::tous().count(), CELLULES);
    assert_eq!(CELLULES * 2, CLASSES_JAVA);
}

#[test]
fn every_cell_resolves_on_both_sides() {
    for troupe in Troupe::tous() {
        for cote in Cote::TOUS {
            let kind = troupe
                .kind(cote)
                .unwrap_or_else(|refus| panic!("{} / {:?} : {refus}", troupe.nom_base(), cote));
            assert_eq!(kind.camp, cote == Cote::Camp, "{}", kind.path);
        }
    }
    // 36 résolutions, aucune erreur : c'est ce que le `Result` protège.
    let total: usize = Troupe::tous()
        .map(|troupe| {
            Cote::TOUS
                .iter()
                .filter(|cote| troupe.kind(**cote).is_ok())
                .count()
        })
        .sum();
    assert_eq!(total, CLASSES_JAVA);
}

#[test]
fn the_camp_path_is_the_raid_path_prefixed() {
    for troupe in Troupe::tous() {
        let raid = troupe.kind(Cote::Raid).expect("raid");
        let camp = troupe.kind(Cote::Camp).expect("camp");
        assert_eq!(troupe.chemin(Cote::Raid), raid.path);
        assert_eq!(
            camp.path,
            format!("camp{}", raid.path),
            "l'exception est dans EntityInitializer.java:255-361"
        );
        assert_eq!(troupe.chemin(Cote::Camp), camp.path);
    }
}

#[test]
fn every_kind_reports_the_expected_stock() {
    for troupe in Troupe::tous() {
        for cote in Cote::TOUS {
            assert_eq!(
                troupe.kind(cote).expect("kind").stock,
                troupe.peuple.stock(),
                "{} / {:?}",
                troupe.nom_base(),
                cote
            );
        }
    }
}

#[test]
fn the_two_sides_agree_on_the_role() {
    for troupe in Troupe::tous() {
        let raid = troupe.kind(Cote::Raid).expect("raid");
        let camp = troupe.kind(Cote::Camp).expect("camp");
        assert_eq!(raid.role, camp.role, "{}", troupe.nom_base());
        assert_eq!(troupe.role().expect("role"), raid.role);
    }
}

#[test]
fn the_amazon_fighter_is_a_spearman_not_a_melee() {
    let spearman = t(Peuple::Amazons, Classe::Combattant);
    assert_eq!(spearman.role().expect("role"), Role::Spearman);
    // Et c'est un tirant : `ISpearmanMobEntity extends IRangedMobEntity`.
    assert!(spearman.kind(Cote::Raid).expect("raid").ranged());
    // Les cinq autres combattants sont des corps-à-corps.
    for peuple in Peuple::TOUS {
        if peuple == Peuple::Amazons {
            continue;
        }
        assert_eq!(
            t(peuple, Classe::Combattant).role().expect("role"),
            Role::Melee,
            "{}",
            peuple.libelle()
        );
    }
}

#[test]
fn the_api_package_is_not_the_core_folder_for_two_peoples() {
    let mut differents = 0;
    for peuple in Peuple::TOUS {
        if peuple.paquet_api() != peuple.dossier() {
            differents += 1;
        }
    }
    assert_eq!(differents, 2, "drownedpirates et norsemen");
    assert_eq!(Peuple::DrownedPirates.paquet_api(), "drownedpirate");
    assert_eq!(Peuple::Norsemen.paquet_api(), "vikings");
    for peuple in Peuple::TOUS {
        assert!(!peuple.paquet_api().is_empty());
        assert!(peuple.source_stats_de_camp().contains(peuple.paquet_api()));
    }
}

// ---------------------------------------------------------------------------
// 2. Les 36 fichiers de classe
// ---------------------------------------------------------------------------

#[test]
fn every_file_is_distinct_and_carries_a_line_span() {
    let mut vus: Vec<&str> = Vec::new();
    for f in FICHIERS.iter() {
        for cote in Cote::TOUS {
            let fichier = f.pour(cote);
            assert!(
                fichier.contains(".java:") && fichier.contains('-'),
                "{fichier} n'a pas de plage"
            );
            assert!(!vus.contains(&fichier), "{fichier} est en double");
            vus.push(fichier);
        }
    }
    assert_eq!(vus.len(), CLASSES_JAVA);
}

#[test]
fn every_file_matches_its_people_folder() {
    for f in FICHIERS.iter() {
        for cote in Cote::TOUS {
            assert!(
                f.pour(cote).starts_with(&format!("{}/{}", cote.dossier(), f.peuple.dossier())),
                "{} n'est pas dans {}",
                f.pour(cote),
                f.peuple.dossier()
            );
        }
    }
}

#[test]
fn every_file_names_the_class_the_table_declares() {
    for troupe in Troupe::tous() {
        let fichiers = troupe.fichiers().expect("fichiers");
        for cote in Cote::TOUS {
            let kind = troupe.kind(cote).expect("kind");
            let attendu = format!("{}.java", kind.java_class);
            assert!(
                fichiers.pour(cote).contains(&attendu),
                "{} ne nomme pas {attendu}",
                fichiers.pour(cote)
            );
        }
    }
}

#[test]
fn the_two_files_of_a_cell_differ_by_their_folder_and_suffix() {
    // La classe de camp est la classe de raid privée de `Raider`
    // (`EntityShieldmaiden` contre `EntityShieldmaidenRaider`) : le port ne le
    // suppose pas, il lit `Kind::java_class`, et ce test vérifie que la
    // supposition inverse ne serait pas vraie non plus.
    for troupe in Troupe::tous() {
        let fichiers = troupe.fichiers().expect("fichiers");
        assert_ne!(fichiers.raid, fichiers.camp, "{}", troupe.nom_base());
        assert!(fichiers.pour(Cote::Raid).contains("Raider.java"));
        assert!(!fichiers.pour(Cote::Camp).contains("Raider.java"));
    }
}

#[test]
fn fichier_row_order_is_the_key_order() {
    let ordre: Vec<&str> = FICHIERS.iter().map(|f| f.peuple.dossier()).collect();
    let mut trie = ordre.clone();
    trie.sort_unstable();
    trie.dedup();
    assert_eq!(trie.len(), 6);
    // Trois lignes par peuple, dans l'ordre Chef, Combattant, Archer.
    for (index, f) in FICHIERS.iter().enumerate() {
        assert_eq!(f.classe, Classe::TOUTES[index % 3]);
        assert_eq!(f.peuple, Peuple::TOUS[index / 3]);
    }
}

// ---------------------------------------------------------------------------
// 3. Le maillage
// ---------------------------------------------------------------------------

#[test]
fn nine_cells_have_a_model_and_nine_do_not() {
    let avec = Troupe::tous().filter(|t| t.modele().is_some()).count();
    let sans = Troupe::tous().filter(|t| t.modele().is_none()).count();
    assert_eq!((avec, sans), (9, 9));
    // Les trois peuples non modélisés sont exactement ceux qui n'ont pas de
    // fichier dans `core/client/model/raiders/`.
    for peuple in [Peuple::Barbarians, Peuple::Pirates, Peuple::DrownedPirates] {
        for classe in Classe::TOUTES {
            assert!(t(peuple, classe).modele().is_none(), "{}", peuple.libelle());
        }
    }
}

#[test]
fn the_nine_models_resolve_in_raider_models() {
    for troupe in Troupe::tous() {
        if let Some(couche) = troupe.couche() {
            let modele = from_layer(couche)
                .unwrap_or_else(|| panic!("{couche} n'existe pas dans raider_models"));
            assert_eq!(modele.layer, couche);
            assert_eq!(Some(modele), troupe.modele());
        } else {
            assert!(troupe.modele().is_none());
        }
    }
}

#[test]
fn three_peoples_have_a_mesh() {
    // Les maillages sont rangés par base (`Amazon`, `Egyptian`, `Norsemen`) et
    // les trois peuples modélisés sont exactement ceux de ces trois bases.
    let avec_maillage: Vec<&str> = Peuple::TOUS
        .iter()
        .filter(|peuple| t(**peuple, Classe::Chef).modele().is_some())
        .map(|peuple| peuple.libelle())
        .collect();
    assert_eq!(avec_maillage, vec!["amazones", "égyptiens", "nordiques"]);
}

// ---------------------------------------------------------------------------
// 4. L'écart entre les deux jumeaux : deux sur dix-huit
// ---------------------------------------------------------------------------

#[test]
fn the_whole_norsemen_people_diverges_and_no_other_cell_does() {
    // Trois cellules, pas deux : le **chef** nordique diverge aussi. Mesuré dans
    // les deux fichiers — le camp applique la règle de chef ordinaire
    // (`camp/norsemen/EntityNorsemenChief.java:32` armure `difficulty * 2`, `:35`
    // vie × 1,5) et le raid la règle nordique
    // (`raider/norsemen/EntityNorsemenChiefRaider.java:38` `+ BASE_NORSE_ARMOR`,
    // `:41` vie inchangée). C'est tout le peuple qui porte les deux constantes,
    // et elles sont **déclarées dans la classe de raid** (`:20-21`) : aucune
    // classe de camp ne les importe.
    let mut divergents: Vec<&str> = Troupe::tous()
        .filter(|troupe| !troupe.ecart().expect("ecart").identique())
        .map(|troupe| troupe.nom_base())
        .collect();
    divergents.sort_unstable();
    assert_eq!(
        divergents,
        vec!["norsemenarcher", "norsemenchief", "shieldmaiden"],
        "les trois classes des nordiques, et elles seules"
    );
}

#[test]
fn the_three_divergences_are_the_variant_column_only() {
    for nom in ["norsemenchief", "shieldmaiden", "norsemenarcher"] {
        let troupe = Troupe::tous()
            .find(|troupe| troupe.nom_base() == nom)
            .expect("cellule");
        let ecart = troupe.ecart().expect("ecart");
        assert!(ecart.variante, "{nom}");
        assert!(!ecart.role && !ecart.archer && !ecart.delai && !ecart.mouvement);
        assert_eq!(ecart.colonne_divergente(), Some("variante"));
    }
}

#[test]
fn the_fifteen_other_twins_are_identical() {
    let identiques = Troupe::tous()
        .filter(|troupe| troupe.ecart().expect("ecart").identique())
        .count();
    assert_eq!(identiques, 15);
    for troupe in Troupe::tous() {
        let ecart = troupe.ecart().expect("ecart");
        if ecart.identique() {
            assert_eq!(ecart.colonne_divergente(), None);
        }
    }
}

#[test]
fn the_raid_twin_of_the_norsemen_is_the_one_that_halves_their_health() {
    // La divergence n'est pas une bizarrerie : le raid **divise** la vie et le
    // camp ne le fait pas. C'est la même règle, appliquée d'un seul côté.
    let raid = t(Peuple::Norsemen, Classe::Combattant)
        .kind(Cote::Raid)
        .expect("raid");
    let camp = t(Peuple::Norsemen, Classe::Combattant)
        .kind(Cote::Camp)
        .expect("camp");
    assert_eq!(raid.variant, Variant::Shieldmaiden);
    assert_eq!(camp.variant, Variant::None);
}

// ---------------------------------------------------------------------------
// 5. Rôles et marqueurs, cellule par cellule
// ---------------------------------------------------------------------------

#[test]
fn every_archer_class_is_marked_archer() {
    for peuple in Peuple::TOUS {
        for cote in Cote::TOUS {
            assert!(
                t(peuple, Classe::Archer).kind(cote).expect("kind").archer,
                "{} / {:?}",
                peuple.libelle(),
                cote
            );
        }
    }
}

#[test]
fn the_fighter_class_is_never_an_archer() {
    for peuple in Peuple::TOUS {
        for cote in Cote::TOUS {
            assert!(
                !t(peuple, Classe::Combattant)
                    .kind(cote)
                    .expect("kind")
                    .archer,
                "{} / {:?}",
                peuple.libelle(),
                cote
            );
        }
    }
}

#[test]
fn two_chiefs_are_archers_and_four_are_not() {
    let archers: Vec<&str> = Peuple::TOUS
        .iter()
        .filter(|peuple| t(**peuple, Classe::Chef).kind(Cote::Camp).expect("kind").archer)
        .map(|peuple| peuple.libelle())
        .collect();
    assert_eq!(archers, vec!["amazones", "égyptiens"]);
    let non_archers: Vec<&str> = Peuple::TOUS
        .iter()
        .filter(|peuple| !t(**peuple, Classe::Chef).kind(Cote::Camp).expect("kind").archer)
        .map(|peuple| peuple.libelle())
        .collect();
    assert_eq!(non_archers.len(), 4);
    // Et ce n'est pas un choix de classe : `Role::Chief` est le même dans les six.
    for peuple in Peuple::TOUS {
        assert_eq!(
            t(peuple, Classe::Chef).role().expect("role"),
            Role::Chief,
            "{}",
            peuple.libelle()
        );
    }
}

#[test]
fn the_two_amazon_archers_are_the_only_doubled_delay() {
    // `EntityArcherAmazon.java:25-27` et `EntityArcherAmazonRaider.java:25-27`
    // rendent `2`, et **rien ne lit cette méthode** — `fight::ranged_delay`
    // l'ignore. La colonne est donc décorative, mais elle doit être juste : les
    // deux seules cellules concernées sont l'archère amazone, des deux côtés.
    for cote in Cote::TOUS {
        let doubles: Vec<&str> = Troupe::tous()
            .filter(|troupe| troupe.kind(cote).expect("kind").delay == Delay::Doubled)
            .map(|troupe| troupe.nom_base())
            .collect();
        assert_eq!(doubles, vec!["amazon"], "{cote:?}");
    }
}

#[test]
fn the_movement_handler_is_on_three_cells_and_both_sides() {
    let mut cellules = Vec::new();
    for troupe in Troupe::tous() {
        let raid = troupe.kind(Cote::Raid).expect("raid").movement_handler;
        let camp = troupe.kind(Cote::Camp).expect("camp").movement_handler;
        assert_eq!(raid, camp, "{}", troupe.nom_base());
        if raid {
            cellules.push(troupe.nom_base());
        }
    }
    cellules.sort_unstable();
    assert_eq!(cellules, vec!["drownedpirate", "mummy", "pirate"]);
}

#[test]
fn the_mummy_carries_nothing_on_either_side() {
    // `IMeleeMummyEntity` n'est testé par aucune branche de `setEquipment` : la
    // momie est le seul raider que Java laisse les mains vides.
    for cote in Cote::TOUS {
        let kind = t(Peuple::Egyptiens, Classe::Combattant)
            .kind(cote)
            .expect("kind");
        let equipement = crate::entity_mobs::equipment::equipment_of(kind, true);
        assert!(equipement.is_empty(), "{:?} : {equipement:?}", cote);
    }
}

#[test]
fn the_main_hand_of_every_cell_is_the_one_java_writes() {
    // Java teste des interfaces dans un ordre précis (`RaiderMobUtils.java:157-201`)
    // et l'ordre des branches **est** la règle. Une cellule qui tomberait dans la
    // mauvaise branche donnerait un arc à un pirate de mêlée ou une épée à un
    // archer ; ce tableau est la table des 18 cellules confrontée à cet ordre.
    //
    // La main est toujours le **premier** élément : Java écrit `MAINHAND` en
    // premier dans les six branches.
    for troupe in Troupe::tous() {
        let kind = troupe.kind(Cote::Camp).expect("camp");
        let pieces = crate::entity_mobs::equipment::equipment_of(kind, true);
        let (attendu, compte) = match (troupe.peuple, troupe.classe) {
            // Arc : tous les archers, et les deux chefs qui en sont un.
            (Peuple::Amazons, Classe::Archer) => ("minecraft:bow", 1),
            (Peuple::Amazons, Classe::Chef) => ("minecraft:bow", 1),
            (Peuple::Egyptiens, Classe::Chef) => ("minecolonies:pharaoscepter", 1),
            // La lance : la seule cellule à distance qui n'est pas un arc.
            (Peuple::Amazons, Classe::Combattant) => ("minecolonies:spear", 1),
            // La hache de pierre : barbare de mêlée, et les deux classes norses.
            (Peuple::Barbarians, Classe::Combattant) => ("minecraft:stone_axe", 1),
            (Peuple::Norsemen, Classe::Combattant) => ("minecraft:stone_axe", 1),
            (Peuple::Norsemen, Classe::Chef) => ("minecraft:stone_axe", 1),
            // L'épée de chef + les quatre cottes : cinq pièces, une seule main.
            (Peuple::Barbarians, Classe::Chef) => ("minecolonies:chiefsword", 5),
            // Le cimeterre, et les quatre pièces du capitaine en plus.
            (Peuple::Pirates, Classe::Combattant) => ("minecolonies:iron_scimitar", 1),
            (Peuple::Pirates, Classe::Chef) => ("minecolonies:iron_scimitar", 5),
            (Peuple::DrownedPirates, Classe::Combattant) => ("minecolonies:iron_scimitar", 1),
            (Peuple::DrownedPirates, Classe::Chef) => ("minecolonies:iron_scimitar", 5),
            // Les quatre archers restants, et la momie qui n'a rien.
            (Peuple::Barbarians, Classe::Archer)
            | (Peuple::DrownedPirates, Classe::Archer)
            | (Peuple::Egyptiens, Classe::Archer)
            | (Peuple::Norsemen, Classe::Archer)
            | (Peuple::Pirates, Classe::Archer) => ("minecraft:bow", 1),
            (Peuple::Egyptiens, Classe::Combattant) => ("", 0),
        };
        assert_eq!(pieces.len(), compte, "{} / {:?}", troupe.nom_base(), troupe.classe);
        if compte > 0 {
            assert_eq!(pieces[0].item, attendu, "{}", troupe.nom_base());
        } else {
            assert_eq!(attendu, "");
        }
    }
}

#[test]
fn a_camp_archer_fires_at_forty_blocks_whatever_the_world_difficulty() {
    // La portée de tir d'un camp ne dépend pas de la difficulté du monde :
    // `getDifficulty()` répond 1.0 (`AbstractEntityMinecoloniesMonster.java:407-410`)
    // et `RaiderRangedAI.getAttackDistance()` fait `20 * max(d, 2)` — soit 40.
    // Neuf des dix-huit cellules de camp tirent : huit archers (dont les deux
    // chefs amazone et pharaon) et le lancier amazone.
    use crate::entity_mobs_behaviour::{fight::ranged_reach, Subject};

    let at = Pos::new(0, 64, 0);
    let mut tirants = 0;
    for troupe in Troupe::tous() {
        let kind = troupe.kind(Cote::Camp).expect("camp");
        if !kind.ranged() {
            continue;
        }
        tirants += 1;
        let sujet = Subject::camp(kind, at);
        assert!(proche(sujet.effective_difficulty(), 1.0), "{}", kind.path);
        assert!(
            proche(ranged_reach(sujet.effective_difficulty()), 40.0),
            "{}",
            kind.path
        );
    }
    assert_eq!(tirants, 9, "huit archers et le lancier amazone");
}

#[test]
fn every_cell_has_an_egg_and_the_ids_are_unique() {
    let mut ids: Vec<&str> = Vec::new();
    for troupe in Troupe::tous() {
        let oeuf = oeuf(troupe).expect("un œuf par cellule");
        assert_eq!(oeuf.troupe, troupe);
        assert!(!ids.contains(&oeuf.item), "{} est en double", oeuf.item);
        ids.push(oeuf.item);
    }
    assert_eq!(ids.len(), CELLULES);
    assert_eq!(OEUFS.len(), CELLULES);
}

#[test]
fn every_egg_id_is_namespaced_and_sourced() {
    for oeuf in OEUFS.iter() {
        assert!(oeuf.item.starts_with("minecolonies:"), "{}", oeuf.item);
        assert!(
            oeuf.source.starts_with("apiimp/initializer/ModItemsInitializer.java:"),
            "{}",
            oeuf.source
        );
        assert!(oeuf.item.ends_with("egg"), "{}", oeuf.item);
    }
}

#[test]
fn three_egg_ids_are_irregular_on_purpose() {
    // Trois noms Java ne suivent pas le nom de la classe : `barbarcheregg`
    // (il manque `ian`), `barbchiefegg` (il manque `arian`), et le chef pirate
    // s'appelle `captain` partout. Les « corriger » rendrait un id absent du jeu.
    let ids: Vec<&str> = OEUFS.iter().map(|oeuf| oeuf.item).collect();
    assert!(ids.contains(&"minecolonies:barbarcheregg"));
    assert!(ids.contains(&"minecolonies:barbchiefegg"));
    assert!(ids.contains(&"minecolonies:piratecaptainegg"));
    assert!(!ids.contains(&"minecolonies:barbarianarcheregg"));
    assert!(!ids.contains(&"minecolonies:drownedpiratechiefegg"));
}

#[test]
fn the_eggs_are_a_bijection_with_the_camp_rows() {
    // Un œuf par type de camp, et pas un de plus : c'est la seule entrée dans le
    // monde des 18 types (voir `camp::OEUFS`).
    let mut chemins: Vec<String> = OEUFS
        .iter()
        .map(|oeuf| oeuf.troupe.chemin(Cote::Camp))
        .collect();
    chemins.sort();
    assert_eq!(chemins.len(), CELLULES);
    for chemin in &chemins {
        let kind = from_path(chemin).expect("chaque œuf tombe sur une ligne de camp");
        assert!(kind.camp, "{chemin}");
    }
    // Et deux œufs ne désignent jamais le même type.
    let mut uniques = chemins.clone();
    uniques.dedup();
    assert_eq!(uniques, chemins);
}

// ---------------------------------------------------------------------------
// 6. Les stats d'un camp
// ---------------------------------------------------------------------------

#[test]
fn camp_stats_normal_barbarian_is_21_2_1_and_4() {
    // `initStatsFor(10 * (2 + 0.1), 2 + 0.1, 2 * 2)` — la classe barbare de camp
    // n'a pas d'override : c'est la règle de base seule.
    let stats = camp_stats_pour(t(Peuple::Barbarians, Classe::Combattant), 2).expect("stats");
    assert_stats(stats, 21.0, 2.1, 4.0);
}

#[test]
fn camp_stats_hard_chief_adds_armour_and_a_point_of_damage() {
    let stats = camp_stats_pour(t(Peuple::Barbarians, Classe::Chef), 3).expect("stats");
    // armure 3.1 * 2, dégâts 6 + 1, vie 31 * 1.5
    assert_stats(stats, 46.5, 6.2, 7.0);
}

#[test]
fn the_amazon_chief_armour_is_the_only_doubled_one() {
    let chef = camp_stats_pour(t(Peuple::Amazons, Classe::Chef), 2).expect("stats");
    // `difficulty * CHIEF_BONUS_ARMOR * 2` : 2.1 * 2 * 2
    assert_stats(chef, 31.5, 8.4, 5.0);
    // Pour comparaison, un chef non amazone au même monde : la moitié d'armure.
    let barbare = camp_stats_pour(t(Peuple::Barbarians, Classe::Chef), 2).expect("stats");
    assert!(proche(barbare.armor, 4.2), "{}", barbare.armor);
    // Le chef **de camp** nordique a exactement la même armure que le barbare :
    // les 15 d'armure nordique n'existent que dans la classe de raid
    // (`EntityNorsemenChiefRaider.java:38`), pas dans
    // `EntityNorsemenChief.java:32` qui écrit `difficulty * CHIEF_BONUS_ARMOR`.
    let norse = camp_stats_pour(t(Peuple::Norsemen, Classe::Chef), 2).expect("stats");
    assert!(proche(norse.armor, 4.2), "{}", norse.armor);
}

#[test]
fn camp_stats_pharao_multiplies_health_by_four_and_a_half() {
    let stats = camp_stats_pour(t(Peuple::Egyptiens, Classe::Chef), 2).expect("stats");
    assert_stats(stats, 94.5, 4.2, 5.0);
}

#[test]
fn the_norsemen_camp_chief_gets_the_plain_chief_rule() {
    // `camp/norsemen/EntityNorsemenChief.java:32-35` : armure
    // `difficulty * CHIEF_BONUS_ARMOR` (donc 2.1 * 2 = 4.2), dégâts `+1`,
    // vie `baseHealth * 1.5` (donc 31.5). Les deux constantes nordiques
    // (`BASE_NORSE_ARMOR`, `NORSE_HEALTH_REDUCTION_FACTOR`) sont déclarées dans
    // la classe de **raid** (`EntityNorsemenChiefRaider.java:20-21`) et aucune
    // classe de camp ne les importe.
    let camp = camp_stats_pour(t(Peuple::Norsemen, Classe::Chef), 2).expect("stats");
    assert_stats(camp, 31.5, 4.2, 5.0);

    // Le jumeau de raid, lui, ajoute 15 et laisse la vie tranquille
    // (`EntityNorsemenChiefRaider.java:38-41`) : c'est là toute la divergence.
    let raid = apply_variant(Variant::NorsemenChief, 21.0, 2.1, 4.0);
    assert!(proche(raid.armor, 19.2), "{}", raid.armor);
    assert!(proche(raid.max_health, 21.0), "{}", raid.max_health);
    assert_ne!(camp, raid);
}

#[test]
fn the_norsemen_camps_do_not_divide_their_health() {
    // Les deux cellules nordiques **sans** `initStatsFor` de camp (combattant et
    // archer) : le raid divise par 1.25 et pose 15 d'armure, le camp ne fait
    // rien. Le chef est un cas différent, traité par
    // `the_norsemen_camp_chief_gets_the_plain_chief_rule` : son camp applique la
    // règle de chef ordinaire au lieu de la règle nordique.
    let camp = camp_stats_pour(t(Peuple::Norsemen, Classe::Combattant), 2).expect("camp");
    assert_stats(camp, 21.0, 2.1, 4.0);

    let raid = apply_variant(Variant::Shieldmaiden, 21.0, 2.1, 4.0);
    assert!(proche(raid.max_health, 16.8), "{}", raid.max_health);
    assert!(proche(raid.armor, 15.0), "{}", raid.armor);

    let archer_camp = camp_stats_pour(t(Peuple::Norsemen, Classe::Archer), 2).expect("camp");
    assert!(proche(archer_camp.max_health, 21.0));
    let archer_raid = apply_variant(Variant::NorsemenArcher, 21.0, 2.1, 4.0);
    assert!(proche(archer_raid.max_health, 16.8));
}

#[test]
fn camp_stats_drowned_captain_has_negative_armour() {
    let stats = camp_stats_pour(t(Peuple::DrownedPirates, Classe::Chef), 2).expect("stats");
    // `setBaseValue(-1)` : une armure négative est dans la source, pas une faute
    // de frappe. Vie 21 * 2, dégâts inchangés.
    assert_stats(stats, 42.0, -1.0, 4.0);
}

#[test]
fn camp_stats_drowned_plain_has_a_quarter_point_of_armour() {
    let stats = camp_stats_pour(t(Peuple::DrownedPirates, Classe::Combattant), 2).expect("stats");
    assert_stats(stats, 31.5, 0.25, 4.0);
}

#[test]
fn camp_stats_pirate_captain_adds_two_damage_and_loses_armour() {
    let stats = camp_stats_pour(t(Peuple::Pirates, Classe::Chef), 2).expect("stats");
    // armure -1, dégâts 4 + 2, vie 21 * 1.3
    assert_stats(stats, 27.3, -1.0, 6.0);
}

#[test]
fn camp_stats_peaceful_is_one_health_and_no_damage() {
    // `d = 0` : 10 * 0.1 = 1 PV, `ATTACK_DAMAGE * 0` = 0 dégât, armure 0.1.
    // Ce n'est pas un cas dégénéré : c'est ce qu'un camp vaut en paisible, et
    // Java le calcule ainsi avant que `shouldDespawnInPeaceful` ne le tue.
    let nu = camp_stats_pour(t(Peuple::Barbarians, Classe::Combattant), 0).expect("stats");
    assert_stats(nu, 1.0, 0.1, 0.0);

    // Les huit variantes de camp multiplient ou remplacent, mais aucune ne
    // sauve les PV : un chef de camp en paisible vaut 1.5 PV, pas 15.
    let chef = camp_stats_pour(t(Peuple::Barbarians, Classe::Chef), 0).expect("stats");
    assert!(proche(chef.max_health, 1.5), "{}", chef.max_health);
    let pharao = camp_stats_pour(t(Peuple::Egyptiens, Classe::Chef), 0).expect("stats");
    assert!(proche(pharao.max_health, 4.5), "{}", pharao.max_health);
}

#[test]
fn camp_stats_refuses_a_raid_kind_with_a_named_reason() {
    let raid = t(Peuple::Barbarians, Classe::Combattant)
        .kind(Cote::Raid)
        .expect("raid");
    let refus = camp_stats_du_kind(raid, 2).expect_err("un raid n'a pas de stats de camp");
    assert_eq!(refus.code(), "pas_un_camp");
    assert_eq!(refus.chemin(), "barbarian");
    assert!(refus.to_string().contains("raid"));

    // Et l'inverse passe.
    let camp = t(Peuple::Barbarians, Classe::Combattant)
        .kind(Cote::Camp)
        .expect("camp");
    assert!(camp_stats_du_kind(camp, 2).is_ok());
}

#[test]
fn camp_stats_does_not_read_a_raid_level() {
    // Deux appels avec la même difficulté rendent le même nombre : il n'y a pas
    // de niveau de raid caché dans la signature.
    for troupe in Troupe::tous() {
        let a = camp_stats_pour(troupe, 2).expect("stats");
        let b = camp_stats_pour(troupe, 2).expect("stats");
        assert_eq!(a, b, "{}", troupe.nom_base());
    }
}

#[test]
fn camp_stats_are_monotonic_in_difficulty() {
    for troupe in Troupe::tous() {
        let mut precedent = camp_stats_pour(troupe, 0).expect("stats");
        for d in 1..=3 {
            let stats = camp_stats_pour(troupe, d).expect("stats");
            assert!(
                stats.max_health >= precedent.max_health,
                "{} à {d}",
                troupe.nom_base()
            );
            assert!(stats.attack_damage >= precedent.attack_damage);
            precedent = stats;
        }
    }
}

#[test]
fn every_camp_variant_is_the_raid_variant_except_the_three_norsemen() {
    // La variante appliquée des deux côtés, sauf les trois cellules nordiques :
    // c'est la même affirmation que `the_whole_norsemen_people_diverges`, mais
    // lue sur `Variant` et non sur le booléen d'écart — donc elle nomme les deux
    // variantes et attrape une table changée d'un seul côté.
    for troupe in Troupe::tous() {
        let raid = troupe.kind(Cote::Raid).expect("raid").variant;
        let camp = troupe.kind(Cote::Camp).expect("camp").variant;
        if troupe.peuple != Peuple::Norsemen {
            assert_eq!(raid, camp, "{}", troupe.nom_base());
            continue;
        }
        // Les trois paires nordiques, mesurées dans les six fichiers :
        //  - `EntityNorsemenChiefRaider.java:38-41` contre
        //    `EntityNorsemenChief.java:32-35` : nordique contre chef ordinaire ;
        //  - `EntityShieldmaidenRaider.java:31-32` contre
        //    `EntityShieldmaiden.java` (aucun `initStatsFor`) ;
        //  - `EntityNorsemenArcherRaider.java:30` contre
        //    `EntityNorsemenArcher.java` (aucun `initStatsFor`).
        let attendu = match troupe.classe {
            Classe::Chef => (Variant::NorsemenChief, Variant::Chief),
            Classe::Combattant => (Variant::Shieldmaiden, Variant::None),
            Classe::Archer => (Variant::NorsemenArcher, Variant::None),
        };
        assert_eq!((raid, camp), attendu, "{}", troupe.nom_base());
    }
}

#[test]
fn camp_creation_attributes_barbarian_at_world_difficulty() {
    // Ce que `finalize` écrit à la création d'un barbare de camp : les trois
    // attributs d'`initStatsFor` (`Monster:245`, `:248`, `:250`), aux chiffres
    // de `camp_stats` — à d=2 (normal) 21 PV et 4 dégâts, à d=0 (paisible) 1
    // et 0. Ni `follow_range` ni `movement_speed` : aucune classe de camp ne
    // les écrit, ils restent au défaut.
    use crate::entity_mobs::spawn::camp_attributes;

    fn valeur(attrs: &[(&'static str, f64); 3], id: &str) -> f64 {
        attrs
            .iter()
            .find(|(attribut, _)| *attribut == id)
            .map(|(_, valeur)| *valeur)
            .unwrap_or_else(|| panic!("{id} absent de {attrs:?}"))
    }

    let barbare = t(Peuple::Barbarians, Classe::Combattant)
        .kind(Cote::Camp)
        .expect("camp");

    let normal = camp_attributes(barbare, 2).expect("un camp reçoit ses attributs");
    assert!(proche(valeur(&normal, "minecraft:max_health"), 21.0));
    assert!(proche(valeur(&normal, "minecolonies:mc_mob_damage"), 4.0));
    assert!(proche(valeur(&normal, "minecraft:armor"), 2.1));
    assert!(
        !normal
            .iter()
            .any(|(id, _)| *id == "minecraft:follow_range" || *id == "minecraft:movement_speed"),
        "{normal:?} ne doit pas toucher aux deux attributs que Java laisse au défaut"
    );

    let paisible = camp_attributes(barbare, 0).expect("un camp reçoit ses attributs");
    assert!(proche(valeur(&paisible, "minecraft:max_health"), 1.0));
    assert!(proche(valeur(&paisible, "minecolonies:mc_mob_damage"), 0.0));
    assert!(proche(valeur(&paisible, "minecraft:armor"), 0.1));
}

#[test]
fn camp_creation_attributes_leave_a_raid_kind_untouched() {
    // Un raider de raid garde ses stats du niveau de raid (posées par
    // `spawn_raiders`) : la porte de création ne doit rien écrire pour lui,
    // à aucune difficulté du monde.
    use crate::entity_mobs::spawn::camp_attributes;

    let raid = t(Peuple::Barbarians, Classe::Combattant)
        .kind(Cote::Raid)
        .expect("raid");
    assert_eq!(camp_attributes(raid, 2), None);
    assert_eq!(camp_attributes(raid, 0), None);
    assert_eq!(camp_attributes(raid, 3), None);
}

// ---------------------------------------------------------------------------
// 7. Le despawn : un raid s'en va, un camp reste
// ---------------------------------------------------------------------------

#[test]
fn despawn_ticks_raid_is_thirty_minutes() {
    assert_eq!(despawn_ticks(Cote::Raid), Some(36_000));
    // 20 tiques * 60 secondes * 30 minutes.
    assert_eq!(despawn_ticks(Cote::Raid), Some(20 * 60 * 30));
}

#[test]
fn despawn_ticks_camp_is_none() {
    assert_eq!(despawn_ticks(Cote::Camp), None);
}

#[test]
fn leaving_is_only_a_raid_question() {
    for cote in Cote::TOUS {
        assert!(!part_quand_loin(cote, false), "{cote:?}");
    }
    assert!(part_quand_loin(Cote::Raid, true));
    assert!(
        !part_quand_loin(Cote::Camp, true),
        "un camp n'a pas de colonie à perdre"
    );
}

#[test]
fn the_two_sides_do_not_share_a_despawn_rule() {
    assert_ne!(despawn_ticks(Cote::Raid), despawn_ticks(Cote::Camp));
}

// ---------------------------------------------------------------------------
// 8. La boîte
// ---------------------------------------------------------------------------

#[test]
fn the_camp_box_is_21_by_11_by_21() {
    assert_eq!(taille_de_la_boite(), (21, 11, 21));
}

#[test]
fn the_box_size_comes_from_the_behaviour_constants() {
    use crate::entity_mobs_behaviour::facts::{CAMP_BOX_HORIZONTAL, CAMP_BOX_VERTICAL};
    let (x, y, z) = taille_de_la_boite();
    assert_eq!(x, CAMP_BOX_HORIZONTAL.v() as i32 * 2 + 1);
    assert_eq!(y, CAMP_BOX_VERTICAL.v() as i32 * 2 + 1);
    assert_eq!(x, z);
    assert!(y < x, "la boîte est plus plate que large");
}

#[test]
fn camp_marche_centres_the_box_on_the_spawn_not_on_the_position() {
    let spawn = Pos::new(100, 64, -40);
    let ailleurs = Pos::new(0, 0, 0);
    let mut memoire = CampMemory::default();
    match camp_marche(Some(spawn), ailleurs, &mut memoire) {
        Walk::CampBox { corners, radius, speed } => {
            assert_eq!(corners[0], Pos::new(90, 59, -50));
            assert_eq!(corners[1], Pos::new(110, 69, -30));
            assert_eq!(radius, 10);
            assert!((speed - 0.6).abs() < 1e-9);
        }
        autre => panic!("attendu CampBox, reçu {autre:?}"),
    }
}

#[test]
fn camp_marche_falls_back_on_the_position_when_there_is_no_spawn() {
    // Aucun camp de Java n'a de `spawnPos` : `setSpawnPos` n'est appelé que par
    // l'enregistrement dans une colonie, qui n'existe pas pour eux. Le repli
    // `blockPosition()` (`CampWalkAI.java:50`) est donc le cas normal.
    let ici = Pos::new(5, 70, 5);
    let mut memoire = CampMemory::default();
    match camp_marche(None, ici, &mut memoire) {
        Walk::CampBox { corners, .. } => {
            assert_eq!(corners[0], Pos::new(-5, 65, -5));
            assert_eq!(corners[1], Pos::new(15, 75, 15));
        }
        autre => panic!("attendu CampBox, reçu {autre:?}"),
    }
}

#[test]
fn camp_marche_reuses_the_cached_box() {
    let mut memoire = CampMemory::default();
    let premier = camp_marche(Some(Pos::new(0, 64, 0)), Pos::new(0, 64, 0), &mut memoire);
    // L'entité a marché : sa position a changé, la boîte non.
    let second = camp_marche(
        Some(Pos::new(0, 64, 0)),
        Pos::new(30, 64, 30),
        &mut memoire,
    );
    assert_eq!(premier, second);
    assert!(memoire.box_cache.is_some());
}

// ---------------------------------------------------------------------------
// 9. Dégâts et attributs
// ---------------------------------------------------------------------------

#[test]
fn fifteen_camp_damage_types_and_three_missing() {
    let (camps, manquants) = types_de_degats(Cote::Camp);
    assert_eq!(camps, 15);
    assert_eq!(manquants, vec![
        "campdrownedpirate",
        "campdrownedarcherpirate",
        "campdrownedchiefpirate"
    ]);

    let (raids, aucun) = types_de_degats(Cote::Raid);
    assert_eq!(raids, 18);
    assert!(aucun.is_empty(), "les 18 raids en ont un");
}

#[test]
fn the_missing_damage_types_are_the_three_drowned_camps() {
    let (_, manquants) = types_de_degats(Cote::Camp);
    for chemin in manquants {
        let kind = from_path(chemin).expect("ligne");
        assert!(kind.camp);
        assert!(kind.stock.drowned());
        assert!(kind.damage_type().is_none());
    }
}

#[test]
fn camp_and_raid_attributes_are_the_same_two_numbers() {
    // `MineColonies.java:241-258` donne aux camps le constructeur du raider, et
    // aucune classe de camp n'écrit `FOLLOW_RANGE` ni `MOVEMENT_SPEED` : les deux
    // côtés valent donc 70 et 0.25.
    let (portee, vitesse) = attributs_par_defaut();
    assert!(proche(portee, 70.0), "{portee}");
    assert!(proche(vitesse, 0.25), "{vitesse}");
    assert!(proche(portee, crate::entity_mobs::stats::follow_range()));
}

#[test]
fn the_attributes_do_not_depend_on_the_difficulty() {
    // La fonction ne prend aucun argument : c'est la preuve de forme que les
    // deux attributs sont posés une fois, hors difficulté.
    let (portee, vitesse) = attributs_par_defaut();
    assert!(proche(portee, 35.0 * 2.0));
    assert!(proche(vitesse, 0.25));
}

// ---------------------------------------------------------------------------
// 10. Le refus et les constantes
// ---------------------------------------------------------------------------

#[test]
fn the_refusal_names_what_it_refuses() {
    let inconnu = Refus::CheminInconnu("campinconnu".to_owned());
    assert_eq!(inconnu.code(), "chemin_inconnu");
    assert_eq!(inconnu.chemin(), "campinconnu");
    assert!(inconnu.to_string().contains("campinconnu"));

    let absent = Refus::FichiersAbsents("inconnu".to_owned());
    assert_eq!(absent.code(), "fichiers_absents");

    // La cellule existe : la preuve que l'erreur n'est pas le cas courant.
    let chef = Troupe {
        peuple: Peuple::Amazons,
        classe: Classe::Chef,
    };
    assert!(chef.fichiers().is_ok());
}

#[test]
fn the_constants_are_the_measured_ones() {
    assert_eq!(CELLULES, 18);
    assert_eq!(CLASSES_JAVA, 36);
    assert_eq!(FICHIERS.len(), CELLULES);
    assert_eq!(OEUFS.len(), CELLULES);
    // 22 fichiers de chaque côté = 18 classes + 4 package-info.
    assert_eq!(DOSSIER_CORE, "core/entity/mobs");
}

#[test]
fn the_people_order_is_the_folder_order() {
    let dossiers: Vec<&str> = Peuple::TOUS.iter().map(|p| p.dossier()).collect();
    assert_eq!(
        dossiers,
        vec![
            "amazons",
            "barbarians",
            "drownedpirates",
            "egyptians",
            "norsemen",
            "pirates"
        ]
    );
}

#[test]
fn the_two_sides_have_the_classes_java_declares() {
    for cote in Cote::TOUS {
        assert!(cote.classe_abstraite().starts_with("AbstractEntityMinecolonies"));
        assert!(cote.source_de_la_classe().contains(".java:"));
        assert_eq!(cote.autre().autre(), cote);
        assert_eq!(cote.dossier(), match cote {
            Cote::Raid => "raider",
            Cote::Camp => "camp",
        });
    }
}

#[test]
fn cote_of_reads_the_camp_column_and_nothing_else() {
    for troupe in Troupe::tous() {
        for cote in Cote::TOUS {
            let kind = troupe.kind(cote).expect("kind");
            assert_eq!(Cote::of(kind), cote, "{}", kind.path);
        }
    }
    // Et les 36 lignes se partagent en 18 / 18.
    assert_eq!(KINDS.iter().filter(|kind| kind.camp).count(), 18);
    assert_eq!(KINDS.iter().filter(|kind| !kind.camp).count(), 18);
}

#[test]
fn every_camp_row_has_a_cell_and_every_cell_has_its_rows() {
    // Dans l'autre sens : aucune ligne de camp de `KINDS` n'est orpheline, et
    // chaque cellule a bien sa ligne.
    let mut cellules: Vec<String> = Troupe::tous()
        .map(|troupe| troupe.chemin(Cote::Camp))
        .collect();
    cellules.sort();
    let mut lignes: Vec<String> = KINDS
        .iter()
        .filter(|kind| kind.camp)
        .map(|kind| kind.path.to_owned())
        .collect();
    lignes.sort();
    assert_eq!(cellules, lignes);
}

#[test]
fn every_stock_has_exactly_one_people() {
    for stock in Stock::ALL {
        let peuples: Vec<Peuple> = Peuple::TOUS
            .iter()
            .copied()
            .filter(|peuple| peuple.stock() == stock)
            .collect();
        assert_eq!(peuples.len(), 1, "{stock:?}");
    }
}

#[test]
fn the_cell_of_a_kind_can_be_found_back() {
    // La jointure va dans les deux sens : depuis un chemin, on retrouve la
    // cellule et le côté.
    for troupe in Troupe::tous() {
        for cote in Cote::TOUS {
            let chemin = troupe.chemin(cote);
            let kind = from_path(&chemin).expect("ligne");
            assert_eq!(Cote::of(kind), cote);
            assert_eq!(kind.stock, troupe.peuple.stock());
        }
    }
}
