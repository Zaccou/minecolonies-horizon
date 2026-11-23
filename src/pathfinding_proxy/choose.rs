//! Which proxy a body gets, which points it may walk through, and which
//! specialised chain Java would have taken instead.
//!
//! **Two implementations, three differences.** Java's abstract proxy has exactly
//! one subclass per kind of body, and the subclasses differ in three answers:
//! where the points come from, whether height counts, and whether a move waits
//! for the navigator (that last one through an override of
//! `isLivingAtSiteWithMove`). [`Kind`] is those three answers and nothing else.
//!
//! **A citizen reads its own colony, a general entity reads the nearest one and
//! then asks whether it is inside it.** That asymmetry is Java's and it is not a
//! mistake: a citizen walking home may be outside its colony's territory (it is
//! coming back from a far job), so `getWayPoints` never tests where it stands
//! (`EntityCitizenWalkToProxy.java:50-55`); a mercenary has no colony of its own,
//! so it borrows the nearest one only while it stands on that colony's ground
//! (`GeneralEntityWalkToProxy.java:34-39`).

use crate::pathfinding::Pos;

use super::arrival::Gate;

/// The two proxies Java has (`AbstractWalkToProxy.java:17` and its two
/// subclasses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `EntityCitizenWalkToProxy`, built by every citizen AI
    /// (`AbstractEntityAIBasic.java:900-903`).
    Citizen,
    /// `GeneralEntityWalkToProxy`, built by the mercenary
    /// (`EntityMercenary.java:436-444`).
    General,
}

impl Kind {
    /// `careAboutY()`: true for a citizen (`EntityCitizenWalkToProxy.java:58-62`),
    /// false for every other body (`GeneralEntityWalkToProxy.java:44-48`).
    ///
    /// It decides which distance the chain weighs with
    /// (`waypoint::Waypoints::new`) — and, through it, whether a hop a hundred
    /// blocks up is a hop at all.
    pub const fn care_about_y(self) -> bool {
        matches!(self, Kind::Citizen)
    }

    /// Whether a move waits for the navigator to finish. The citizen overrides
    /// `isLivingAtSiteWithMove` with a gate on
    /// `worker.getNavigation().isDone()` (`EntityCitizenWalkToProxy.java:290-302`);
    /// the general entity keeps the parent's unconditional call
    /// (`AbstractWalkToProxy.java:173-181`).
    pub const fn gate(self) -> Gate {
        match self {
            Kind::Citizen => Gate::WhenIdle,
            Kind::General => Gate::Always,
        }
    }

    /// The name this kind is written under in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Citizen => "citizen",
            Kind::General => "general",
        }
    }

    /// `getWayPoints()`: the points a proxy may be chosen from
    /// (`EntityCitizenWalkToProxy.java:48-56` against
    /// `GeneralEntityWalkToProxy.java:30-42`).
    ///
    /// **The body's position is not an argument**: Java's general branch reads
    /// it only to ask `getClosestColony` and `isCoordInColony`, and both answers
    /// are already in the [`ColonyFacts`] — asking again would be a second
    /// lookup that could disagree with the first.
    pub fn points<'a>(self, colony: ColonyFacts<'a>) -> Points<'a> {
        match self {
            // `:50-53`: the citizen's own colony, or nothing at all. It is a
            // memory read (`getColonyOrRegister`), so whether the chunk is
            // loaded says nothing about the answer.
            Kind::Citizen => match colony.colony {
                None => Points::None(NoPoints::NoColony),
                Some(colony) if colony.way_points.is_empty() => {
                    Points::None(NoPoints::NonePlaced)
                }
                Some(colony) => Points::Given(colony.way_points),
            },
            // `:34-39`: the closest colony, and only if the body is inside it.
            // Java's `getChunkAt` would load the chunk it asks about; a mod
            // cannot, so a body whose chunk is not loaded gets no points rather
            // than a guess (`MANQUANT.md` §3).
            Kind::General => {
                if !colony.loaded {
                    return Points::None(NoPoints::Unloaded);
                }
                match colony.colony {
                    None => Points::None(NoPoints::Outside),
                    Some(_) if !colony.inside => Points::None(NoPoints::Outside),
                    Some(colony) if colony.way_points.is_empty() => {
                        Points::None(NoPoints::NonePlaced)
                    }
                    Some(colony) => Points::Given(colony.way_points),
                }
            }
        }
    }
}

/// A colony, as far as the proxy reads it: its way points and nothing else
/// (`Colony.java:130`, read at `EntityCitizenWalkToProxy.java:55`).
#[derive(Clone, Copy, Debug)]
pub struct Colony<'a> {
    /// `wayPoints.keySet()`. **The order is the caller's**: Java hands a
    /// `HashMap` key set, so its order is hash order, and the chain's `:283`
    /// test makes a tie between two points the only place it matters
    /// (`waypoint`'s note on the order).
    pub way_points: &'a [Pos],
}

/// What the caller knows about the colony at the body's position.
#[derive(Clone, Copy, Debug)]
pub struct ColonyFacts<'a> {
    /// The colony the proxy asks about: the citizen's own
    /// (`getColonyOrRegister`, `EntityCitizenWalkToProxy.java:50`), or the one
    /// nearest the body (`ColonyManager.java:481-507`).
    pub colony: Option<&'a Colony<'a>>,
    /// `colony.isCoordInColony(level, pos)` (`Colony.java:1298-1308`): the chunk
    /// the body stands in is owned by that colony. Read by the general branch
    /// only.
    pub inside: bool,
    /// Whether the body's chunk is loaded (`level_is_loaded`,
    /// `crates/horizon-mod-vocab/src/host/levels.rs:373`). Read by the general
    /// branch only.
    pub loaded: bool,
}

impl<'a> ColonyFacts<'a> {
    /// A body standing on a loaded chunk of the colony it is asking about: the
    /// common case, and the one Java answers without a test.
    pub fn inside<'c>(colony: &'c Colony<'c>) -> ColonyFacts<'c> {
        ColonyFacts {
            colony: Some(colony),
            inside: true,
            loaded: true,
        }
    }

    /// A body with no colony to ask.
    pub fn none() -> ColonyFacts<'static> {
        ColonyFacts {
            colony: None,
            inside: false,
            loaded: true,
        }
    }
}

/// The points a chain may use, or the branch that emptied the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Points<'a> {
    /// The colony's points (`:55`).
    Given(&'a [Pos]),
    /// Java's `Collections.emptySet()`, with its reason.
    None(NoPoints),
}

impl<'a> Points<'a> {
    /// The points as a slice: Java's empty set is an empty slice, and a chain
    /// over it answers the target (`AbstractWalkToProxy.java:306`), so an empty
    /// set is a straight walk and not an error.
    pub fn or_empty(self) -> &'a [Pos] {
        match self {
            Points::Given(points) => points,
            Points::None(_) => &[],
        }
    }

    /// Why the set is empty, when it is.
    pub const fn why(self) -> Option<NoPoints> {
        match self {
            Points::Given(_) => None,
            Points::None(why) => Some(why),
        }
    }
}

/// Why Java's `getWayPoints` answered an empty set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPoints {
    /// A citizen whose colony is not registered yet (`:50-53`).
    NoColony,
    /// The body is not inside any colony (`GeneralEntityWalkToProxy.java:36-39`).
    Outside,
    /// The body's chunk is not loaded, so a mod cannot tell
    /// (`crates/horizon-mod-vocab/src/host/levels.rs:330`) — a refusal Java does
    /// not need, because its `getChunkAt` loads the chunk.
    Unloaded,
    /// The colony carries no way point yet (`Colony.java:130`).
    NonePlaced,
}

impl NoPoints {
    /// The name this reason is written under.
    pub const fn name(self) -> &'static str {
        match self {
            NoPoints::NoColony => "no colony",
            NoPoints::Outside => "outside a colony",
            NoPoints::Unloaded => "chunk not loaded",
            NoPoints::NonePlaced => "no way point placed",
        }
    }

    /// The Java line this reason comes from.
    pub const fn source(self) -> &'static str {
        match self {
            NoPoints::NoColony => "EntityCitizenWalkToProxy.java:50-53",
            NoPoints::Outside => "GeneralEntityWalkToProxy.java:36-39",
            NoPoints::Unloaded => "host/levels.rs:330",
            NoPoints::NonePlaced => "Colony.java:130",
        }
    }
}

/// Which job a citizen holds, as far as the specialised proxy cares
/// (`EntityCitizenWalkToProxy.java:68`, `:72`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// `JobMiner` (`:68`).
    Miner,
    /// Any `AbstractJobGuard` (`:72`) — the mine patrol is one of them.
    Guard,
    /// Every other job: no specialised proxy.
    Other,
}

/// Which building the citizen works in (`getWorkBuilding()`, `:67`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// `BuildingMiner` (`:68`).
    Miner,
    /// `AbstractBuildingGuards` (`:74`).
    Guard,
    /// Anything else: `getMinerProxy` is never reached, and the guard's mine
    /// lookup is never tried.
    Other,
}

/// The hut facts `getSpecializedProxy` reads, gathered by the caller.
#[derive(Clone, Copy, Debug)]
pub struct Hut {
    /// The citizen's job (`getColonyJob()`, `:68`, `:72`). Java tests
    /// `job != null` first: a citizen without one takes no specialised branch,
    /// which is [`Job::Other`] here.
    pub job: Job,
    /// Its work building (`getWorkBuilding()`, `:67`). `None` in Java is a
    /// building that is not of the tested kind, i.e. [`Work::Other`].
    pub work: Work,
    /// `getWorkBuilding().getPosition()` (`:70`, `:82`): the hut whose shaft the
    /// miner walks.
    pub at: Pos,
    /// `guardbuilding.getTask().equals(GuardTaskSetting.PATROL_MINE)` (`:77`).
    /// A guard whose task is something else takes the waypoint chain.
    pub patrols_a_mine: bool,
    /// `getMinePos()`, **already resolved to a miner's hut** (`:77-83`): Java
    /// looks the position up in the colony's building manager and accepts it
    /// only when the building there is a `BuildingMiner`. `None` when the guard
    /// patrols nothing or the building there is not a miner's — the caller owns
    /// that lookup (`MANQUANT.md` §2).
    pub mine: Option<Pos>,
}

/// What `getSpecializedProxy` answers (`EntityCitizenWalkToProxy.java:65-88`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specialisation {
    /// Java would walk the miner's shaft instead of the colony's points
    /// (`getMinerProxy`, `:99-231`). **The chain behind it is not ported**
    /// (`MANQUANT.md` §1): the hut is named here and the walk falls back to
    /// Java's own next branch.
    Miner {
        /// The miner hut whose shaft would be walked: the work building for a
        /// miner (`:70`), the patrolled hut for a mine guard (`:82`).
        hut: Pos,
    },
    /// `getSpecializedProxy` answers `null` (`:87`, and
    /// `GeneralEntityWalkToProxy.java:50-55` for every general entity): the way
    /// point chain handles the target.
    None,
}

impl Specialisation {
    /// Whether Java took a branch other than the waypoint chain.
    pub const fn is_specialised(self) -> bool {
        matches!(self, Specialisation::Miner { .. })
    }
}

/// `getSpecializedProxy(target, distanceToPath)` (`:65-88`), in Java's order:
/// the miner first, then the mine patrol, then nothing.
///
/// **What the port can and cannot do with this.** Java's two branches end in the
/// same `getMinerProxy`; the decision itself — which hut, and whether the job and
/// building agree — is pure fact-checking and is ported. The chain it would
/// build needs `MinerLevel`, `MineNode` and `MinerLevelManagementModule`, none of
/// which exists in the port, so the caller is told which hut was chosen and the
/// walk continues with the waypoint chain — which is exactly what Java does when
/// this method answers `null` (`AbstractWalkToProxy.java:237-240`).
pub fn specialised(kind: Kind, hut: Option<&Hut>) -> Specialisation {
    // `GeneralEntityWalkToProxy.java:50-55`: a general entity never has one.
    if kind != Kind::Citizen {
        return Specialisation::None;
    }
    let Some(hut) = hut else {
        return Specialisation::None;
    };

    // `:68`: a miner whose work building is a miner's hut.
    if hut.job == Job::Miner && hut.work == Work::Miner {
        return Specialisation::Miner { hut: hut.at };
    }

    // `:72-86`: a guard. The task has to be the mine patrol, the mine position
    // has to exist and the hut there has to be a miner's — the last test is the
    // caller's, and `hut.mine` is already the resolved answer to it.
    if hut.job == Job::Guard && hut.work == Work::Guard && hut.patrols_a_mine {
        if let Some(mine) = hut.mine {
            return Specialisation::Miner { hut: mine };
        }
    }

    // `:87`: nothing specialised, the chain takes the target.
    Specialisation::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinding::at;

    fn colony(points: &[Pos]) -> Colony<'_> {
        Colony { way_points: points }
    }

    #[test]
    fn a_citizen_counts_height_and_a_general_entity_does_not() {
        assert!(
            Kind::Citizen.care_about_y(),
            "EntityCitizenWalkToProxy.java:58-62"
        );
        assert!(
            !Kind::General.care_about_y(),
            "GeneralEntityWalkToProxy.java:44-48"
        );
    }

    #[test]
    fn only_a_citizen_waits_for_its_navigator() {
        assert_eq!(Kind::Citizen.gate(), Gate::WhenIdle, ":290-302");
        assert_eq!(
            Kind::General.gate(),
            Gate::Always,
            "GeneralEntityWalkToProxy does not override isLivingAtSiteWithMove, so \
             it is the parent's :173-181"
        );
    }

    #[test]
    fn a_citizen_uses_its_colonys_points_even_when_it_stands_outside_them() {
        // `:50-55` never asks `isCoordInColony`: a citizen coming home from a
        // far job is outside its own territory and still walks its points.
        let points = [at(3, 0, 3), at(9, 0, 9)];
        let own = colony(&points);
        let facts = ColonyFacts {
            colony: Some(&own),
            inside: false,
            loaded: true,
        };
        assert_eq!(Kind::Citizen.points(facts), Points::Given(&points));
    }

    #[test]
    fn a_citizen_without_a_colony_gets_no_points_and_says_why() {
        let facts = ColonyFacts::none();
        let points = Kind::Citizen.points(facts);
        assert_eq!(points, Points::None(NoPoints::NoColony));
        assert!(points.or_empty().is_empty(), "Collections.emptySet() (:52)");
        assert_eq!(NoPoints::NoColony.source(), "EntityCitizenWalkToProxy.java:50-53");
    }

    #[test]
    fn a_general_entity_inside_a_colony_borrows_its_points() {
        let points = [at(1, 0, 1)];
        let nearest = colony(&points);
        let facts = ColonyFacts::inside(&nearest);
        assert_eq!(Kind::General.points(facts), Points::Given(&points));
    }

    #[test]
    fn a_general_entity_outside_a_colony_gets_nothing_even_from_the_nearest_one() {
        // `:36-39`: `getClosestColony` finds a colony, `isCoordInColony` says no,
        // and the answer is the empty set — not the distant colony's points.
        let points = [at(1, 0, 1)];
        let nearest = colony(&points);
        let facts = ColonyFacts {
            colony: Some(&nearest),
            inside: false,
            loaded: true,
        };
        let points = Kind::General.points(facts);
        assert_eq!(points, Points::None(NoPoints::Outside));
        assert_eq!(NoPoints::Outside.name(), "outside a colony");
    }

    #[test]
    fn a_body_in_an_unloaded_chunk_is_refused_rather_than_guessed() {
        // Java's `getChunkAt` would load the chunk (`ColonyManager.java:483`);
        // a mod reading it gets `None`, so the port says so instead of answering
        // "outside" — the two are not the same fact.
        let points = [at(1, 0, 1)];
        let nearest = colony(&points);
        let facts = ColonyFacts {
            colony: Some(&nearest),
            inside: true,
            loaded: false,
        };
        assert_eq!(
            Kind::General.points(facts),
            Points::None(NoPoints::Unloaded)
        );
        assert_eq!(NoPoints::Unloaded.source(), "host/levels.rs:330");
    }

    #[test]
    fn a_colony_with_its_last_waypoint_broken_is_a_named_nothing() {
        let empty: [Pos; 0] = [];
        let last = colony(&empty);
        let facts = ColonyFacts::inside(&last);
        assert_eq!(
            Kind::Citizen.points(facts),
            Points::None(NoPoints::NonePlaced)
        );
        assert_eq!(Points::None(NoPoints::NonePlaced).why(), Some(NoPoints::NonePlaced));
        assert_eq!(Points::Given(&[]).why(), None, "given and empty are not the same");
    }

    fn miner_at(pos: Pos) -> Hut {
        Hut {
            job: Job::Miner,
            work: Work::Miner,
            at: pos,
            patrols_a_mine: false,
            mine: None,
        }
    }

    #[test]
    fn a_miner_walks_a_shaft_and_the_hut_is_named() {
        assert_eq!(
            specialised(Kind::Citizen, Some(&miner_at(at(4, 60, 4)))),
            Specialisation::Miner {
                hut: at(4, 60, 4)
            },
            ":68-70: JobMiner in a BuildingMiner"
        );
        assert!(specialised(Kind::Citizen, Some(&miner_at(at(4, 60, 4)))).is_specialised());
    }

    #[test]
    fn a_miners_job_in_someone_elses_hut_is_not_a_shaft() {
        // `:68` needs both halves: `job instanceof JobMiner && building
        // instanceof BuildingMiner`. A miner working in a warehouse gets the
        // chain.
        let hut = Hut {
            work: Work::Other,
            ..miner_at(at(4, 60, 4))
        };
        assert_eq!(specialised(Kind::Citizen, Some(&hut)), Specialisation::None);
    }

    #[test]
    fn a_guard_on_mine_patrol_walks_the_patrolled_shaft() {
        let hut = Hut {
            job: Job::Guard,
            work: Work::Guard,
            at: at(20, 70, 20),
            patrols_a_mine: true,
            mine: Some(at(4, 60, 4)),
        };
        assert_eq!(
            specialised(Kind::Citizen, Some(&hut)),
            Specialisation::Miner {
                hut: at(4, 60, 4)
            },
            ":77-83: the mine position resolves to a miner's hut"
        );
    }

    #[test]
    fn a_guard_on_another_task_keeps_the_waypoint_chain() {
        let hut = Hut {
            job: Job::Guard,
            work: Work::Guard,
            at: at(20, 70, 20),
            patrols_a_mine: false,
            mine: Some(at(4, 60, 4)),
        };
        assert_eq!(
            specialised(Kind::Citizen, Some(&hut)),
            Specialisation::None,
            ":77 wants GuardTaskSetting.PATROL_MINE, and a guard on FOLLOW has none"
        );
    }

    #[test]
    fn a_mine_patrol_over_a_non_miners_building_is_not_a_shaft() {
        // `:80-83`: `getBuilding(getMinePos()) instanceof BuildingMiner`. The
        // caller resolved the lookup and answered `None`, which is the same
        // answer as a mine position pointing at a warehouse.
        let hut = Hut {
            job: Job::Guard,
            work: Work::Guard,
            at: at(20, 70, 20),
            patrols_a_mine: true,
            mine: None,
        };
        assert_eq!(specialised(Kind::Citizen, Some(&hut)), Specialisation::None);
    }

    #[test]
    fn a_general_entity_never_has_a_specialised_proxy() {
        // `GeneralEntityWalkToProxy.java:50-55` returns null whatever the body
        // is, so a mercenary that happens to stand in a miner's hut still walks
        // the waypoint chain.
        assert_eq!(
            specialised(Kind::General, Some(&miner_at(at(4, 60, 4)))),
            Specialisation::None
        );
        assert_eq!(specialised(Kind::Citizen, None), Specialisation::None);
    }
}
