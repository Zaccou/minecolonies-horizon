//! What a command points at: a colony, a citizen, a player — and the facts the
//! colony record does not hold.
//!
//! Java reference: `core/commands/arguments/ColonyIdArgument.java` (the colony),
//! `ColonyIdArgument.getColony` + `CitizenManager.getCivilian`
//! (`CitizenManager.java:484-487`) for a citizen, `GameProfileArgument` +
//! `PlayerList.getPlayer` (`CommandGetRanks.java:60-75`) for a player, and
//! `CitizenData` for the two derived positions this file computes
//! (`getHomePosition`, `CitizenData.java:2126-2149`).
//!
//! **Three resolutions, three refusals — and Java's own asymmetry.**
//!
//! - **The colony** is `super::Fleet::resolve`, the sibling module's: this file
//!   turns its `i32` back into the record, applies the one rule the sibling does
//!   not hold (a number and `@here` are looked up **per dimension**,
//!   `ColonyIdArgument.java:107`, `:139-144`), and wraps its refusal.
//! - **The citizen** is a lookup in **this colony's** roster
//!   (`colony.getCitizenManager().getCivilian(id)`), so a citizen of the colony
//!   next door is *not found* — which is exactly what Java answers: `getCivilian`
//!   is a `Map.get` on the colony's own manager (`CitizenManager.java:484-487`).
//!   Java answers `COMMAND_CITIZEN_NOT_FOUND` and returns 0 (`:45-49`); the port
//!   names the pair it looked for (`MANQUANT.md` §3 says why it adds a line).
//! - **The player** is a name in the profile cache (`Fleet::player`, which
//!   `src/commands/rules.rs:370-375` already keys case-insensitively), and then
//!   an **online** check: Java resolves the profile, then asks
//!   `PlayerList.getPlayer(uuid) == null` and answers `COMMAND_PLAYER_NOT_FOUND`
//!   for a player who is known but absent (`CommandGetRanks.java:70-75`). Two
//!   different failures, two names — and a *name nobody answers to* is silent in
//!   Java (`:61-68` returns 0 with no message), which the port turns into a named
//!   refusal instead of silence.
//!
//! **A [`Sheet`] is what `ICitizenData` holds and the colony record does not**:
//! the live entity, the last position, the home hut, the work hut, the job and
//! the food history. Same shape as `Fleet::with_here`: the caller records the one
//! answer it has, and a citizen with no sheet is a caller's gap, not a guess.

use std::collections::BTreeSet;

use crate::colony::{Building, Colony};
use crate::commands::syntax::ColonyRef;
use crate::commands::{Actor, Fleet};
use crate::jobs::Job;

use super::Refusal;

/// A colony, resolved: the record a command may read.
///
/// The id is the record's own (`Colony.id`), so a caller cannot pass one that
/// disagrees with the record it just resolved.
///
/// **Two of the five options are looked up per dimension, three are not**, and
/// the split is Java's, not a simplification:
///
/// - a **number** is `getColonyByWorld(id, source.getLevel())`
///   (`ColonyIdArgument.java:107`, `:58`), which reads the colony capability of
///   *that* world (`ColonyManager.java:233-243`) — a colony of another dimension
///   is **not found**, and the answer is `COMMAND_COLONY_ID_NOT_FOUND`;
/// - **`@here`** is `getIColony(level, position)` (`:139-144`), the same world;
/// - **`@mine`, a uuid and a name** go through `resolveByOwner`
///   (`:120-127`, `:165`, `:223`, `:246`), and on a server
///   `getIColonyByOwner(w, uuid)` ignores `w` — it answers `getColonyByOwner(uuid)`
///   (`ColonyManager.java:518-520`, which walks **every** colony, `:548-564`), so
///   any dimension.
///
/// So `citizens kill <id> <citizen>` typed in the nether while colony 7 lives in
/// the overworld is refused by Java, and `@mine` from the nether is not.
pub fn resolve_colony<'a>(
    fleet: &'a Fleet,
    reference: &ColonyRef,
    actor: Actor,
    level: &str,
) -> Result<&'a Colony, Refusal> {
    // `ColonyIdArgument.getColony` (`:103-117`): the five options are the
    // sibling module's, and its refusal already carries the message Java sends.
    let id = fleet.resolve(reference, actor).map_err(Refusal::Colony)?;
    let colony = fleet.get(id).expect("resolve answered an id the fleet holds");
    if looked_up_per_dimension(reference) && colony.dimension != level {
        // `:107-113`: the id exists, not in this dimension, so it is not found.
        return Err(Refusal::Colony(crate::commands::Refusal::UnknownColony {
            reference: per_dimension_reference(reference),
        }));
    }
    Ok(colony)
}

/// Whether Java resolves this option against the source's **world**
/// (`ColonyIdArgument.java:107`, `:139-144`) rather than against the owner index,
/// which ignores it (`:120-127`, `ColonyManager.java:518-520`, `:548-564`).
fn looked_up_per_dimension(reference: &ColonyRef) -> bool {
    matches!(reference, ColonyRef::Id(_) | ColonyRef::Here { .. })
}

/// The reference as the refusal names it, in the spelling `Fleet::resolve` uses
/// for the same option, so the line a player reads is the same either way.
fn per_dimension_reference(reference: &ColonyRef) -> String {
    match reference {
        ColonyRef::Id(id) => id.to_string(),
        _ => "@here".to_owned(),
    }
}

/// One citizen of one colony, as `getCivilian` answers it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Citizen {
    /// The colony the citizen was looked for in.
    pub colony: i32,
    /// `citizenData.getId()`.
    pub id: i32,
    /// `citizenData.getName()` — the record's copy, never the entity's.
    pub name: String,
}

/// **The citizen resolution.** `getCivilian(id)` on **this** colony
/// (`CitizenManager.java:484-487`).
///
/// A citizen of another colony, an id that was never handed out and an id of a
/// citizen who was removed are one answer in Java — `null` — and one here:
/// [`Refusal::UnknownCitizen`], which names both numbers.
pub fn citizen(colony: &Colony, id: i32) -> Result<Citizen, Refusal> {
    colony
        .citizens
        .iter()
        .find(|citizen| citizen.id == id)
        .map(|citizen| Citizen {
            colony: colony.id,
            id: citizen.id,
            name: citizen.name.clone(),
        })
        .ok_or(Refusal::UnknownCitizen {
            colony: colony.id,
            id,
        })
}

/// **The player resolution.** A typed name to a uuid, through the profile cache
/// (`CommandGetRanks.java:60-69`).
///
/// Java is silent when the name resolves to nothing; the port refuses by name.
pub fn player(fleet: &Fleet, name: &str) -> Result<u128, Refusal> {
    fleet.player(name).ok_or_else(|| Refusal::UnknownPlayer {
        name: name.to_owned(),
    })
}

/// **The online half.** `PlayerList.getPlayer(uuid) != null`
/// (`CommandGetRanks.java:70`).
pub fn online(online: &BTreeSet<u128>, player: u128, name: &str) -> Result<(), Refusal> {
    if online.contains(&player) {
        Ok(())
    } else {
        Err(Refusal::PlayerOffline {
            name: name.to_owned(),
        })
    }
}

/// A citizen's live entity, as `citizenData.getEntity()` presents it.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Loaded {
    /// `entityCitizen.getUUID()` — the value both `trackPath` toggles compare
    /// (`CommandEntityTrack.java:53`, `CommandCitizenTrack.java:66`).
    /// `None` when the caller has no live entity uuid to report, in which
    /// case `commands_citizen` falls back to its `(colony, citizen)` pair
    /// (`MANQUANT.md` §1 of that module).
    pub uuid: Option<u128>,
    /// `entityCitizen.blockPosition()` (`CommandCitizenInfo.java:58`).
    pub position: [i32; 3],
    /// `entityCitizen.getHealth()` (`:66`), an attribute, not a record.
    pub health: f32,
    /// `entityCitizen.getMaxHealth()` (`:66`).
    pub max_health: f32,
    /// `getStuckHandler().getStuckLevel()` (`:126`).
    pub stuck_level: i32,
    /// The AI's three strings (`:115-118`), which the port cannot produce: no
    /// citizen AI exists here. `None` therefore prints no activity line, which is
    /// Java's own branch when the entity is absent (`:110`).
    pub activity: Option<Activity>,
}

impl Loaded {
    /// An entity with the two positions that are not defaults.
    pub fn new(position: [i32; 3], health: f32, max_health: f32) -> Loaded {
        Loaded {
            uuid: None,
            position,
            health,
            max_health,
            stuck_level: 0,
            activity: None,
        }
    }

    /// The entity's uuid (`entityCitizen.getUUID()`), when the caller has it.
    pub fn with_uuid(mut self, uuid: u128) -> Loaded {
        self.uuid = Some(uuid);
        self
    }

    /// The stuck level, as the navigator's handler reports it.
    pub fn with_stuck_level(mut self, stuck_level: i32) -> Loaded {
        self.stuck_level = stuck_level;
        self
    }

    /// The AI's three strings, when a caller has an AI to read them from.
    pub fn with_activity(mut self, activity: Activity) -> Loaded {
        self.activity = Some(activity);
        self
    }
}

/// The three arguments of `COMMAND_CITIZEN_INFO_ACTIVITY`
/// (`CommandCitizenInfo.java:115-118`): the citizen AI's history, the job's name
/// tag description and the work AI's state history.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Activity {
    /// `getCitizenAI().getHistory()`.
    pub history: String,
    /// `getColonyJob().getNameTagDescription()`.
    pub job: String,
    /// `getWorkAI().getStateAI().getHistory()`.
    pub state: String,
}

/// The food history `COMMAND_CITIZEN_INFO_FOOD` prints
/// (`CommandCitizenInfo.java:129-147`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Food {
    /// `hasFullFoodHistory()`.
    pub full_history: bool,
    /// `getFoodHappinessStats().quality()`.
    pub quality: i32,
    /// `getFoodHappinessStats().diversity()`.
    pub diversity: i32,
    /// `getLastEatenFoods()`, in Java's order — rendered `a, b, c`.
    pub last_eaten: Vec<String>,
}

/// What one citizen's live record holds. **Not** the colony record: every field
/// here is a fact Java reads from `ICitizenData` or from the entity.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Sheet {
    /// The id the sheet belongs to, so a misfiled sheet is refused rather than
    /// read.
    pub citizen: i32,
    /// `citizenData.getEntity()` — `None` when the entity is unloaded,
    /// despawned **or dead**, which Java does not tell apart (`:52-76`).
    pub entity: Option<Loaded>,
    /// `citizenData.getLastPosition()` (`:71`).
    pub last_position: [i32; 3],
    /// `citizenData.getHomeBuilding().getPosition()` (`CitizenData.java:2128-2132`),
    /// when the citizen has a residence. The fallbacks are
    /// [`home_position`]'s.
    pub home: Option<[i32; 3]>,
    /// `citizenData.getWorkBuilding().getPosition()` (`:91`).
    pub work: Option<[i32; 3]>,
    /// `citizenData.getJob()` (`:99`).
    pub job: Option<Job>,
    /// `citizenData.getCitizenFoodHandler()` (`:129`), never null in Java
    /// (`CitizenData.java:363` builds it), optional here so a caller can say
    /// "not read".
    pub food: Option<Food>,
}

impl Sheet {
    /// A sheet with only the two facts every citizen has.
    pub fn new(citizen: i32, last_position: [i32; 3]) -> Sheet {
        Sheet {
            citizen,
            entity: None,
            last_position,
            home: None,
            work: None,
            job: None,
            food: None,
        }
    }

    /// The live entity.
    pub fn with_entity(mut self, entity: Loaded) -> Sheet {
        self.entity = Some(entity);
        self
    }

    /// The residence hut's position.
    pub fn with_home(mut self, at: [i32; 3]) -> Sheet {
        self.home = Some(at);
        self
    }

    /// The work hut's position.
    pub fn with_work(mut self, at: [i32; 3]) -> Sheet {
        self.work = Some(at);
        self
    }

    /// The job.
    pub fn with_job(mut self, job: Job) -> Sheet {
        self.job = Some(job);
        self
    }

    /// The food history.
    pub fn with_food(mut self, food: Food) -> Sheet {
        self.food = Some(food);
        self
    }
}

/// **Where a citizen sleeps**, in Java's fallback order
/// (`CitizenData.java:2126-2149`): the residence (`:2128-2132`), else the tavern
/// **if it is built** (`:2136-2140`), else the town hall (`:2141-2144`), else the
/// colony's centre (`:2145`).
///
/// The last fallback is Java's (`:2145`), not a port invention; the `null` Java
/// answers for a citizen with no colony (`:2148`) cannot happen here because a
/// sheet is only read against a resolved colony.
pub fn home_position(colony: &Colony, sheet: &Sheet) -> [i32; 3] {
    if let Some(home) = sheet.home {
        return home;
    }
    // `getFirstBuildingMatching(b -> b.getBuildingType() == tavern)` and
    // `getBuildingLevel() > 0` (`:2136-2137`).
    if let Some(tavern) = colony
        .buildings
        .iter()
        .find(|building| kind_of(building) == Some(crate::building::Kind::Tavern) && building.level > 0)
    {
        return tavern.at;
    }
    // `colony.getServerBuildingManager().getTownHall().getPosition()` (`:2141-2144`).
    if let Some(hall) = crate::commands::rules::town_hall(colony) {
        return hall;
    }
    // `return colony.getCenter();` (`:2145`).
    colony.center
}

/// The hut a citizen works in, as the colony record knows it — `getWorkBuilding`
/// (`:85-96`) plus the record's own building list.
///
/// `None` when the sheet names no work hut, or when the position it names is not
/// in the record: Java holds the building object, the port holds a position, and
/// a position with no building is a record it must not invent a kind for.
pub fn work_hut(colony: &Colony, sheet: &Sheet) -> Option<crate::building::Kind> {
    let at = sheet.work?;
    colony.building_at(at).and_then(kind_of)
}

/// `getWorkBuilding().hasModule(WorkerBuildingModule.class)`
/// (`CommandCitizenInfo.java:104`).
///
/// `crate::jobs::employment` states the discriminator in its own table: the three
/// modules that are **not** worker modules state no skills
/// (`QuarryModule`, `CourierAssignmentModule` — `employment.rs:647-651`). So "has
/// a worker module" is "has a module that states skills", and a quarry carrier or
/// a warehouse courier prints no job line exactly as in Java.
pub fn has_worker_module(hut: crate::building::Kind) -> bool {
    crate::jobs::employees(hut)
        .map(|modules| modules.iter().any(|module| module.skills().is_some()))
        .unwrap_or(false)
}

/// A building's kind, from either spelling the record may carry: the block id
/// (`minecolonies:blockhuttavern`) or the type path (`minecolonies:tavern`), the
/// same two `super::rules::town_hall` reads (`NbtTagConstants.java:140`).
fn kind_of(building: &Building) -> Option<crate::building::Kind> {
    let path = building
        .kind
        .strip_prefix("minecolonies:")
        .unwrap_or(&building.kind);
    let path = path.strip_prefix("blockhut").unwrap_or(path);
    crate::building::Kind::from_name(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen as RecordCitizen, Rank};
    use crate::commands::rules::Actor;
    use crate::commands::syntax::ColonyRef;
    use crate::building::Kind;

    const OWNER: u128 = 1;
    const STRANGER: u128 = 2;
    /// The level every fixture command runs in: the colony's own dimension, so the
    /// per-dimension lookup of `ColonyIdArgument.java:107` finds it.
    const LEVEL: &str = "minecraft:overworld";

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony.citizens.push(RecordCitizen::new(2, "Bram"));
        colony.citizens.push(RecordCitizen::new(3, "Cato"));
        colony
    }

    fn fleet() -> Fleet {
        Fleet::new(vec![colony()])
            .with_name(OWNER, "Ada")
            .with_here([0, 64, 0], 7)
    }

    #[test]
    fn a_citizen_is_found_by_id_in_the_named_colony() {
        let colony = colony();
        assert_eq!(
            citizen(&colony, 2),
            Ok(Citizen {
                colony: 7,
                id: 2,
                name: "Bram".to_owned()
            })
        );
    }

    #[test]
    fn an_id_no_citizen_carries_is_refused_with_both_numbers() {
        // `getCivilian` answers `null` (`CitizenManager.java:484-487`) and Java
        // prints `COMMAND_CITIZEN_NOT_FOUND` (`CommandCitizenKill.java:47-51`).
        assert_eq!(
            citizen(&colony(), 99),
            Err(Refusal::UnknownCitizen { colony: 7, id: 99 })
        );
    }

    #[test]
    fn a_citizen_of_the_colony_next_door_is_not_found_here() {
        let mut neighbour = Colony::new(8, "Rivertown", "minecraft:overworld", [90, 70, 0], OWNER);
        neighbour.citizens.push(RecordCitizen::new(4, "Dee"));
        // The id exists, and not in colony 7: `getCivilian` never looks across
        // colonies (`CitizenManager.java:484-487`).
        assert_eq!(
            citizen(&colony(), 4),
            Err(Refusal::UnknownCitizen { colony: 7, id: 4 })
        );
    }

    #[test]
    fn a_colony_reference_resolves_to_the_record_and_says_what_it_did_not_find() {
        let fleet = fleet();
        let ada = Actor::player(OWNER);
        let resolved =
            resolve_colony(&fleet, &ColonyRef::Id(7), ada, LEVEL).expect("colony 7");
        assert_eq!((resolved.id, resolved.name.as_str()), (7, "Bridgewater"));
        assert_eq!(
            resolve_colony(&fleet, &ColonyRef::Id(8), ada, LEVEL).map(|colony| colony.id),
            Err(Refusal::Colony(
                crate::commands::Refusal::UnknownColony {
                    reference: "8".to_owned()
                }
            )),
            "`ColonyIdArgument.getColony` names the id it did not find (:108-117)"
        );
    }

    /// `getColonyByWorld(id, source.getLevel())` — `ColonyIdArgument.java:107`
    /// reading the capability of **that** world (`ColonyManager.java:233-243`):
    /// the same id in another dimension is not found. `@mine` is not scoped
    /// (`:120-127`, `ColonyManager.java:518-520`, `:548-564`).
    #[test]
    fn a_numeric_colony_of_another_dimension_is_not_found_but_mine_is() {
        let fleet = fleet();
        let ada = Actor::player(OWNER);
        assert_eq!(
            resolve_colony(&fleet, &ColonyRef::Id(7), ada, "minecraft:the_nether")
                .map(|colony| colony.id),
            Err(Refusal::Colony(
                crate::commands::Refusal::UnknownColony {
                    reference: "7".to_owned()
                }
            ))
        );
        assert_eq!(
            resolve_colony(&fleet, &ColonyRef::Mine, ada, "minecraft:the_nether")
                .map(|colony| colony.id),
            Ok(7),
            "the owner index ignores the level on a server"
        );
        assert_eq!(
            resolve_colony(&fleet, &ColonyRef::Here { at: None }, ada, "minecraft:the_nether")
                .map(|colony| colony.id),
            Err(Refusal::Colony(
                crate::commands::Refusal::UnknownColony {
                    reference: "@here".to_owned()
                }
            ))
        );
    }

    #[test]
    fn a_name_resolves_case_insensitively_and_an_unknown_one_is_named() {
        let fleet = fleet();
        assert_eq!(player(&fleet, "ADA"), Ok(OWNER));
        assert_eq!(
            player(&fleet, "Zoe"),
            Err(Refusal::UnknownPlayer {
                name: "Zoe".to_owned()
            })
        );
    }

    #[test]
    fn a_known_player_who_is_offline_is_a_second_refusal() {
        // `PlayerList.getPlayer(uuid) == null` (`CommandGetRanks.java:70-75`).
        let mut online = BTreeSet::new();
        assert_eq!(
            online_checked(&online, OWNER),
            Err(Refusal::PlayerOffline {
                name: "Ada".to_owned()
            })
        );
        online.insert(OWNER);
        assert_eq!(online_checked(&online, OWNER), Ok(()));
    }

    fn online_checked(players: &BTreeSet<u128>, player: u128) -> Result<(), Refusal> {
        online(players, player, "Ada")
    }

    #[test]
    fn the_home_falls_back_to_the_tavern_then_the_town_hall_then_the_centre() {
        let mut colony = colony();
        let sheet = Sheet::new(1, [1, 64, 1]);
        assert_eq!(
            home_position(&colony, &sheet),
            [0, 70, 0],
            "no residence, no tavern, no town hall: Java's last fallback (:2148)"
        );

        colony.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [4, 71, 4],
            1,
        ));
        assert_eq!(home_position(&colony, &sheet), [4, 71, 4]);

        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttavern", [8, 70, 8], 1));
        assert_eq!(
            home_position(&colony, &sheet),
            [8, 70, 8],
            "the tavern wins when it is built (:2135-2143)"
        );

        let with_home = Sheet::new(1, [1, 64, 1]).with_home([2, 65, 2]);
        assert_eq!(
            home_position(&colony, &with_home),
            [2, 65, 2],
            "the residence wins over the tavern (:2128-2132)"
        );
    }

    #[test]
    fn an_unbuilt_tavern_does_not_take_the_home_over_the_town_hall() {
        let mut colony = colony();
        colony.buildings.push(Building::new(
            "minecolonies:blockhuttownhall",
            [4, 71, 4],
            1,
        ));
        // `getBuildingLevel() > 0` (`CitizenData.java:2139`).
        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttavern", [8, 70, 8], 0));
        assert_eq!(home_position(&colony, &Sheet::new(1, [0, 0, 0])), [4, 71, 4]);
    }

    #[test]
    fn the_work_hut_is_read_from_the_record_and_a_worker_module_is_needed_for_the_job_line() {
        let mut colony = colony();
        colony
            .buildings
            .push(Building::new("minecolonies:blockhutbuilder", [10, 64, 10], 2));
        let sheet = Sheet::new(1, [0, 0, 0]).with_work([10, 64, 10]);
        assert_eq!(work_hut(&colony, &sheet), Some(Kind::Builder));
        assert!(has_worker_module(Kind::Builder));

        // `getWorkBuilding().hasModule(WorkerBuildingModule.class)`
        // (`CommandCitizenInfo.java:104`): a quarry carries `QuarryModule`.
        assert_eq!(work_hut(&colony, &Sheet::new(1, [0, 0, 0])), None);
        assert!(!has_worker_module(Kind::MediumQuarry));
        assert!(
            !has_worker_module(Kind::Warehouse),
            "CourierAssignmentModule is not a WorkerBuildingModule (employment.rs:647-651)"
        );
        assert!(has_worker_module(Kind::Farmer));
    }

    #[test]
    fn a_work_position_that_no_building_holds_names_no_hut() {
        let colony = colony();
        let sheet = Sheet::new(1, [0, 0, 0]).with_work([99, 70, 99]);
        assert_eq!(work_hut(&colony, &sheet), None);
    }

    #[test]
    fn a_fresh_sheet_has_no_entity_no_job_and_no_food() {
        let sheet = Sheet::new(3, [5, 64, -2]);
        assert_eq!(sheet.entity, None);
        assert_eq!(sheet.job, None);
        assert_eq!(sheet.food, None);
        assert_eq!(sheet.last_position, [5, 64, -2]);
        assert_eq!(sheet.citizen, 3);
    }

    #[test]
    fn a_sheet_built_with_its_facts_carries_all_of_them() {
        let entity = Loaded::new([1, 64, 1], 20.0, 20.0)
            .with_stuck_level(4)
            .with_activity(Activity {
                history: "idle".to_owned(),
                job: "Builder".to_owned(),
                state: "idle".to_owned(),
            });
        let sheet = Sheet::new(1, [0, 0, 0])
            .with_entity(entity.clone())
            .with_job(Job::Builder)
            .with_work([10, 64, 10])
            .with_home([2, 65, 2])
            .with_food(Food {
                full_history: false,
                quality: 3,
                diversity: 2,
                last_eaten: vec!["Bread".to_owned()],
            });
        assert_eq!(sheet.entity.as_ref(), Some(&entity));
        assert_eq!(sheet.job, Some(Job::Builder));
        assert_eq!(sheet.home, Some([2, 65, 2]));
        assert_eq!(sheet.food.map(|food| food.quality), Some(3));
    }

    #[test]
    fn a_stranger_resolving_a_colony_does_not_pick_a_rank() {
        // `resolve` is the sibling's: this test only holds that the wrapper keeps
        // `@mine` working for the owner and refusing for a stranger.
        let fleet = fleet();
        assert_eq!(
            resolve_colony(&fleet, &ColonyRef::Mine, Actor::player(OWNER), LEVEL)
                .map(|colony| colony.id),
            Ok(7)
        );
        assert!(resolve_colony(&fleet, &ColonyRef::Mine, Actor::player(STRANGER), LEVEL).is_err());
        assert_eq!(colony().members.rank_of(STRANGER), Rank::Neutral);
    }
}
