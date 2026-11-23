//! `IStat<N extends Number>` : une statistique qu'un module déclare et que l'appelant
//! **plie** d'un module au suivant.
//!
//! Java : `api/colony/buildings/modules/stat/IStat.java` (17 lignes, `N apply(N input)`),
//! `IDefinesCoreBuildingStatsModule.java:9-16`, et les deux modules qui la produisent —
//! `HomeBuildingModule.java:19-22` (`Math.max(prev, level)`) et
//! `TavernBuildingModule.java:98-106` (`level > 0 ? 4 : 0`, `prev` ignoré).
//!
//! **Ce n'est pas une capacité.** `getModuleMax()` dit ce qu'un module range ;
//! `IStat.apply` dit ce que la hutte compte. Pour la maison les deux tombent sur le niveau,
//! et pour la taverne ils **divergent dans le même module** : `TavernBuildingModule` répond
//! 4 par `getMaxInhabitants` (`:98-106`) et `3 * level` par la limite qu'il applique à ses
//! visiteurs (`:162`), soit 9 au niveau 3. `IDefinesCoreBuildingStatsModule` est par
//! ailleurs implémentée deux fois et **jamais appelée** dans cet arbre (la page de
//! statistiques interroge les vues, `WindowStatsPage.java:143`) : le contrat est porté sans
//! consommateur inventé.

use crate::building::Kind;

use super::container::Refusal;

/// `IStat<Integer>`, la seule instanciation que Java en fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    /// `(prev) -> Math.max(prev, building.getBuildingLevel())`
    /// (`HomeBuildingModule.java:19-22`).
    HighestLevel,
    /// `(prev) -> value` dès que la hutte est construite, `0` avant
    /// (`TavernBuildingModule.java:98-106`) : les deux branches ignorent `prev`.
    Rooms(i32),
}

impl Stat {
    /// `apply(input)` (`IStat.java:17`), plus le niveau que les deux lambdas lisent.
    pub fn apply(self, previous: i32, level: i32) -> i32 {
        match self {
            Stat::HighestLevel => previous.max(level),
            Stat::Rooms(count) => {
                if level > 0 {
                    count
                } else {
                    0
                }
            }
        }
    }
}

/// Une statistique sur une hutte : le module qui la produit et sa source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatRow {
    pub kind: Kind,
    /// La clé du module qui produit la statistique — `home` et `tavern_visitor`, pas les
    /// modules d'habitation.
    pub key: &'static str,
    pub stat: Stat,
    /// `fichier.java:ligne`, la lambda qui décide.
    pub source: &'static str,
}

pub const STATS: &[StatRow] = &[
    StatRow {
        kind: Kind::Residence,
        key: "home",
        stat: Stat::HighestLevel,
        source: "core/colony/buildings/modules/HomeBuildingModule.java:19-22",
    },
    StatRow {
        kind: Kind::Tavern,
        key: "tavern_visitor",
        stat: Stat::Rooms(4),
        source: "core/colony/buildings/modules/TavernBuildingModule.java:98-106",
    },
];

pub fn stat_of(kind: Kind, key: &str) -> Result<StatRow, Refusal> {
    STATS
        .iter()
        .find(|row| row.kind == kind && row.key == key)
        .copied()
        .ok_or_else(|| Refusal::UnknownKey { key: key.to_owned() })
}

/// `getMaxInhabitants().apply(previous)` sur un module de cette hutte.
pub fn max_inhabitants(kind: Kind, key: &str, previous: i32, level: i32) -> Result<i32, Refusal> {
    Ok(stat_of(kind, key)?.stat.apply(previous, level))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::behaviour::modules::has;
    use crate::colony_buildings::{ModuleKey, capacity_on};

    #[test]
    fn the_home_stat_is_a_maximum_and_the_tavern_ignores_the_running_value() {
        // `Math.max(prev, level)` : la valeur déjà calculée peut gagner, c'est le sens du
        // pli quand plusieurs modules répondent.
        assert_eq!(Stat::HighestLevel.apply(0, 3), 3);
        assert_eq!(Stat::HighestLevel.apply(9, 2), 9);
        // `level > 0 ? 4 : 0` : les deux branches ignorent `prev`.
        assert_eq!(Stat::Rooms(4).apply(0, 0), 0);
        assert_eq!(Stat::Rooms(4).apply(99, 5), 4);
    }

    #[test]
    fn two_modules_claim_a_statistic_and_both_are_attached_to_their_hut() {
        assert_eq!(STATS.len(), 2);
        for row in STATS {
            assert!(has(row.kind, row.key), "{} ne porte pas {}", row.kind, row.key);
            assert!(row.source.contains(".java:"));
        }
        assert_eq!(
            stat_of(Kind::TownHall, "townhall_settings"),
            Err(Refusal::UnknownKey { key: "townhall_settings".to_owned() })
        );
    }

    #[test]
    fn the_stat_and_the_assignment_capacity_agree_by_two_different_routes() {
        // Deux questions distinctes, écrites deux fois dans Java : elles doivent tomber
        // sur le même nombre là où les deux existent.
        for level in -1..=5 {
            assert_eq!(
                max_inhabitants(Kind::Tavern, "tavern_visitor", 0, level),
                Ok(capacity_on(Kind::Tavern, ModuleKey::TavernLiving).at(level)),
                "taverne au niveau {level}"
            );
            assert_eq!(
                max_inhabitants(Kind::Residence, "home", 0, level),
                Ok(capacity_on(Kind::Residence, ModuleKey::Living).at(level)),
                "maison au niveau {level}"
            );
        }
        // Et la distinction que ce fichier existe pour dire : le module qui produit la
        // statistique est `tavern_visitor`, et il répond deux nombres différents à deux
        // questions différentes — 4 habitants (`:98-106`) et `3 * level` visiteurs
        // (`:162`), donc 9 au niveau 3.
        assert_eq!(capacity_on(Kind::Tavern, ModuleKey::TavernVisitor).at(3), 9);
        assert_eq!(max_inhabitants(Kind::Tavern, "tavern_visitor", 0, 3), Ok(4));
    }
}
