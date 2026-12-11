//! The colony's citizen ceiling, calculated from the buildings that stand.
//!
//! Java reference: `core/colony/managers/CitizenManager.java` —
//! `calculateMaxCitizens` (`:424-459`), `getMaxCitizens` (`:503-506`),
//! `getPotentialMaxCitizens` (`:509-512`) and `maxCitizensFromResearch`
//! (`:515-525`), with the configuration at
//! `api/configuration/ServerConfiguration.java:129`.
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the two raw ceilings, walked over the built buildings | `calculateMaxCitizens` (`:424`) | [`calculate_max_citizens`] |
//! | the ceiling now, research and config applied | `getMaxCitizens` (`:503`) | [`max_citizens`] |
//! | the ceiling once the free beds are taken | `getPotentialMaxCitizens` (`:509`) | [`potential_max_citizens`] |
//! | the research-or-config bound both readings share | `maxCitizensFromResearch` (`:515`) | [`max_citizens_from_research`] |
//!
//! **The two branches, in Java's order** (`:431-450`, a level-`0` hut counts
//! nothing). First the `bed` + `WorkAtHomeBuildingModule` branch: the citizens
//! already assigned to the building count now, and the module's spare places
//! (`getModuleMax() - assigned`) count only towards the potential. Then the
//! `LivingBuildingModule` branch: a `LOCKED` module counts only its assigned
//! citizens, any other mode counts the module's capacity. That second branch
//! also catches the tavern, whose `TavernLivingBuildingModule`
//! (`modules/TavernLivingBuildingModule.java:12`) extends
//! `LivingBuildingModule` and overrides only the capacity — a flat 4 once
//! built (`:15-18`), where a residence's living module answers the level
//! (`modules/LivingBuildingModule.java:103-106`).
//!
//! **`assigned` and `hiring_mode` are arguments, never read off a record** —
//! the same doctrine as [`super::capacity`]'s `held`: the building record in
//! this port holds one worker slot, while Java's counts are per module. One
//! `assigned` per building is enough because the branches never overlap in
//! the catalogue: the six huts the first branch fires on (below) carry no
//! living module, and the two it fires on second carry no module at home.
//! The caller passes, for a first-branch hut, the building's whole assigned
//! count (`getAllAssignedCitizen().size()`, `:436`) and, for a `LOCKED`
//! living hut, the living module's own count (`getAssignedCitizen().size()`,
//! `:444`) — those are the two numbers Java reads, picked by the branch.
//!
//! **What is not here.** No caller yet: the colony record carries neither the
//! research effect nor the configuration, so the bounded readings take both
//! as arguments and this module reads no configuration itself. The standing
//! census in `crate::building::behaviour::amelioration::census` answers the
//! same `:424` walk from a `Standing`, but it can only see the one worker the
//! record holds and has no hiring mode — hence this file, which takes the
//! counts Java sums (`IAssignsCitizen.java:36-46`) from its caller.

use crate::building::Kind;
use crate::network::buildings::HiringMode;

use super::capacity::capacity_on;
use super::catalog::{accepts, modules_of};
use super::key::ModuleKey;

/// `CitizenConstants.CITIZEN_LIMIT_DEFAULT`
/// (`api/util/constant/CitizenConstants.java:13`): the floor the research
/// effect is raised to at `CitizenManager.java:519`.
pub const CITIZEN_LIMIT_DEFAULT: i32 = 25;

/// The default of `maxCitizenPerColony`:
/// `defineInteger(builder, "maxcitizenpercolony", 250, 25,
/// CitizenConstants.CITIZEN_LIMIT_MAX)` (`api/configuration/ServerConfiguration.java:129`,
/// `CITIZEN_LIMIT_MAX = 500`, `CitizenConstants.java:33`). A caller with no
/// configuration passes this; a module here never reads one.
pub const MAX_CITIZEN_PER_COLONY_DEFAULT: i32 = 250;

/// One building as [`calculate_max_citizens`] sees it: its kind, its level,
/// and the two facts a record in this port does not carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountedBuilding {
    /// The registry kind — the catalogue row decides which modules it has.
    pub kind: Kind,
    /// `getBuildingLevel()`. Level `0` (or below) counts nothing (`:431`).
    pub level: i32,
    /// How many citizens Java would count for this building: all assigned to
    /// it on the `bed` + work-at-home branch (`:436`), the living module's
    /// own assigned on a `LOCKED` living building (`:444`). Ignored on every
    /// other building. A count, so never negative.
    pub assigned: i32,
    /// The living module's hiring mode (`:442`). Only `LOCKED` changes the
    /// answer, and only on the living branch.
    pub hiring_mode: HiringMode,
}

/// The two raw ceilings `calculateMaxCitizens` stores (`:453-456`): the
/// citizens housed now, and that number plus the free places at home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Housing {
    /// `newMaxCitizens` — what [`max_citizens`] bounds.
    pub max_citizens: i32,
    /// `potentialMax + newMaxCitizens` — what [`potential_max_citizens`]
    /// bounds (`getPotentialMaxCitizens`, `CitizenManager.java:509`).
    pub potential_max_citizens: i32,
}

/// The keys whose producer builds a `WorkAtHomeBuildingModule` — directly
/// (`archery_work`, `knight_training`, `BuildingModules.java:538-547`) or
/// through `GuardBuildingModule extends WorkAtHomeBuildingModule`
/// (`modules/GuardBuildingModule.java:31`; the barracks, tower and gate
/// producers, `BuildingModules.java:549-585`) and `StableCavalryBuildingModule
/// extends GuardBuildingModule` (`modules/StableCavalryBuildingModule.java:16`,
/// `BuildingModules.java:565-567`). `hasModule(WorkAtHomeBuildingModule.class)`
/// is an `isInstance` test (`api/colony/modules/IModuleContainer.java:118-130`),
/// so the subclasses take the branch too. `druid_tower_work` is listed
/// because its producer is a guard module, but no kind registers it.
const WORK_AT_HOME_KEYS: &[ModuleKey] = &[
    ModuleKey::ArcheryWorkHome,
    ModuleKey::KnightTraining,
    ModuleKey::KnightBarracksWork,
    ModuleKey::RangerBarracksWork,
    ModuleKey::DruidBarracksWork,
    ModuleKey::MarksmanBarracksWork,
    ModuleKey::HuscarlBarracksWork,
    ModuleKey::CavalryStableWork,
    ModuleKey::KnightTowerWork,
    ModuleKey::RangerTowerWork,
    ModuleKey::DruidTowerWork,
    ModuleKey::MarksmanTowerWork,
    ModuleKey::HuscarlTowerWork,
    ModuleKey::KnightGateWork,
    ModuleKey::RangerGateWork,
];

/// The first work-at-home module a kind registers, in registration order —
/// the one `getFirstModuleOccurance(WorkAtHomeBuildingModule.class)` walks
/// to (`CitizenManager.java:435`), whose `getModuleMax()` is the branch's cap.
fn work_at_home_key(kind: Kind) -> Option<ModuleKey> {
    modules_of(kind)
        .iter()
        .find(|key| WORK_AT_HOME_KEYS.contains(key))
        .copied()
}

/// The living module a kind registers: `living`, or the tavern's subclass
/// (`TavernLivingBuildingModule.java:12`, a `LivingBuildingModule` by
/// inheritance, so the `:439` test catches it).
fn living_key(kind: Kind) -> Option<ModuleKey> {
    modules_of(kind)
        .iter()
        .find(|key| matches!(key, ModuleKey::Living | ModuleKey::TavernLiving))
        .copied()
}

/// The raw ceilings of a list of buildings.
///
/// `CitizenManager.java:424` (`calculateMaxCitizens`): level `> 0` only, then
/// the `bed` + `WorkAtHomeBuildingModule` branch (`:433-438`) — the assigned
/// count now, `getModuleMax() - assigned` towards the potential — else the
/// `LivingBuildingModule` branch (`:439-450`): the assigned count when
/// `LOCKED`, the module's capacity otherwise. No floor is put under the
/// spare places, exactly as Java leaves `:437`: an over-staffed hut lowers
/// its own potential back towards its module's capacity, and the per-hut
/// `assigned + (capacity - assigned)` still sums to the capacity. The
/// configuration (`ServerConfiguration.java:129`, default
/// [`MAX_CITIZEN_PER_COLONY_DEFAULT`]) is not read here; [`max_citizens`]
/// applies it.
pub fn calculate_max_citizens(buildings: &[CountedBuilding]) -> Housing {
    let mut max_citizens = 0;
    let mut potential_spare = 0;
    for building in buildings {
        if building.level <= 0 {
            continue;
        }
        let kind = building.kind;
        if accepts(kind, ModuleKey::Bed) {
            if let Some(key) = work_at_home_key(kind) {
                max_citizens += building.assigned;
                potential_spare += capacity_on(kind, key).at(building.level) - building.assigned;
                continue;
            }
        }
        if let Some(key) = living_key(kind) {
            if building.hiring_mode == HiringMode::Locked {
                max_citizens += building.assigned;
            } else {
                max_citizens += capacity_on(kind, key).at(building.level);
            }
        }
    }
    Housing {
        max_citizens,
        potential_max_citizens: max_citizens + potential_spare,
    }
}

/// The research bound, before the housing ceiling is measured against it.
///
/// `CitizenManager.java:515` (`maxCitizensFromResearch`): with no research
/// effect the bound is the configuration alone; with one, it is
/// `max(CITIZEN_LIMIT_DEFAULT, strength)` (`:519`, the strength being the
/// `CITIZEN_CAP` effect's — [`CITIZEN_LIMIT_DEFAULT`] is 25,
/// `CitizenConstants.java:13`) itself bounded by the configuration. The
/// configuration is the caller's `maxCitizenPerColony`
/// (`ServerConfiguration.java:129`, default
/// [`MAX_CITIZEN_PER_COLONY_DEFAULT`] = 250): no configuration is read here.
pub fn max_citizens_from_research(research: Option<i32>, config: i32) -> i32 {
    match research {
        Some(strength) => strength.max(CITIZEN_LIMIT_DEFAULT).min(config),
        None => config,
    }
}

/// `max(1, min(housing, min(research, configuration)))` — the shared bound
/// of `getMaxCitizens` (`CitizenManager.java:503-506`) and
/// `getPotentialMaxCitizens` (`:509-512`). `research` is the `CITIZEN_CAP`
/// effect's strength, or `None` when the colony has no such effect;
/// `config` is `maxCitizenPerColony` (`ServerConfiguration.java:129`,
/// default [`MAX_CITIZEN_PER_COLONY_DEFAULT`]), passed in, never read.
fn bounded(value: i32, research: Option<i32>, config: i32) -> i32 {
    value
        .min(max_citizens_from_research(research, config))
        .min(config)
        .max(1)
}

/// How many citizens the colony may hold now.
///
/// `CitizenManager.java:503` (`getMaxCitizens`):
/// `(int) Math.max(1, Math.min(maxCitizens, Math.min(maxCitizensFromResearch(),
/// config.maxCitizenPerColony)))` — the housing ceiling from
/// [`calculate_max_citizens`], held between 1 and the research bound over
/// the configuration (`ServerConfiguration.java:129`, default
/// [`MAX_CITIZEN_PER_COLONY_DEFAULT`]). Both bounds are arguments; this
/// module reads no configuration and no research tree (`:515` decides what
/// `research` means).
pub fn max_citizens(housing: i32, research: Option<i32>, config: i32) -> i32 {
    bounded(housing, research, config)
}

/// How many citizens the colony could hold once every free bed at home is
/// taken.
///
/// `CitizenManager.java:509` (`getPotentialMaxCitizens`): the same bound as
/// [`max_citizens`] (`:503`) over `potentialMax + newMaxCitizens`, the
/// potential total from [`calculate_max_citizens`] — and the same
/// configuration (`ServerConfiguration.java:129`, default
/// [`MAX_CITIZEN_PER_COLONY_DEFAULT`]) as an argument, never read here.
pub fn potential_max_citizens(potential: i32, research: Option<i32>, config: i32) -> i32 {
    bounded(potential, research, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hut(kind: Kind, level: i32, assigned: i32, hiring_mode: HiringMode) -> CountedBuilding {
        CountedBuilding {
            kind,
            level,
            assigned,
            hiring_mode,
        }
    }

    fn residence(level: i32) -> CountedBuilding {
        hut(Kind::Residence, level, 0, HiringMode::Default)
    }

    #[test]
    fn a_residence_at_level_three_houses_three() {
        // LivingBuildingModule.getModuleMax() is the level (:103-106).
        assert_eq!(
            calculate_max_citizens(&[residence(3)]),
            Housing {
                max_citizens: 3,
                potential_max_citizens: 3
            }
        );
    }

    #[test]
    fn a_hut_nobody_built_houses_nobody_and_the_bound_is_one() {
        assert_eq!(
            calculate_max_citizens(&[residence(0)]),
            Housing {
                max_citizens: 0,
                potential_max_citizens: 0
            },
            "level 0 is skipped before either branch (:431)"
        );
        assert_eq!(max_citizens(0, None, MAX_CITIZEN_PER_COLONY_DEFAULT), 1);
        assert_eq!(
            potential_max_citizens(0, None, MAX_CITIZEN_PER_COLONY_DEFAULT),
            1
        );
    }

    #[test]
    fn a_locked_residence_counts_only_its_assigned_citizens() {
        let locked = hut(Kind::Residence, 5, 2, HiringMode::Locked);
        assert_eq!(
            calculate_max_citizens(&[locked]),
            Housing {
                max_citizens: 2,
                potential_max_citizens: 2
            },
            "LOCKED counts assigned, not the level's capacity (:442-445)"
        );
    }

    #[test]
    fn bed_plus_work_at_home_counts_assigned_now_and_the_rest_as_potential() {
        // Archery: bed + archery_work at level 3, one trainee assigned.
        // now = assigned = 1 ; potential = 1 + (3 - 1) = the module's max (:433-438).
        let archery = hut(Kind::Archery, 3, 1, HiringMode::Default);
        assert_eq!(
            calculate_max_citizens(&[archery]),
            Housing {
                max_citizens: 1,
                potential_max_citizens: 3
            }
        );
    }

    #[test]
    fn guard_modules_are_work_at_home_modules_through_inheritance() {
        // GuardBuildingModule extends WorkAtHomeBuildingModule (:31), so a
        // guard tower takes the first branch: its first module's size limit
        // is the flat (b) -> 1 (BuildingModules.java:570), not the level.
        let tower = hut(Kind::GuardTower, 3, 0, HiringMode::Default);
        assert_eq!(
            calculate_max_citizens(&[tower]),
            Housing {
                max_citizens: 0,
                potential_max_citizens: 1
            }
        );
        let staffed = hut(Kind::GuardTower, 3, 1, HiringMode::Default);
        assert_eq!(
            calculate_max_citizens(&[staffed]),
            Housing {
                max_citizens: 1,
                potential_max_citizens: 1
            }
        );
    }

    #[test]
    fn a_warehouse_counts_nothing_whatever_is_assigned_to_it() {
        // No bed, no module at home, no living module: neither branch (:433, :439).
        let warehouse = hut(Kind::Warehouse, 5, 2, HiringMode::Default);
        assert_eq!(
            calculate_max_citizens(&[warehouse]),
            Housing {
                max_citizens: 0,
                potential_max_citizens: 0
            }
        );
    }

    #[test]
    fn a_tavern_houses_four_at_any_built_level_through_the_living_branch() {
        // TavernLivingBuildingModule extends LivingBuildingModule (:12) and
        // overrides the capacity to a flat 4 once built (:15-18).
        let tavern = hut(Kind::Tavern, 2, 0, HiringMode::Default);
        assert_eq!(
            calculate_max_citizens(&[tavern]),
            Housing {
                max_citizens: 4,
                potential_max_citizens: 4
            }
        );
    }

    #[test]
    fn two_residences_add_up_and_the_rest_is_skipped() {
        let buildings = [
            residence(3),
            residence(2),
            residence(0),
            hut(Kind::Warehouse, 5, 0, HiringMode::Default),
        ];
        assert_eq!(calculate_max_citizens(&buildings).max_citizens, 5);
        assert_eq!(calculate_max_citizens(&buildings).potential_max_citizens, 5);
    }

    #[test]
    fn the_bound_is_one_at_the_bottom_and_the_configuration_at_the_top() {
        // :503 — max(1, min(housing, min(research, config))).
        assert_eq!(max_citizens(0, None, 250), 1);
        assert_eq!(max_citizens(1_000, None, 250), 250);
        assert_eq!(max_citizens(300, None, MAX_CITIZEN_PER_COLONY_DEFAULT), 250);
        assert_eq!(potential_max_citizens(1_000, None, 250), 250);
    }

    #[test]
    fn without_research_the_bound_is_the_configuration_alone() {
        // :515-524 — no CITIZEN_CAP effect, the config answers.
        assert_eq!(max_citizens_from_research(None, 250), 250);
        assert_eq!(max_citizens(100, None, 80), 80);
    }

    #[test]
    fn with_research_the_bound_is_the_strength_raised_to_the_default_and_capped() {
        // :519-520 — max(CITIZEN_LIMIT_DEFAULT, strength), then the config.
        assert_eq!(
            max_citizens_from_research(Some(10), 250),
            CITIZEN_LIMIT_DEFAULT
        );
        assert_eq!(max_citizens_from_research(Some(100), 250), 100);
        assert_eq!(max_citizens_from_research(Some(500), 250), 250);
        assert_eq!(max_citizens(100, Some(100), 80), 80);
        assert_eq!(max_citizens(100, Some(10), 250), CITIZEN_LIMIT_DEFAULT);
    }

    #[test]
    fn the_branch_kinds_are_the_six_at_home_huts_and_the_two_living_huts() {
        let at_home: Vec<Kind> = Kind::ALL
            .iter()
            .copied()
            .filter(|kind| accepts(*kind, ModuleKey::Bed) && work_at_home_key(*kind).is_some())
            .collect();
        assert_eq!(
            at_home,
            vec![
                Kind::Archery,
                Kind::BarracksTower,
                Kind::CombatAcademy,
                Kind::GateHouse,
                Kind::GuardTower,
                Kind::Stable,
            ]
        );
        let living: Vec<Kind> = Kind::ALL
            .iter()
            .copied()
            .filter(|kind| living_key(*kind).is_some())
            .collect();
        assert_eq!(living, vec![Kind::Residence, Kind::Tavern]);
    }
}
