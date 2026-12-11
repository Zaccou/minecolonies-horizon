//! The guard hut: where its guards stand, how far they walk, and what they become
//! stronger by.
//!
//! Java reference: `core/colony/buildings/AbstractBuildingGuards.java`, 815 lines,
//! the class behind the guard tower, the barracks tower, the barracks and the
//! gatehouse. What is ported here is the **hut's own state and its arithmetic** —
//! the post, the patrol ring, the timer, the three bonuses — not the guard's
//! decisions, which live in `crate::entity_ai::guard` and take a
//! `BuildingGuards` fact from here.
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | where the guard stands | `guardPos`, default the hut's own id (`:117`) | [`Guard::guard_pos`] |
//! | which points he walks | `patrolTargets` (`:122`) | [`Guard::targets`] |
//! | which point comes next | `getNextPatrolTarget` (`:398-471`) | [`Guard::next_target`] |
//! | when the whole group moves on | `patrolTimer`, `arrivedAtPatrol` (`:336`, `:361-376`) | [`Guard::arrive_at_patrol`] |
//! | how far he may stray | `50 + level × 30` (`:485-488`, `IGuardBuilding.java:15`) | [`patrol_distance`] |
//! | how much tougher | `level × 2` health (`:673-676`) | [`bonus_health`] |
//! | how far he sees | `15 + level × 3` (`:706-709`) | [`bonus_vision`] |
//! | which mine he watches | `minePos`, miner huts only (`:506-521`) | [`Guard::set_mine`] |
//! | where he rallies | `rallyLocation`, 500 blocks of leash (`:565-629`) | [`Rally`] |
//!
//! **Two arithmetic traps, both tested.**
//!
//! 1. `BlockPosUtil.getDistance2D` is **Manhattan**, not Euclidean: `|dx| + |dz|`
//!    (`api/util/BlockPosUtil.java:423-430`). A rally point 300 blocks east and 300
//!    north is 600 away for Java and 424 away for a Euclidean reader — one is out
//!    of range and the other is not.
//! 2. The patrol leash compares the **3-D** distance (`getDistance`, `:447` →
//!    `:453-459`) with a radius, and the comparison is strict: a point exactly at
//!    the leash is inside it.
//!
//! **What is not here, and why.** `getRallyLocation`'s banner branch (`:600-617`)
//! walks a player's inventory for `ItemBannerRallyGuards` and asks the item whether
//! it is active; `setPlayerToFollow` (`:653-666`) builds an AI event target; the
//! guard module's saturation dock (`:642-650`) writes on citizens. None of the
//! three is a rule over the hut's numbers — `MANQUANT.md` §2 names each and what a
//! caller still has to do.

use mod_api::{Compound, Tag};

use crate::building::Kind;
use crate::entity_ai::facts::GuardTask;

use super::nbt::*;
use super::Refusal;

/// `PATROL_BASE_DIST` (`AbstractBuildingGuards.java:97`).
pub const PATROL_BASE_DIST: i32 = 50;
/// `PATROL_DISTANCE` (`api/colony/buildings/IGuardBuilding.java:15`), added per
/// building level by `getPatrolDistance` (`:487`).
pub const PATROL_DISTANCE: i32 = 30;
/// `BONUS_HEALTH_PER_LEVEL` (`:102`).
pub const BONUS_HEALTH_PER_LEVEL: i32 = 2;
/// `VISION_RANGE_PER_LEVEL` (`:107`).
pub const VISION_RANGE_PER_LEVEL: i32 = 3;
/// `BASE_VISION_RANGE` (`:112`).
pub const BASE_VISION_RANGE: i32 = 15;
/// `patrolTimer = 5` when the group moves on (`:394`).
pub const PATROL_TIMER_START: i32 = 5;
/// `patrolTimer = 1` when the first guard arrives and the others get one tick to
/// join (`:364-367`).
pub const PATROL_TIMER_JOIN: i32 = 1;
/// The rally leash: `> 500` blocks of Manhattan distance is out of range
/// (`:578`), unless the `TELESCOPE` research is done.
pub const RALLY_LEASH: i64 = 500;

/// `NBT_PATROL_TARGETS` (`:84`), written at `:258`.
pub const KEY_PATROL_TARGETS: &str = "patrol targets";
/// `NBT_TARGET` (`:85`): the position inside one patrol entry.
pub const KEY_TARGET: &str = "target";
/// `NBT_GUARD` (`:86`): the post, written with `NbtUtils` (`:259`).
pub const KEY_GUARD: &str = "guard";
/// `NBT_MINE_POS` (`:87`).
pub const KEY_MINE_POS: &str = "minePos";
/// `NBT_PLAYER_UUID` (`:88`).
pub const KEY_PLAYER_UUID: &str = "playeruuid";
/// `NBT_JOB` (`:83`) — **declared and never written.** A grep of the file finds the
/// declaration and no `put`; the job comes from the module's `guardType` setting
/// instead (`getTask`, `:301-305`). The port keeps the name so the absence is
/// recorded rather than forgotten.
pub const KEY_JOB: &str = "guardType";

/// The 3-D distance `BlockPosUtil.getDistance` computes (`:453-459`), which is what
/// the patrol leash compares against (`:447`).
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = f64::from(a[0] - b[0]);
    let dy = f64::from(a[1] - b[1]);
    let dz = f64::from(a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// The Manhattan distance on the two horizontal axes, which is what
/// `BlockPosUtil.getDistance2D` answers (`:423-430`) — **not** a Euclidean distance.
pub fn distance_2d(a: [i32; 3], b: [i32; 3]) -> i64 {
    let dx = i64::from(a[0]) - i64::from(b[0]);
    let dz = i64::from(a[2]) - i64::from(b[2]);
    dx.abs() + dz.abs()
}

/// `getPatrolDistance` (`:485-488`).
pub fn patrol_distance(level: i32) -> i32 {
    PATROL_BASE_DIST + level * PATROL_DISTANCE
}

/// `getBonusHealth` (`:673-676`): added to each guard as a health modifier
/// (`:206`), which is the caller's write.
pub fn bonus_health(level: i32) -> i32 {
    level * BONUS_HEALTH_PER_LEVEL
}

/// `GUARD_HEALTH_MOD_BUILDING_NAME` (`CitizenConstants.java:186`): the name
/// `AbstractJobGuard.initEntityValues` gives the building bonus
/// (`AbstractJobGuard.java:77`).
pub const GUARD_HEALTH_MOD_BUILDING_NAME: &str = "MinecoloniesGuardBuildingHP";
/// `GUARD_HEALTH_MOD_CONFIG_NAME` (`CitizenConstants.java:201`): the name
/// `initEntityValues` gives the config multiplier (`AbstractJobGuard.java:79-81`).
pub const GUARD_HEALTH_MOD_CONFIG_NAME: &str = "MinecoloniesGuardConfigHP";

/// The two health modifiers of `AbstractJobGuard.initEntityValues`
/// (`AbstractJobGuard.java:69-83`). `crate::util::attributes::Modifier` carries
/// only a name and an amount — the operation is the attribute's business — so
/// this type carries each operation in its field docs and the caller translates
/// the amount into its own attribute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuardHealth {
    /// `GUARD_HEALTH_MOD_BUILDING_NAME`: `getBonusHealth()` in ADDITION
    /// (`AbstractBuildingGuards.java:673-676`).
    pub building_bonus: f64,
    /// `GUARD_HEALTH_MOD_CONFIG_NAME`: `guardHealthMult - 1.0` in
    /// MULTIPLY_TOTAL — `2.0` on a server doubles a guard's health, `1.0` is
    /// neutral. `guard_health_mult` is a parameter, not a config read: the
    /// caller holds the server setting (`Host::setting`).
    pub config_multiplier: f64,
}

/// Both modifiers `initEntityValues` poses on a guard
/// (`AbstractJobGuard.java:77-81`): the building bonus added, and the server
/// config multiplier minus one in MULTIPLY_TOTAL.
pub fn health_modifiers(level: i32, guard_health_mult: f64) -> GuardHealth {
    GuardHealth {
        building_bonus: f64::from(bonus_health(level)),
        config_multiplier: guard_health_mult - 1.0,
    }
}

/// `getBonusVision` (`:706-709`).
pub fn bonus_vision(level: i32) -> i32 {
    BASE_VISION_RANGE + level * VISION_RANGE_PER_LEVEL
}

/// The square the client draws around the hut: `getClaimRadius() * 16` (`:810-813`),
/// which is [`crate::building::behaviour::claim_radius`] in blocks.
pub fn view_range(claim_radius: i32) -> i32 {
    claim_radius * 16
}

/// A place the guards rally to. Java's `ILocation` has two implementations, an
/// entity's and a fixed one (`EntityLocation`, `StaticLocation`); this keeps the
/// two facts that decide everything — where it is, and whether a player owns it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Rally {
    /// `getInDimensionLocation()`.
    pub at: [i32; 3],
    /// `getDimension()`.
    pub dimension: String,
    /// The player the rally will not outlive, for an `EntityLocation`
    /// (`:584-598`). `None` is a `StaticLocation`.
    pub player: Option<[i32; 4]>,
}

/// Whether the rally point may still be used, or whether Java would clear it.
///
/// Java's condition (`:574-582`), quoted: a point is out of range when it is **not
/// inside this colony** *and* either the `TELESCOPE` research is absent or the
/// Manhattan distance from the colony's centre is over 500. Inside the colony the
/// leash never applies, whatever the distance.
///
/// `in_colony` is the caller's answer to `IColonyManager.getColonyByPosFromDim`
/// plus the id comparison (`:575-576`) — a question about other colonies, which
/// this crate cannot ask. `telescope` is the research effect's strength.
pub fn rally_addressable(rally: &Rally, colony_center: [i32; 3], in_colony: bool, telescope: f64) -> bool {
    let out_of_range =
        !in_colony && (telescope <= 0.0 || distance_2d(rally.at, colony_center) > RALLY_LEASH);
    !out_of_range
}

/// The state `AbstractBuildingGuards` keeps on the hut.
///
/// Nothing here is the guard's own: the citizen's memory has its own patrol point
/// (`crate::entity_ai::guard`), and it asks this record which point comes next.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Guard {
    hut: [i32; 3],
    guard_pos: [i32; 3],
    targets: Vec<[i32; 3]>,
    temp_next: Option<[i32; 3]>,
    last: Option<[i32; 3]>,
    mine: Option<[i32; 3]>,
    rally: Option<Rally>,
    player: Option<[i32; 4]>,
    timer: i32,
    arrived: i32,
}

impl Guard {
    /// A fresh guard hut: the post is the hut itself (`:117`), nothing else is set.
    pub fn new(hut: [i32; 3]) -> Guard {
        Guard {
            hut,
            guard_pos: hut,
            targets: Vec::new(),
            temp_next: None,
            last: None,
            mine: None,
            rally: None,
            player: None,
            timer: 0,
            arrived: 0,
        }
    }

    pub fn hut(&self) -> [i32; 3] {
        self.hut
    }

    /// `getGuardPos` (`:541-545`).
    pub fn guard_pos(&self) -> [i32; 3] {
        self.guard_pos
    }

    /// `setGuardPos` (`:547-551`). No test: **any** position is accepted, including
    /// one outside the colony — the post is a place, not a claim.
    pub fn set_guard_pos(&mut self, at: [i32; 3]) {
        self.guard_pos = at;
    }

    /// The manual patrol ring, in the order the player clicked the points.
    pub fn targets(&self) -> &[[i32; 3]] {
        &self.targets
    }

    /// `addPatrolTarget` (`:683-688`).
    pub fn add_target(&mut self, at: [i32; 3]) {
        self.targets.push(at);
    }

    /// `resetPatrolTargets` (`:693-698`): a new empty list, not a cleared one.
    pub fn reset_targets(&mut self) {
        self.targets = Vec::new();
    }

    /// `tempNextPatrolPoint`, consumed once (`:137`, `:407-412`).
    pub fn set_temp_next(&mut self, at: Option<[i32; 3]>) {
        self.temp_next = at;
    }

    pub fn temp_next(&self) -> Option<[i32; 3]> {
        self.temp_next
    }

    /// The last point handed out, and what `getNextPatrolTarget(false)` answers
    /// (`:402-405`).
    pub fn last(&self) -> Option<[i32; 3]> {
        self.last
    }

    /// The mine being watched, if any.
    pub fn mine(&self) -> Option<[i32; 3]> {
        self.mine
    }

    /// `setMinePos` (`:506-521`): `None` always clears, and a position is only
    /// accepted when a **miner's** hut stands there.
    ///
    /// Java tests `instanceof BuildingMiner` and otherwise does *nothing at all* —
    /// the old position stays. The port refuses instead, because "I asked for that
    /// watchtower and the guard kept the old mine" is exactly the kind of silence
    /// this port names.
    pub fn set_mine(&mut self, at: Option<[i32; 3]>, kind_at: Option<Kind>) -> Result<(), Refusal> {
        match at {
            None => {
                self.mine = None;
                Ok(())
            }
            Some(at) => {
                if kind_at == Some(Kind::Miner) {
                    self.mine = Some(at);
                    Ok(())
                } else {
                    Err(Refusal::NotAMine { at })
                }
            }
        }
    }

    /// The rally point, or `None`.
    pub fn rally(&self) -> Option<&Rally> {
        self.rally.as_ref()
    }

    /// `setRallyLocation` (`:631-651`). The return value is Java's
    /// `reduceSaturation` flag: stopping a rally (`Some` → `None`) docks the
    /// saturation of every assigned citizen below `LOW_SATURATION` (`:642-650`),
    /// which is a write on citizens and belongs to the caller.
    pub fn set_rally(&mut self, rally: Option<Rally>) -> bool {
        let abandoned = self.rally.is_some() && rally.is_none();
        self.rally = rally;
        abandoned
    }

    /// `followPlayerUUID` (`:127`).
    pub fn followed_player(&self) -> Option<[i32; 4]> {
        self.player
    }

    /// The player a `FOLLOW` guard walks behind (`:654-657`). Java also re-registers
    /// an AI event on every assigned citizen (`:658-665`), which is a job write.
    pub fn set_followed_player(&mut self, player: Option<[i32; 4]>) {
        self.player = player;
    }

    pub fn timer(&self) -> i32 {
        self.timer
    }

    pub fn set_timer(&mut self, ticks: i32) {
        self.timer = ticks;
    }

    /// How many guards have reported reaching the current point
    /// (`arrivedAtPatrol`, `:326`).
    pub fn arrived(&self) -> i32 {
        self.arrived
    }

    /// `startPatrolNext` (`:387-396`): the group moves on. Java also records a
    /// statistic here (`:392`), which is a host call.
    pub fn start_patrol_next(&mut self) {
        self.timer = PATROL_TIMER_START;
        self.arrived = 0;
    }

    /// `arrivedAtPatrolPoint` (`:360-376`): the first arrival gives the others one
    /// tick to join, and the group moves on as soon as every assigned guard is
    /// there **or** the timer runs out.
    ///
    /// `assigned` is `getAllAssignedCitizen().size()`, which the hut record does not
    /// hold (one worker per record, `crate::building`); the caller passes it.
    pub fn arrive_at_patrol(&mut self, assigned: usize) {
        if self.arrived == 0 {
            self.timer = PATROL_TIMER_JOIN;
        }
        self.arrived += 1;
        if i32::try_from(assigned).unwrap_or(i32::MAX) <= self.arrived || self.timer <= 0 {
            self.start_patrol_next();
        }
    }

    /// `onColonyTick` (`:338-352`): only a `PATROL` hut counts down, and only a hut
    /// with at least one guard moves on.
    pub fn tick(&mut self, task: GuardTask, assigned: usize) {
        if self.timer > 0 && task == GuardTask::Patrol {
            self.timer -= 1;
            if self.timer <= 0 && assigned > 0 {
                self.start_patrol_next();
            }
        }
    }

    /// `getNextPatrolTarget` (`:398-471`), in Java's order.
    ///
    /// `new_target` is the argument: `false` repeats the last point. `manual` is
    /// `shallPatrolManually()` (`:529-533`), the `PATROL_MODE` setting. `first`
    /// stands for `getAllAssignedCitizen().iterator().next().getLastPosition()`
    /// (`:416`) and `random` for whatever the path job or
    /// `getRandomBuilding` (`:479-482`) produced this tick — `None` when the job is
    /// still running (`:423-433`).
    ///
    /// **The empty hut.** Java calls `.next()` on an empty iterator and throws
    /// `NoSuchElementException` (`:416`); the port answers
    /// [`Refusal::NoGuardAssigned`].
    pub fn next_target(
        &mut self,
        new_target: bool,
        manual: bool,
        first: Option<[i32; 3]>,
        random: Option<[i32; 3]>,
        level: i32,
    ) -> Result<[i32; 3], Refusal> {
        if !new_target {
            if let Some(last) = self.last {
                return Ok(last);
            }
        }
        // The temporary point is consumed, wherever it came from (`:407-412`).
        if let Some(temp) = self.temp_next.take() {
            self.last = Some(temp);
            return Ok(temp);
        }
        let Some(last) = self.last else {
            // The very first point is where the guard already stands (`:414-418`).
            let Some(first) = first else {
                return Err(Refusal::NoGuardAssigned);
            };
            self.last = Some(first);
            return Ok(first);
        };
        // Not manual, or no point registered: walk wherever the tick chose
        // (`:420-455`). A point beyond the leash sends the guard home instead.
        if !manual || self.targets.is_empty() {
            if let Some(pos) = random {
                if distance(pos, self.hut) > f64::from(patrol_distance(level)) {
                    self.last = Some(self.hut);
                } else {
                    self.last = Some(pos);
                }
            }
            return Ok(self.last.unwrap_or(last));
        }
        // The manual ring (`:457-470`): the next registered point, wrapping once.
        let next = match self.targets.iter().position(|held| *held == last) {
            Some(index) if index + 1 < self.targets.len() => self.targets[index + 1],
            Some(_) => self.targets[0],
            None => self.targets[0],
        };
        self.last = Some(next);
        Ok(next)
    }

    /// What a save carries (`:245-271`): the patrol ring, the post, the mine, the
    /// followed player.
    ///
    /// **Not saved**, because Java writes none of them: `patrolTimer`,
    /// `arrivedAtPatrol`, `lastPatrolPoint`, `tempNextPatrolPoint` and the rally
    /// point. A reload therefore starts with no rally and a stopped timer — the
    /// rally has to be given again, which is Java's behaviour and not a port gap.
    pub fn to_compound(&self) -> Compound {
        let targets = Tag::List(
            self.targets
                .iter()
                .map(|at| Tag::Compound(Compound::from([(KEY_TARGET.into(), position(*at))])))
                .collect(),
        );
        let mut data = Compound::from([
            (KEY_PATROL_TARGETS.into(), targets),
            // `NbtUtils.writeBlockPos` (`:259`): capitalised.
            (KEY_GUARD.into(), position_upper(self.guard_pos)),
        ]);
        if let Some(mine) = self.mine {
            data.insert(KEY_MINE_POS.into(), position_upper(mine));
        }
        if let Some(player) = self.player {
            data.insert(KEY_PLAYER_UUID.into(), uuid(player));
        }
        data
    }

    /// Reads a guard hut. The post is read **unconditionally**, as Java reads it
    /// (`:232`): a save without the `guard` key puts the post at the origin, because
    /// `getCompound` answers an empty compound and `readBlockPos` answers three
    /// zeros. The port keeps that and a test holds it.
    pub fn from_compound(hut: [i32; 3], data: &Compound) -> Guard {
        let mut guard = Guard::new(hut);
        if let Some(Tag::List(entries)) = data.get(&KEY_PATROL_TARGETS.into()) {
            for entry in entries {
                if let Tag::Compound(compound) = entry {
                    if let Some(at) = compound
                        .get(&KEY_TARGET.into())
                        .and_then(|tag| position_upper_of(tag).or_else(|| position_of(tag)))
                    {
                        guard.targets.push(at);
                    }
                }
            }
        }
        guard.guard_pos = position_either(data, KEY_GUARD).unwrap_or([0, 0, 0]);
        guard.mine = position_either(data, KEY_MINE_POS);
        guard.player = data.get(&KEY_PLAYER_UUID.into()).and_then(uuid_of);
        guard
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUT: [i32; 3] = [10, 70, -3];
    const MINE: [i32; 3] = [40, 30, 8];

    fn guard() -> Guard {
        let mut guard = Guard::new(HUT);
        guard.add_target([20, 70, -3]);
        guard.add_target([20, 70, 4]);
        guard.add_target([11, 70, 4]);
        guard
    }

    #[test]
    fn the_three_bonuses_are_the_java_formulas() {
        assert_eq!(patrol_distance(0), 50, "50 + 0 × 30");
        assert_eq!(patrol_distance(1), 80, "AbstractBuildingGuards.java:487");
        assert_eq!(patrol_distance(5), 200);
        assert_eq!(bonus_health(0), 0);
        assert_eq!(bonus_health(3), 6, "level × 2 (:675)");
        assert_eq!(bonus_vision(0), 15, "15 + 0 × 3 (:708)");
        assert_eq!(bonus_vision(5), 30);
        assert_eq!(view_range(2), 32, "claim radius 2 → 32 blocks (:812)");
    }

    #[test]
    fn health_modifiers_are_the_two_init_entity_values() {
        // Level 0, neutral config: nothing added, nothing multiplied.
        let neutral = health_modifiers(0, 1.0);
        assert_eq!(neutral.building_bonus, 0.0);
        assert_eq!(neutral.config_multiplier, 0.0);
        // Level 5 only: 5 × 2 added, config still neutral.
        let raised = health_modifiers(5, 1.0);
        assert_eq!(raised.building_bonus, 10.0);
        assert_eq!(raised.config_multiplier, 0.0);
        // A server at 2.0 doubles guard health: +100 % in MULTIPLY_TOTAL.
        let doubled = health_modifiers(5, 2.0);
        assert_eq!(doubled.building_bonus, 10.0);
        assert_eq!(doubled.config_multiplier, 1.0);
        // Java subtracts: 0.5 - 1.0, never the raw multiplier.
        let halved = health_modifiers(3, 0.5);
        assert_eq!(halved.building_bonus, 6.0);
        assert_eq!(halved.config_multiplier, -0.5);
        // The names must differ, or `add_health_modifier` removes one when
        // posing the other (`src/util/attributes.rs:131`).
        assert_ne!(
            GUARD_HEALTH_MOD_BUILDING_NAME, GUARD_HEALTH_MOD_CONFIG_NAME,
            "CitizenConstants.java:186 vs :201"
        );
    }

    #[test]
    fn a_fresh_hut_has_its_post_on_itself_and_no_ring() {
        let guard = Guard::new(HUT);
        assert_eq!(guard.guard_pos(), HUT, ":117 — `BlockPos guardPos = this.getID()`");
        assert!(guard.targets().is_empty());
        assert_eq!(guard.mine(), None);
        assert_eq!(guard.last(), None);
        assert_eq!(guard.timer(), 0);
        assert_eq!(guard.followed_player(), None);
    }

    #[test]
    fn the_patrol_ring_wraps_and_a_point_it_does_not_hold_restarts_it() {
        let mut guard = guard();
        // First call: no last point, so the assigned guard's own position (`:416`).
        assert_eq!(
            guard.next_target(true, true, Some([30, 70, 0]), None, 1),
            Ok([30, 70, 0])
        );
        // The last point is not in the ring, so the ring starts at its first entry
        // (`:469-470`).
        assert_eq!(
            guard.next_target(true, true, None, None, 1),
            Ok([20, 70, -3])
        );
        assert_eq!(guard.next_target(true, true, None, None, 1), Ok([20, 70, 4]));
        assert_eq!(guard.next_target(true, true, None, None, 1), Ok([11, 70, 4]));
        assert_eq!(
            guard.next_target(true, true, None, None, 1),
            Ok([20, 70, -3]),
            "the last point wraps to the first (`:461-464`)"
        );
        // `false` repeats, and does not consume the temporary point.
        guard.set_temp_next(Some([99, 70, 99]));
        assert_eq!(guard.next_target(false, true, None, None, 1), Ok([20, 70, -3]));
        assert_eq!(guard.next_target(true, true, None, None, 1), Ok([99, 70, 99]));
        assert_eq!(guard.temp_next(), None, "consumed once (`:407-412`)");
    }

    #[test]
    fn a_hut_with_no_guard_and_no_last_point_names_the_refusal() {
        // Java throws NoSuchElementException here (`:416`).
        let mut guard = Guard::new(HUT);
        assert_eq!(
            guard.next_target(true, true, None, None, 1),
            Err(Refusal::NoGuardAssigned)
        );
        assert_eq!(guard.last(), None, "a refusal writes nothing");
    }

    #[test]
    fn an_automatic_point_beyond_the_leash_sends_the_guard_home() {
        let mut guard = Guard::new(HUT);
        guard.last = Some(HUT);
        // Level 1 → leash 80. Exactly 80 away is inside (strict `>`), 81 is not.
        assert_eq!(
            guard.next_target(true, false, None, Some([90, 70, -3]), 1),
            Ok([90, 70, -3])
        );
        assert_eq!(
            guard.next_target(true, false, None, Some([91, 70, -3]), 1),
            Ok(HUT),
            "past the leash, the hut becomes the point (`:447-451`)"
        );
        // The leash is three-dimensional: 60 up and 60 along is 84.8 away, not 60.
        assert_eq!(
            guard.next_target(true, false, None, Some([70, 130, -3]), 1),
            Ok(HUT)
        );
        // A tick that produced nothing keeps the last point (`:454`).
        assert_eq!(guard.next_target(true, false, None, None, 1), Ok(HUT));
    }

    #[test]
    fn a_manual_hut_with_no_point_falls_back_to_the_automatic_branch() {
        let mut guard = Guard::new(HUT);
        guard.last = Some(HUT);
        // `manual && targets.isEmpty()` still takes the automatic branch (`:420`).
        assert_eq!(
            guard.next_target(true, true, None, Some([11, 70, -3]), 5),
            Ok([11, 70, -3])
        );
    }

    #[test]
    fn the_first_arrival_gives_the_others_one_tick_and_the_last_one_moves_the_group() {
        let mut guard = guard();
        // One guard assigned: he arrives, everyone is there, the group moves on.
        guard.arrive_at_patrol(1);
        assert_eq!(guard.timer(), PATROL_TIMER_START);
        assert_eq!(guard.arrived(), 0);

        // Three assigned: the first arrival starts a one-tick wait.
        guard.arrive_at_patrol(3);
        assert_eq!(guard.timer(), PATROL_TIMER_JOIN, "(`:364-367`)");
        assert_eq!(guard.arrived(), 1);
        guard.arrive_at_patrol(3);
        assert_eq!(guard.arrived(), 2, "still waiting");
        guard.arrive_at_patrol(3);
        assert_eq!(guard.arrived(), 0, "everyone is there, next point (`:371`)");
        assert_eq!(guard.timer(), PATROL_TIMER_START);
    }

    #[test]
    fn the_tick_counts_down_only_on_patrol_and_only_with_a_guard() {
        let mut guard = guard();
        guard.set_timer(2);
        guard.tick(GuardTask::Guard, 1);
        assert_eq!(guard.timer(), 2, "only a PATROL hut counts down (`:343`)");
        guard.tick(GuardTask::Patrol, 0);
        assert_eq!(guard.timer(), 1);
        guard.tick(GuardTask::Patrol, 0);
        assert_eq!(guard.timer(), 0, "a hut with nobody in it does not move on");
        guard.set_timer(1);
        guard.tick(GuardTask::Patrol, 2);
        assert_eq!(guard.timer(), PATROL_TIMER_START, "someone is there: next point");
    }

    #[test]
    fn a_mine_is_only_a_miners_hut_and_clearing_always_works() {
        let mut guard = Guard::new(HUT);
        assert_eq!(guard.set_mine(Some(MINE), Some(Kind::Miner)), Ok(()));
        assert_eq!(guard.mine(), Some(MINE));
        assert_eq!(
            guard.set_mine(Some([50, 30, 8]), Some(Kind::GuardTower)),
            Err(Refusal::NotAMine { at: [50, 30, 8] })
        );
        assert_eq!(guard.mine(), Some(MINE), "a refusal leaves the old mine");
        assert_eq!(guard.set_mine(None, Some(Kind::GuardTower)), Ok(()));
        assert_eq!(guard.mine(), None, "null clears whatever the building is");
    }

    #[test]
    fn stopping_a_rally_is_the_only_thing_that_docks_saturation() {
        let mut guard = Guard::new(HUT);
        let rally = Rally {
            at: [12, 70, -3],
            dimension: "minecraft:overworld".into(),
            player: Some([1, 2, 3, 4]),
        };
        assert!(!guard.set_rally(Some(rally.clone())), "starting a rally docks nothing");
        assert!(!guard.set_rally(Some(rally)), "replacing one docks nothing either");
        assert!(guard.set_rally(None), "stopping one does (`:634-638`)");
        assert_eq!(guard.rally(), None);
        assert!(!guard.set_rally(None), "and stopping nothing docks nothing");
    }

    #[test]
    fn the_rally_leash_is_manhattan_and_the_telescope_lifts_it() {
        let centre = [0, 70, 0];
        let at = |x: i32, z: i32| Rally {
            at: [x, 70, z],
            dimension: "minecraft:overworld".into(),
            player: None,
        };
        // Inside the colony the leash never applies, whatever the distance and even
        // without the research: `:576` only enters the test outside.
        assert!(rally_addressable(&at(9000, 9000), centre, true, 0.0));
        // Outside it and **without** `TELESCOPE`, any point is out of range — the
        // two conditions are joined by `||` (`:578`), not by `&&`.
        assert!(!rally_addressable(&at(1, 0), centre, false, 0.0));
        assert!(!rally_addressable(&at(300, 0), centre, false, 0.0));
        // With the research, 500 is the bound and the comparison is strict.
        assert!(rally_addressable(&at(300, 0), centre, false, 1.0));
        assert!(rally_addressable(&at(500, 0), centre, false, 1.0));
        assert!(!rally_addressable(&at(501, 0), centre, false, 1.0));
        // The formula is |dx| + |dz|: 300 east and 300 north is 600 for Java
        // (`BlockPosUtil.java:423-430`), while a Euclidean reader would call it 424
        // and keep a point Java drops.
        assert!(!rally_addressable(&at(300, 300), centre, false, 1.0));
        assert_eq!(distance_2d([300, 70, 300], centre), 600);
        // The research lifts the leash, it does not remove the bound.
        assert!(!rally_addressable(&at(5000, 5000), centre, false, 1.0));
    }

    #[test]
    fn a_guard_hut_round_trips_with_its_ring_the_post_and_the_mine() {
        let mut guard = guard();
        guard.set_guard_pos([20, 70, 0]);
        guard.set_mine(Some(MINE), Some(Kind::Miner)).expect("a miner's hut");
        guard.set_followed_player(Some([7, 8, 9, 10]));

        let data = guard.to_compound();
        // The ring is a list of `{target: {x,y,z}}`, lower case (`:254`); the post
        // and the mine are capitalised (`:259`, `:262`).
        let Tag::List(entries) = data.get(&KEY_PATROL_TARGETS.into()).expect("the ring") else {
            panic!("a patrol ring is a List")
        };
        assert_eq!(entries.len(), 3);
        let read = Guard::from_compound(HUT, &data);
        assert_eq!(read, guard);
        assert_eq!(read.targets(), guard.targets());
        assert_eq!(read.guard_pos(), [20, 70, 0]);
        assert_eq!(read.mine(), Some(MINE));
        assert_eq!(read.followed_player(), Some([7, 8, 9, 10]));
    }

    #[test]
    fn the_timer_and_the_rally_are_not_saved_and_a_post_with_no_key_is_the_origin() {
        let mut guard = guard();
        guard.set_timer(3);
        guard.set_rally(Some(Rally {
            at: [1, 2, 3],
            dimension: "minecraft:overworld".into(),
            player: None,
        }));
        let data = guard.to_compound();
        assert!(data.get(&KEY_MINE_POS.into()).is_none(), "no mine, no key");
        assert!(
            data.get(&KEY_PLAYER_UUID.into()).is_none(),
            "no follower, no key"
        );
        let read = Guard::from_compound(HUT, &data);
        assert_eq!(read.timer(), 0, "the timer is not saved (:245-271)");
        assert_eq!(read.rally(), None, "nor is the rally");
        // Java reads the post unconditionally (`:232`), so a save without the key
        // puts it at 0,0,0.
        let bare = Compound::from([(KEY_PATROL_TARGETS.into(), Tag::List(Vec::new()))]);
        assert_eq!(Guard::from_compound(HUT, &bare).guard_pos(), [0, 0, 0]);
        assert!(Guard::from_compound(HUT, &Compound::new()).targets().is_empty());
    }

    #[test]
    fn the_four_tasks_are_the_ones_the_ai_and_the_window_already_name() {
        // This module adds no third copy: it reads the AI's enum. The window's copy
        // (`ui_window_12::guards::GuardTask`) states the saved key of each value, so
        // this test is where a value added to one and not the other shows up.
        use crate::ui_window_12::guards::GuardTask as WindowTask;
        for (ai, window) in [
            (GuardTask::Guard, WindowTask::Guard),
            (GuardTask::Patrol, WindowTask::Patrol),
            (GuardTask::Follow, WindowTask::Follow),
            (GuardTask::PatrolMine, WindowTask::PatrolMine),
        ] {
            assert_eq!(
                window.key(),
                format!(
                    "com.minecolonies.core.guard.setting.{}",
                    ai.java_name().to_lowercase()
                ),
                "{ai:?} is saved under the window's key, not another one"
            );
        }
    }
}
