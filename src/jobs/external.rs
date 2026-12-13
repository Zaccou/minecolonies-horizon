//! The external work station a job declares beside its hut, if any.
//!
//! Java reference: `api/colony/jobs/IJobWithExternalWorkStations.java:13-18`
//! (one member, `getWorkStations`, returning the buildings a citizen works
//! at besides the hut that hired it), implemented by
//! `core/colony/jobs/JobQuarrier.java:93-97` — the quarry `findQuarry()`
//! already found, as a one-element list, or an empty list when there is none.
//! The consumer is `core/colony/buildings/modules/BuildingResourcesModule.java:149`,
//! which walks these stations as an expanded inventory of the building; that
//! consumer is not ported yet (`jobs/MANQUANT.md` §5), so the station is
//! offered here and read by nobody.
//!
//! **A position, not a building.** Java returns `List<IBuilding>`; this
//! module owns no building handle, and the quarrier's facts carry exactly one
//! quarry (`crate::quarrier::facts::QuarrierFacts::quarry`, the `null` of
//! `findQuarry()` when absent). The station is therefore that quarry's
//! position — never a list of buildings invented to look complete.

use crate::ai::facts::Pos;
use crate::quarrier::facts::QuarrierFacts;

use super::job::Job;

/// Java's `IJobWithExternalWorkStations` (`api/colony/jobs/IJobWithExternalWorkStations.java:13-18`):
/// the contract of a job that works at a station outside its hut, with its
/// single member ported as [`IJobWithExternalWorkStations::get_work_stations`].
pub trait IJobWithExternalWorkStations {
    /// `getWorkStations()` (`JobQuarrier.java:93-97`): the stations this job
    /// declares — one for a quarrier whose facts carry a quarry, none
    /// otherwise. Java's consumer walks the result at
    /// `BuildingResourcesModule.java:149`; that reading is not ported yet.
    fn get_work_stations(self, facts: &QuarrierFacts) -> Vec<Pos>;
}

impl IJobWithExternalWorkStations for Job {
    fn get_work_stations(self, facts: &QuarrierFacts) -> Vec<Pos> {
        external_work_stations(self, facts)
    }
}

/// The external work stations of `job`, read from `facts`.
///
/// Only the quarrier declares one (`JobQuarrier.java:93-97`): when its facts
/// carry the quarry `findQuarry()` found, the answer is that quarry's
/// position alone; a quarrier with `quarry: None`, and every other job —
/// even handed quarrier facts — answer no station, the way Java's
/// `instanceof IJobWithExternalWorkStations` check at
/// `BuildingResourcesModule.java:149` answers nothing for the other jobs.
///
/// The result is offered, not consumed: `BuildingResourcesModule` is not
/// ported, so no caller reads this station as an expanded inventory yet
/// (`jobs/MANQUANT.md` §5).
pub fn external_work_stations(job: Job, facts: &QuarrierFacts) -> Vec<Pos> {
    match job {
        Job::Quarrier => match &facts.quarry {
            Some(quarry) => vec![quarry.position],
            None => Vec::new(),
        },
        _ => Vec::new(),
    }
}

#[cfg(test)]
use crate::quarrier::facts::QuarryFacts;

/// The one test quarry shared by the quarrier scenarios and this module's
/// tests: a hut at `(10, 64, 10)`, not finished. When [`QuarryFacts`] gains
/// a field, this is the only place to update.
#[cfg(test)]
pub(crate) fn quarry() -> QuarryFacts {
    QuarryFacts {
        position: Pos::new(10, 64, 10),
        finished: false,
        building_level: 1,
        schematic_name: "mine".to_string(),
        blueprint_path: "infrastructure/mineshafts/mine.blueprint".to_string(),
        has_tile_entity: true,
        first_zero_tag: None,
        structure_pack: "minecolonies".to_string(),
        rotation: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts_with_quarry() -> QuarrierFacts {
        QuarrierFacts {
            quarry: Some(quarry()),
            ..QuarrierFacts::default()
        }
    }

    #[test]
    fn quarrier_with_quarry_returns_one_station_at_quarry_position() {
        let facts = facts_with_quarry();
        let stations = external_work_stations(Job::Quarrier, &facts);
        assert_eq!(stations, vec![Pos::new(10, 64, 10)]);
        assert_eq!(
            Job::Quarrier.get_work_stations(&facts),
            vec![Pos::new(10, 64, 10)]
        );
    }

    #[test]
    fn quarrier_without_quarry_returns_no_station() {
        let facts = QuarrierFacts::default();
        assert_eq!(
            external_work_stations(Job::Quarrier, &facts),
            Vec::<Pos>::new()
        );
    }

    #[test]
    fn non_quarrier_returns_no_station_even_with_quarry_facts() {
        let facts = facts_with_quarry();
        assert_eq!(
            external_work_stations(Job::Miner, &facts),
            Vec::<Pos>::new()
        );
        assert_eq!(Job::Builder.get_work_stations(&facts), Vec::<Pos>::new());
    }
}
