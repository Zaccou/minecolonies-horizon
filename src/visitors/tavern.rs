//! When a guest is due, how many the tavern holds, and what a death postpones.
//!
//! Java reference: `core/colony/buildings/modules/TavernBuildingModule.java`
//! (`onColonyTick` `:147-168`, `removeCitizen` `:403-407`, `onDestroyed`
//! `:307-313`) and the single line of `VisitorCitizen.die` that touches it
//! (`:571-576`).
//!
//! **The arrival clock is a countdown in game ticks, read on a slow tick.**
//! `onColonyTick` runs on `worldTickSlow`, "Called every 500 ticks, for slower
//! updates" (`Colony.java:485-486`), and takes **500** off `noVisitorTime` whenever
//! it is above zero (`:157-160`). So the field's unit is one game tick, its step is
//! one colony tick, and the twenty-five seconds between two decrements is the
//! granularity of everything below.
//!
//! | Number | Value | Wall clock | Java |
//! | --- | ---: | --- | --- |
//! | the field at construction | 10 000 | 8 min 20 s | `:95` |
//! | one decrement | 500 | 25 s | `:159` |
//! | the next delay, level 1, full colony | 9 000..11 999 | 7 min 30 s..10 min | `:165-166` |
//! | the next delay, level 1, empty colony | 3 000..5 999 | 2 min 30 s..5 min | `:166`, `citizens = 0` |
//! | after a guest dies | 30 000..34 999 | 25 min..29 min 10 s | `VisitorCitizen.java:575` |
//!
//! **The delay formula is integer arithmetic and the order is the rule** (`:165-166`):
//!
//! ```text
//! noVisitorTime = rand.nextInt(3000) + (6000 / level) * citizens / maxCitizens
//! ```
//!
//! `6000 / level` is divided **first**, then multiplied by the citizen count, then
//! divided by the cap. Three integer divisions that do not commute: at level 7 with
//! seven citizens and a cap of three, Java answers `1999` where the left-to-right
//! `6000 * 7 / (3 * 7)` would answer `2000`. [`reschedule`] reproduces Java's order,
//! and a test pins the difference.
//!
//! **The countdown goes negative and stays there.** `:157` tests
//! `if (noVisitorTime > 0)` **strictly**, so a field at 200 is decremented to `-300`
//! and never decremented again — and `-300` is what `serializeNBT` writes
//! (`:255`). [`Tavern::tick`] reproduces that instead of clamping at zero: the
//! saved value is part of the state a reload reads back.
//!
//! **Two capacities, and they are not the same number.** A tavern **houses 4**
//! (`:105`, and `TavernLivingBuildingModule.java:15-18`) and **hosts 3 guests per
//! level** (`:162`, `externalCitizens.size() < 3 * level`). Both already exist as
//! formulas in `crate::colony_buildings::capacity` and are read from there rather
//! than restated; at level 1 the tavern beds four citizens and hosts three guests.
//!
//! **The death penalty can make the next guest arrive *sooner*.** `die` **assigns**
//! `rand.nextInt(5000) + 30000` (`VisitorCitizen.java:575`); it does not take a
//! maximum. A colony that had just reserved a 34 000-tick pause (the tail of the
//! reschedule range plus a death) has it replaced by 30 000..34 999, so a death at
//! the wrong moment *shortens* the wait. Java's own branch is additionally dead as
//! written — `getHomeBuilding() instanceof TavernBuildingModule` compares a
//! building to a module (`entity::visitor::lifecycle::died` names it) — so the rule
//! below is the one the neighbouring code intends (`:168`), and the arithmetic is
//! the same either way.

use crate::building::Kind as BuildingKind;
use crate::colony_buildings::{ModuleKey, capacity_on};
use crate::manager_06::COLONY_TICK;

/// `noVisitorTime` at construction (`TavernBuildingModule.java:95`).
pub const NO_VISITOR_TIME_START: i32 = 10_000;
/// Where it is written.
pub const NO_VISITOR_TIME_START_SOURCE: &str = "TavernBuildingModule.java:95";

/// The spread of the draw that follows a successful arrival
/// (`:165`, `rand.nextInt(3000)`).
pub const RESCHEDULE_SPREAD: i32 = 3_000;
/// The per-level numerator (`:166`, `6000 / building.getBuildingLevel()`).
pub const RESCHEDULE_PER_LEVEL: i32 = 6_000;

/// The base of the pause after a guest dies (`VisitorCitizen.java:575`).
pub const DEATH_PENALTY_BASE: i32 = 30_000;
/// Its spread (`:575`, `nextInt(5000)`).
pub const DEATH_PENALTY_SPREAD: i32 = 5_000;

/// Why the tavern could not answer. Each variant is a name, never an English
/// sentence in the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The hut is not built, so `6000 / level` would divide by zero. Java never
    /// asks: the spawn is behind `building.getBuildingLevel() > 0` (`:162`).
    NoTavern { level: i32 },
    /// A colony cap of zero would divide by zero as well. `getMaxCitizens` clamps
    /// to 1 (`CitizenManager.java:505`), but a caller may hand in a raw field.
    NoCitizenCap { cap: i32 },
    /// A draw outside `0..spread`. `nextInt` cannot produce one; a caller can.
    DrawOutOfRange { draw: i32 },
}

impl Refusal {
    /// The namespaced name, value included.
    pub fn name(self) -> String {
        match self {
            Self::NoTavern { level } => format!("visitors.tavern.refusal.no_tavern({level})"),
            Self::NoCitizenCap { cap } => format!("visitors.tavern.refusal.no_citizen_cap({cap})"),
            Self::DrawOutOfRange { draw } => {
                format!("visitors.tavern.refusal.draw_out_of_range({draw})")
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl std::error::Error for Refusal {}

/// What one colony tick decides (`:147-168`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the tick either spawns or it does not
pub enum Step {
    /// Pruned, decremented, and nothing else (`:155-162` failing one test).
    Nothing,
    /// A guest is due (`:164`), and the countdown now holds `next`
    /// (`:165-166`).
    Arrive { next: i32 },
}

/// The delay before the next guest, from the draw Java makes (`:165-166`).
///
/// Integer arithmetic in Java's order: divide by the level **first**. The
/// multiplication is done in `i64` so a hand-written citizen count cannot wrap,
/// and the result saturates rather than turning negative.
pub fn reschedule(level: i32, citizens: i32, cap: i32, draw: i32) -> Result<i32, Refusal> {
    if level <= 0 {
        return Err(Refusal::NoTavern { level });
    }
    if cap <= 0 {
        return Err(Refusal::NoCitizenCap { cap });
    }
    if !(0..RESCHEDULE_SPREAD).contains(&draw) {
        return Err(Refusal::DrawOutOfRange { draw });
    }
    let per_level = i64::from(RESCHEDULE_PER_LEVEL / level);
    let scaled = per_level * i64::from(citizens.max(0)) / i64::from(cap);
    Ok(draw.saturating_add(i32::try_from(scaled).unwrap_or(i32::MAX)))
}

/// The pause after a guest dies (`VisitorCitizen.java:575`): **assigned**, never
/// compared to what was already pending.
///
/// `draw` is the `nextInt(5000)` Java makes; a draw outside that range is refused
/// rather than folded in, because a negative one would make the tavern spawn a
/// guest inside the same tick.
pub fn after_death(draw: i32) -> Result<i32, Refusal> {
    if !(0..DEATH_PENALTY_SPREAD).contains(&draw) {
        return Err(Refusal::DrawOutOfRange { draw });
    }
    Ok(DEATH_PENALTY_BASE.saturating_add(draw))
}

/// The tavern as the guest list and the countdown it keeps (`:75-95`).
///
/// A **value**, not a host handle: no block entity, no world, no clock. The two
/// numbers Java reads from the world — the colony's citizen count and its cap —
/// are arguments of [`Tavern::tick`], so the same tavern answers the same way in a
/// test and in a save.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the three fields Java keeps on the module (`:78`, `:95`, `:73`)
pub struct Tavern {
    level: i32,
    /// `externalCitizens` (`:78`), in arrival order.
    guests: Vec<i32>,
    /// `noVisitorTime` (`:95`), in game ticks.
    budget: i32,
}

impl Tavern {
    /// A tavern at `level`, with no guest and Java's starting countdown (`:95`).
    ///
    /// A negative level is read as 0 — the only way to produce one is a compound no
    /// builder wrote, and `crate::building::clamp_level` already clamps.
    pub fn new(level: i32) -> Tavern {
        Tavern {
            level: level.max(0),
            guests: Vec::new(),
            budget: NO_VISITOR_TIME_START,
        }
    }

    pub fn level(&self) -> i32 {
        self.level
    }

    /// The countdown, in game ticks. Negative is a legal value (`:157-160`).
    pub fn budget(&self) -> i32 {
        self.budget
    }

    /// The guest ids, in the order Java appended them (`:239`).
    pub fn guests(&self) -> &[i32] {
        &self.guests
    }

    /// How many guests the tavern may host: **3 per level** (`:162`), zero while
    /// the hut is unbuilt.
    pub fn capacity(&self) -> i32 {
        capacity_on(BuildingKind::Tavern, ModuleKey::TavernVisitor).at(self.level)
    }

    /// How many it may house as a residence: **4 once built** (`:105`,
    /// `TavernLivingBuildingModule.java:15-18`), zero before.
    pub fn beds(&self) -> i32 {
        capacity_on(BuildingKind::Tavern, ModuleKey::TavernLiving).at(self.level)
    }

    /// Whether `id` is on the list. Java asks the manager instead
    /// (`getVisitor(id) != null`, `:289`), which answers for the record and not
    /// for the list — this one answers for the list.
    pub fn is_hosting(&self, id: i32) -> bool {
        self.guests.contains(&id)
    }

    /// `externalCitizens.add(newCitizen.getId())` (`:239`), which is a `List` and
    /// so would accept the same id twice. Returns whether the id was new.
    pub fn admit(&mut self, id: i32) -> bool {
        if self.is_hosting(id) {
            return false;
        }
        self.guests.push(id);
        true
    }

    /// `removeCitizen` (`:403-407`).
    ///
    /// **Java's method returns `false` unconditionally**, whatever it removed
    /// (`:406`), so its boolean cannot be used by a caller. The port returns
    /// nothing rather than reproduce a lie; the id's absence is readable with
    /// [`Tavern::is_hosting`].
    pub fn forget(&mut self, id: i32) {
        self.guests.retain(|guest| *guest != id);
    }

    /// `onDestroyed` (`:307-313`): every guest is unregistered with the colony, and
    /// the port hands the ids back for the caller to do it.
    pub fn dismissed(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.guests)
    }

    /// One `onColonyTick`, in Java's order (`:150-167`):
    ///
    /// 1. **prune** the list of ids the colony no longer knows
    ///    (`:155`, `externalCitizens.removeIf(...)`) — before anything is read, so
    ///    a dead guest frees its place in the same tick;
    /// 2. **decrement** by one colony tick, and only while strictly above zero
    ///    (`:157-160`);
    /// 3. **decide**: a built tavern, a free place, and a countdown at or below zero
    ///    (`:162`), in which case the next delay is drawn (`:165-166`).
    ///
    /// `alive` is the colony's answer for an id — Java's
    /// `colony.getVisitorManager().getVisitor(id) == null`. `citizens` and `cap` are
    /// the two figures of the delay formula.
    pub fn tick(
        &mut self,
        citizens: i32,
        cap: i32,
        alive: &dyn Fn(i32) -> bool,
        draw: i32,
    ) -> Result<Step, Refusal> {
        self.guests.retain(|id| alive(*id));
        if self.budget > 0 {
            self.budget -= COLONY_TICK;
        }
        if self.level > 0
            && (self.guests.len() as i32) < self.capacity()
            && self.budget <= 0
        {
            let next = reschedule(self.level, citizens, cap, draw)?;
            self.budget = next;
            return Ok(Step::Arrive { next });
        }
        Ok(Step::Nothing)
    }

    /// The countdown the caller may set by hand, which is what
    /// `setNoVisitorTime` does (`:414-417`) and what `die` uses (`:575`).
    pub fn postpone(&mut self, ticks: i32) {
        self.budget = ticks;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn everyone(_: i32) -> bool {
        true
    }

    fn nobody(_: i32) -> bool {
        false
    }

    #[test]
    fn the_clock_starts_at_ten_thousand_and_loses_one_colony_tick_at_a_time() {
        let mut tavern = Tavern::new(1);
        assert_eq!(tavern.budget(), NO_VISITOR_TIME_START, ":95");
        assert_eq!(COLONY_TICK, 500, "Colony.java:485-486, the slow tick");
        assert_eq!(tavern.tick(10, 20, &everyone, 0), Ok(Step::Nothing));
        assert_eq!(tavern.budget(), 9_500, ":159");
        for _ in 0..9 {
            let _ = tavern.tick(10, 20, &everyone, 0);
        }
        assert_eq!(tavern.budget(), 5_000);
        assert_eq!(
            tavern.tick(10, 20, &everyone, 0),
            Ok(Step::Nothing),
            "9 500 -> 5 000 is ten decrements; the eleventh still leaves 4 500"
        );
    }

    #[test]
    fn the_field_goes_below_zero_and_stops_there_because_the_test_is_strict() {
        // `:157` — `if (noVisitorTime > 0)`, not `>= 0`. The hut is unbuilt here so
        // that crossing zero cannot trigger an arrival and hide the value.
        let mut tavern = Tavern::new(0);
        tavern.postpone(200);
        let _ = tavern.tick(10, 20, &everyone, 0);
        assert_eq!(tavern.budget(), -300, "200 - 500, and never decremented again");
        let _ = tavern.tick(10, 20, &everyone, 0);
        assert_eq!(tavern.budget(), -300, "a negative field is left alone");
    }

    #[test]
    fn an_unbuilt_tavern_holds_nobody_and_never_divides_by_zero() {
        let mut tavern = Tavern::new(0);
        assert_eq!(tavern.capacity(), 0);
        assert_eq!(tavern.beds(), 0, "TavernLivingBuildingModule.java:17");
        tavern.postpone(-1);
        assert_eq!(
            tavern.tick(10, 20, &everyone, 0),
            Ok(Step::Nothing),
            ":162 requires `getBuildingLevel() > 0`"
        );
        // And the delay itself is refused by name, not by a panic.
        assert_eq!(reschedule(0, 10, 20, 0), Err(Refusal::NoTavern { level: 0 }));
    }

    #[test]
    fn three_guests_per_level_and_four_beds_whatever_the_level() {
        for (level, guests) in [(1, 3), (2, 6), (3, 9), (4, 12), (5, 15)] {
            let tavern = Tavern::new(level);
            assert_eq!(tavern.capacity(), guests, "TavernBuildingModule.java:162");
            assert_eq!(tavern.beds(), 4, "TavernBuildingModule.java:105");
        }
    }

    #[test]
    fn a_tavern_at_its_capacity_does_not_call_another_guest() {
        let mut tavern = Tavern::new(1);
        tavern.postpone(0);
        for id in [-1, -2, -3] {
            assert!(tavern.admit(id));
        }
        assert_eq!(tavern.guests(), &[-1, -2, -3]);
        assert_eq!(
            tavern.tick(10, 20, &everyone, 0),
            Ok(Step::Nothing),
            "3 guests at level 1 is the cap"
        );
        // One leaves: the free place is taken in the same tick the countdown is read.
        tavern.forget(-2);
        assert!(matches!(
            tavern.tick(10, 20, &everyone, 0),
            Ok(Step::Arrive { .. })
        ));
    }

    #[test]
    fn a_dead_guest_frees_its_place_before_the_countdown_is_read() {
        // `:155` runs before `:157-162`.
        let mut tavern = Tavern::new(1);
        tavern.postpone(0);
        tavern.admit(-1);
        tavern.admit(-2);
        tavern.admit(-3);
        assert_eq!(tavern.guests().len(), 3);
        let step = tavern.tick(10, 20, &nobody, 0);
        assert!(tavern.guests().is_empty(), "every id was pruned");
        assert!(matches!(step, Ok(Step::Arrive { .. })));
    }

    #[test]
    fn the_next_guest_comes_sooner_in_an_empty_colony_than_in_a_full_one() {
        // `:165-166`, level 1: `6000 / 1 * citizens / 20`.
        assert_eq!(reschedule(1, 20, 20, 0), Ok(6_000));
        assert_eq!(reschedule(1, 10, 20, 0), Ok(3_000));
        assert_eq!(reschedule(1, 0, 20, 0), Ok(0), "an empty colony: the spread alone");
        assert_eq!(reschedule(1, 10, 20, 2_999), Ok(5_999), "the draw is added last");
    }

    #[test]
    fn java_divides_by_the_level_before_it_multiplies_and_that_is_not_the_same_number() {
        // `(6000 / 7) * 7 / 3` = `857 * 7 / 3` = 1999; `6000 * 7 / 21` = 2000.
        assert_eq!(reschedule(7, 7, 3, 0), Ok(1_999));
        assert_eq!(6_000 * 7 / (3 * 7), 2_000, "the order a careless port would take");
    }

    #[test]
    fn a_higher_level_tavern_waits_less_for_the_same_colony() {
        assert_eq!(reschedule(1, 20, 20, 0), Ok(6_000));
        assert_eq!(reschedule(2, 20, 20, 0), Ok(3_000));
        assert_eq!(reschedule(4, 20, 20, 0), Ok(1_500));
    }

    #[test]
    fn a_death_overwrites_the_pending_delay_and_can_make_it_shorter() {
        // `VisitorCitizen.java:575`: an assignment, not a `Math.max`.
        let mut tavern = Tavern::new(3);
        tavern.postpone(34_000);
        tavern.postpone(after_death(100).expect("a legal draw"));
        assert_eq!(tavern.budget(), 30_100, "shorter than the 34 000 it replaced");
        assert_eq!(after_death(0), Ok(30_000));
        assert_eq!(after_death(4_999), Ok(34_999));
        assert_eq!(
            after_death(5_000),
            Err(Refusal::DrawOutOfRange { draw: 5_000 }),
            "`nextInt(5000)` cannot answer 5 000"
        );
    }

    #[test]
    fn a_colony_with_no_cap_is_refused_rather_than_divided_by() {
        assert_eq!(reschedule(1, 10, 0, 0), Err(Refusal::NoCitizenCap { cap: 0 }));
        assert_eq!(
            reschedule(1, 10, 20, -1),
            Err(Refusal::DrawOutOfRange { draw: -1 })
        );
    }

    #[test]
    fn destroying_the_tavern_hands_back_every_guest_it_hosted() {
        // `:307-313`.
        let mut tavern = Tavern::new(2);
        tavern.admit(-1);
        tavern.admit(-2);
        assert_eq!(tavern.dismissed(), vec![-1, -2]);
        assert!(tavern.guests().is_empty());
        assert_eq!(tavern.dismissed(), Vec::<i32>::new(), "and only once");
    }
}
