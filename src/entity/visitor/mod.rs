//! The visitor as the world sees it: the record behind a non-positive citizen id,
//! the seat it occupies, and the five moments the entity answers for.
//!
//! Java reference: `core/entity/visitor/VisitorCitizen.java` (636 lines),
//! `core/entity/visitor/VisitorColonyHandler.java` (65), `core/colony/VisitorData.java`
//! (153) and `api/colony/IVisitorData.java` (38).
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | `visitor` | what the record is, what it saves, what it answers | `VisitorCitizen`, `VisitorData` |
//! | [`lifecycle`] | when it joins, when it leaves, what a death writes, where it comes back | `VisitorColonyHandler`, `:535-586`, `VisitorData.java:119-146` |
//! | [`seats`] | which seat is free, and when sitting is refused | `TavernBuildingModule.java:280-304`, `SittingEntity.java:203-260` |
//! | [`damage`] | who may hurt it, what a hit alerts, and the food hand | `:161-198`, `:408-468` |
//!
//! **A visitor's record *is* a citizen's, plus two fields.** Java's `VisitorData
//! extends CitizenData` and adds a recruit cost and a seat (`VisitorData.java:28-39`).
//! So [`Visitor`] **has** a [`crate::entity::data::Citizen`] instead of copying the
//! thirty keys it already models: the saturation, the name, the position and the
//! compound stay in one place. What is new here is only what Java adds — `rcost`,
//! `rcostqty` and `sit` (`:53-62`) — and nothing else is written.
//!
//! **Three owners, and this module is the third.** `crate::manager_07::visitors`
//! owns the *manager's line*: the id, the derived identity, the entity handle.
//! `crate::entity::data` owns the *citizen's fields*. This module owns the
//! *visitor's own fields* and the rules the entity applies to them. Not one id is
//! re-derived and not one field is copied: [`Visitor::id`] is the citizen's, which
//! `VisitorManager.createAndRegisterCivilianData` posts-decremented (`:298`), so it
//! is **negative** — that is the reason `manager_01/views.rs:40` routes a
//! non-positive id here.
//!
//! **The wall the brief describes is real and this module keeps it.** Java's
//! `VisitorCitizen` is a `PathfinderMob` with nine goals, five handlers, a synced
//! data record and a `ContainerCitizenInventory` (`:123-148`, `:395-400`). None of
//! that is written here: `src/citizen.rs` is the only file in this crate that
//! touches an entity, and the visitor AI is already `crate::entity_ai::visitor`.
//! What is here is the *data and the rules* — no host call, no clock, no thread, no
//! file — which is what lets every rule below be tested without a game.
//!
//! **Four premises of the brief are false, or narrower than they read.**
//!
//! 1. **The seat is not on the entity.** `sittingPosition` is a field of
//!    `VisitorData` (`:34`), saved with the record (`:60`, `:68`), and the entity
//!    reads it through `getCitizenData()` (`EntityAIVisitor.java:177`). So the seat
//!    belongs to [`Visitor`], not to a `VisitorCitizen` field.
//! 2. **The tavern penalty in `die` is unreachable as written.** `:572` tests
//!    `getCitizenData().getHomeBuilding() instanceof TavernBuildingModule`, but
//!    `getHomeBuilding()` is an `IBuilding` (`CitizenData.java:883`) and
//!    `TavernBuildingModule` is a *module*: no building instance is ever one, so
//!    `setNoVisitorTime` never runs. The same file does it right six hundred lines
//!    earlier — `home.hasModule(BuildingModules.TAVERN_VISITOR)` (`:168`) — and this
//!    port implements **that** rule, named as the neighbour states it
//!    (`lifecycle::died`). Reproducing dead code would have hidden a rule.
//! 3. **A visitor death outside a colony writes nothing at all.** The whole block is
//!    under `colony != null && getCitizenData() != null` (`:569-584`): no
//!    `removeCivilian`, so the record survives a dead entity and the colony's own
//!    tick respawns it (`manager_07::visitors::tick_plan`). `lifecycle::died` refuses
//!    by name instead.
//! 4. **`setCivilianData`'s guard has no Rust equivalent.** `:216-220` accepts only
//!    an `IVisitorData` because `ICivilianData` is one interface for two records.
//!    Here [`Visitor`] *is* the visitor record, so nothing can be given the wrong
//!    one: the refusal is unrepresentable, and inventing a runtime one would be a
//!    test of a type the compiler already refuses (`MANQUANT.md` §2).
//!
//! **The one shape this module borrows from the data layer, and why it is ugly.**
//! `crate::entity::data::Citizen::check` refuses any `id <= 0` (`data.rs`,
//! [`crate::entity::data::Refusal::NoId`]) because a *citizen* id starts at one —
//! and **every** visitor id is negative. [`Visitor::from_compound`] therefore reads
//! the citizen part with the id's absolute value and writes the real id back. The
//! clean fix is an id that `data` takes as given rather than validates; it is out of
//! this folder's reach and is written up in `MANQUANT.md` §1.
//!
//! **What is refused, and where it is written down.** The renderer, the model and the
//! tavern dialogue do not exist in this port (`MANQUANT.md` §3-5); nothing of either
//! is stubbed here.

pub mod damage;
pub mod lifecycle;
pub mod seats;

use crate::entity::data::{Citizen, Refusal as DataRefusal};
use crate::entity::death::Refusal as DeathRefusal;
use crate::inventory::{ItemName, Stack};
use crate::network::common;
use mod_api::{Compound, Tag};

pub use damage::{Culprit, Guest, Held, Hit, Interaction, Screen, guests_to_alert};
pub use lifecycle::{Admission, Ids, Notice, Vacated, respawn_positions};
pub use seats::{Seating, NO_POSITION};

/// The citizen id, which for a visitor is the negative id the manager handed out
/// (`NbtTagConstants.java:8`, written by `CitizenData.serializeNBT`).
pub const KEY_ID: &str = "id";
/// `TAG_RECRUIT_COST` (`VisitorData.java:28`): the item the tavern asks for.
pub const KEY_RECRUIT_COST: &str = "rcost";
/// `TAG_RECRUIT_COST_QTY` (`:29`): the same count again, as an int.
pub const KEY_RECRUIT_COUNT: &str = "rcostqty";
/// `ItemStack.save`'s two keys (`item/ItemStack.java:397`, `:415`) — the item id and
/// its count, which for the recruit cost is **decorative**: `:70-71` overwrites it
/// with `rcostqty`.
pub const KEY_ITEM: &str = "id";
pub const KEY_ITEM_COUNT: &str = "Count";

/// `CitizenConstants.SATURATION_DECREASE_FACTOR` (`:141`).
pub const SATURATION_DECREASE_FACTOR: f64 = 0.02;
/// `decreaseSaturationForAction` passes it three times (`VisitorCitizen.java:271`).
pub const ACTION_MULTIPLIER: f64 = 3.0;
/// `decreaseSaturationForContinuousAction` divides that same `3 * factor` by a
/// hundred (`:284`): a hundredth, because one continuous action is a tick.
pub const CONTINUOUS_DIVISOR: f64 = 100.0;
/// `markDirty(20 * 20)` (`:272`): twenty seconds before the client is resent.
pub const ACTION_DIRTY_TICKS: u32 = 20 * 20;
/// `markDirty(20 * 60 * 2)` (`:285`): two minutes.
pub const CONTINUOUS_DIRTY_TICKS: u32 = 20 * 60 * 2;

/// Why a visitor's record cannot be read, or an operation on it refused.
///
/// **No `Eq`**: [`Refusal::Colony`] wraps `entity::death::Refusal`, which carries
/// floats. `PartialEq` is all a caller needs — these are compared and logged, never
/// used as a map key.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The citizen half does not read (`:132`, `:140`). The wrapped refusal keeps
    /// its own `entity.refusal.*` name, so a log line still says which field.
    Record(DataRefusal),
    /// A key of this module present as another NBT kind. Java's `getCompound`
    /// answers an empty compound instead and `getInt` answers `0`, which can hide a
    /// cost in silence. (`Count` is **not** one of these keys: `:70` overwrites it,
    /// so its kind decides nothing — `recruit_of`.)
    Field { key: &'static str },
    /// A record whose id is zero or positive. A visitor id is what
    /// `VisitorManager.createAndRegisterCivilianData` post-decrements from `-1`
    /// (`VisitorManager.java:298`); `manager_01/views.rs:40` routes on the same sign.
    NotVisitor { id: i32 },
    /// No colony record where the operation needs one: Java writes nothing at all
    /// (`:569`).
    Colony(DeathRefusal),
    /// A removal for a visitor that was never registered with its colony
    /// (`VisitorColonyHandler.java:59`). Java's guard is silent.
    NeverRegistered { visitor: i32 },
    /// The seat is already taken by another sitter (`SittingEntity.java:216-219`).
    SeatTaken { at: [i32; 3] },
    /// No seat is left for this visitor (`TavernBuildingModule.java:284-286`,
    /// `:298-303`).
    NoFreeSeat { seats: usize },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry so it can
    /// never be mistaken for a player-facing sentence.
    pub fn name(self) -> &'static str {
        match self {
            Self::Record(refusal) => refusal.name(),
            Self::Field { .. } => "entity.refusal.field",
            Self::NotVisitor { .. } => "entity.refusal.not_a_visitor",
            Self::Colony(refusal) => refusal.name(),
            Self::NeverRegistered { .. } => "entity.refusal.never_registered",
            Self::SeatTaken { .. } => "entity.refusal.seat_taken",
            Self::NoFreeSeat { .. } => "entity.refusal.no_free_seat",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Self::Field { key } => write!(f, " ({key})"),
            Self::NotVisitor { id } => write!(f, " (id {id})"),
            Self::NeverRegistered { visitor } => write!(f, " (visitor {visitor})"),
            Self::SeatTaken { at } => write!(f, " ({}, {}, {})", at[0], at[1], at[2]),
            Self::NoFreeSeat { seats } => write!(f, " ({seats} seats)"),
            Self::Record(_) | Self::Colony(_) => Ok(()),
        }
    }
}

impl std::error::Error for Refusal {}

/// The one visitor record this crate keeps: `VisitorData`, which is a
/// `CitizenData` plus a seat and a recruit cost (`VisitorData.java:23-39`).
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the two fields Java adds to a citizen's, and nothing else
pub struct Visitor {
    citizen: Citizen,
    /// `sittingPosition` (`:34`). Java's "not sitting" **is** `BlockPos.ZERO`
    /// (`TavernBuildingModule.java:122`), so the field holds the position and
    /// [`Visitor::seat`] is the answer to "is it sitting".
    sitting: [i32; 3],
    /// `recruitCost` (`:39`), empty for a visitor nobody can hire.
    recruit: Option<Stack>,
}

impl Visitor {
    /// A fresh visitor, standing, with nothing to pay: what
    /// `createAndRegisterCivilianData` + `initForNewCivilian` leave (`:298-302`),
    /// minus the name and the skills the caller draws.
    pub fn new(id: i32, name: &str) -> Visitor {
        Visitor {
            citizen: Citizen::new(id, name),
            sitting: NO_POSITION,
            recruit: None,
        }
    }

    /// A visitor built on a citizen record read elsewhere — the only way to adopt
    /// one, which is `setCivilianData`'s guard made structural (`:213-221`).
    pub fn of(citizen: Citizen) -> Visitor {
        Visitor { citizen, sitting: NO_POSITION, recruit: None }
    }

    pub fn citizen(&self) -> &Citizen {
        &self.citizen
    }

    pub fn citizen_mut(&mut self) -> &mut Citizen {
        &mut self.citizen
    }

    /// The id the manager keys the record by — **negative**, and never re-derived
    /// here (`VisitorManager.java:298`).
    pub fn id(&self) -> i32 {
        self.citizen.id
    }

    pub fn name(&self) -> &str {
        &self.citizen.name
    }

    /// `getTeamId` (`:631-635`): the entity's team is its colony, so a visitor and a
    /// citizen of the same colony never fight each other through vanilla's team
    /// rule. The colony id is not in the record (`entity::data` says why), so the
    /// caller supplies it.
    pub fn team(&self, colony: i32) -> i32 {
        colony
    }

    /// `isDead` (`:365-369`): `!isAlive()`. Alive is the entity's, not the record's.
    pub fn is_dead(alive: bool) -> bool {
        !alive
    }

    /// What one action takes out of the saturation, and how long before the client
    /// is resent. The subtraction itself is **not** here: `CitizenData.decreaseSaturation`
    /// clamps at zero, applies `foodModifier` and clears `justAte` (`:1164-1170`),
    /// and `crate::citizens::needs` already owns that rule (`needs.rs:332`). This
    /// module owns the two amounts and the two delays.
    ///
    /// **One guard of `decreaseSaturation` is missing from that shared rule**: the
    /// whole subtraction sits under `if (colony != null && colony.isActive())`
    /// (`CitizenData.java:1166`), so a citizen of an inactive colony loses nothing
    /// at all. `needs.rs:332` has no such test — reported, not patched from here
    /// (another agent owns that file).
    pub fn decay(kind: Decay) -> (f64, u32) {
        (kind.amount(), kind.dirty_ticks())
    }

    /// `rcostqty` (`:59`): what the tavern asks for, if anything.
    pub fn recruit_cost(&self) -> Option<&Stack> {
        self.recruit.as_ref()
    }

    /// `setRecruitCosts` (`:74-77`).
    pub fn set_recruit_cost(&mut self, cost: Option<Stack>) {
        self.recruit = cost;
    }

    /// Everything `VisitorData.serializeNBT` writes (`:53-62`): the citizen's compound
    /// untouched, then the three visitor keys.
    pub fn to_compound(&self) -> Compound {
        let mut data = self.citizen.to_compound();
        data.insert(KEY_RECRUIT_COST.into(), recruit_tag(self.recruit.as_ref()));
        data.insert(
            KEY_RECRUIT_COUNT.into(),
            Tag::Int(self.recruit.as_ref().map_or(0, |cost| {
                i32::try_from(cost.count()).unwrap_or(i32::MAX)
            })),
        );
        data.insert(seats::KEY_SITTING.into(), common::position(self.sitting));
        data
    }

    /// `VisitorData.deserializeNBT` (`:64-71`), in Java's order: the citizen, then the
    /// seat, then the cost.
    ///
    /// **The id guard is this port's.** Java builds `new VisitorData(nbt.getInt(...))`
    /// and never questions the sign (`:94`); here a zero or positive id is refused
    /// because it is a citizen's, and `manager_07` already refuses to hand one out.
    ///
    /// **The absolute value is a workaround, not a rule** — `data::Citizen::check`
    /// rejects every negative id. The comment on [`Visitor::from_compound`]'s first
    /// line of code says so; `MANQUANT.md` §1 says what the clean fix is.
    pub fn from_compound(data: &Compound) -> Result<Visitor, Refusal> {
        let id = common::int_of(data, KEY_ID).map_err(|_| Refusal::Field { key: KEY_ID })?;
        if id >= 0 {
            return Err(Refusal::NotVisitor { id });
        }
        // `data::Citizen` refuses `id <= 0`; read it with the sign flipped and put
        // the real id back below. `i32::MIN` has no positive twin, hence the 1.
        let placeholder = if id == i32::MIN { 1 } else { -id };
        let mut signed = data.clone();
        signed.insert(KEY_ID.into(), Tag::Int(placeholder));
        let mut citizen = Citizen::from_compound(&signed).map_err(Refusal::Record)?;
        citizen.id = id;
        let sitting = common::opt_pos_of(data, seats::KEY_SITTING)
            .map(|at| at.unwrap_or(NO_POSITION))
            .map_err(|_| Refusal::Field { key: seats::KEY_SITTING })?;
        Ok(Visitor { citizen, sitting, recruit: recruit_of(data)? })
    }
}

/// The two saturation actions of `VisitorCitizen` (`:266-287`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two overrides, and Java has no third
pub enum Decay {
    /// `decreaseSaturationForAction`: `factor * 3`, `markDirty(20 * 20)`.
    Action,
    /// `decreaseSaturationForContinuousAction`: `factor * 3 / 100`,
    /// `markDirty(20 * 60 * 2)`.
    Continuous,
}

impl Decay {
    pub fn amount(self) -> f64 {
        match self {
            Self::Action => SATURATION_DECREASE_FACTOR * ACTION_MULTIPLIER,
            Self::Continuous => {
                SATURATION_DECREASE_FACTOR * ACTION_MULTIPLIER / CONTINUOUS_DIVISOR
            }
        }
    }

    pub fn dirty_ticks(self) -> u32 {
        match self {
            Self::Action => ACTION_DIRTY_TICKS,
            Self::Continuous => CONTINUOUS_DIRTY_TICKS,
        }
    }
}

/// `recruitCost.save(item)` (`:57`): `{id, Count}`, or the empty compound
/// `ItemStack.EMPTY` writes.
fn recruit_tag(cost: Option<&Stack>) -> Tag {
    match cost {
        None => Tag::Compound(Compound::new()),
        Some(cost) => Tag::compound([
            (KEY_ITEM, Tag::String(cost.item().as_str().into())),
            // Java casts the count into a byte (`ItemStack.save`), which is why the
            // int beside it exists: `rcostqty` is the value, this is decoration.
            (KEY_ITEM_COUNT, Tag::Byte(count_byte(cost.count()))),
        ]),
    }
}

fn count_byte(count: u32) -> i8 {
    // `putByte("Count", (byte) count)` is a **narrowing cast**, so Java writes 200
    // as `-56`, and the port writes the same byte (`count as u8 as i8`). The value
    // is never read back — `:70-71` overwrites the count from `rcostqty` — so
    // reproducing the wrap cannot produce a wrong price, unlike a real stack, where
    // a wrapped negative count would be a bug (`colony_buildings::expedition_log`
    // refuses anything above 127 for exactly that reason).
    count as u8 as i8
}

/// `ItemStack.of(getCompound(rcost))` then `setCount(getInt(rcostqty))` (`:69-71`).
///
/// **Three rules, and one of them is a Java trap.** An id the registry does not know
/// is vanilla's `AIR`, so the cost vanishes (`:74-79`, `ItemStack.of`); `Count` is
/// **ignored** because the very next line rewrites it from `rcostqty`; and a
/// `rcostqty` of zero or less leaves an empty stack, so a zero quantity hides a
/// perfectly good item.
///
/// **`Count` is not read here at all, and that is the correction.** An earlier
/// version of this file refused a `Count` whose NBT kind was not a byte, on the
/// theory that `getByte` would answer `0` and lose the cost. `:70` makes that
/// impossible: `setCount(getInt(TAG_RECRUIT_COST_QTY))` runs unconditionally right
/// after `ItemStack.of`, so whatever `Count` was — a byte, an int, a string — the
/// count it produced is overwritten before anybody reads the stack. Refusing on it
/// rejected a record Java loads with its price intact.
fn recruit_of(data: &Compound) -> Result<Option<Stack>, Refusal> {
    let item = match data.get(&KEY_RECRUIT_COST.into()) {
        None => return Ok(None),
        Some(Tag::Compound(cost)) => cost,
        Some(_) => return Err(Refusal::Field { key: KEY_RECRUIT_COST }),
    };
    // `getInt` answers 0 for an absent key; a wrong kind is refused instead of
    // silently emptying the cost — here the value really does decide the count.
    let quantity = match data.get(&KEY_RECRUIT_COUNT.into()) {
        None => 0,
        Some(_) => common::int_of(data, KEY_RECRUIT_COUNT)
            .map_err(|_| Refusal::Field { key: KEY_RECRUIT_COUNT })?,
    };
    if quantity <= 0 {
        return Ok(None);
    }
    let Some(name) = item
        .get(&KEY_ITEM.into())
        .and_then(|tag| match tag {
            Tag::String(value) => Some(value.to_string_lossy()),
            _ => None,
        })
        .and_then(|name| ItemName::new(&name))
    else {
        return Ok(None);
    };
    // `ItemStack.of` asks the **item registry**: an id that names no entry is `EMPTY`,
    // and an empty stack stays empty whatever `Count` was written beside it. The
    // port's registry is `crate::items` — the mod's own rows — so this is the same
    // test Java makes, against the only table this crate has (`MANQUANT.md` §13 says
    // what that costs for a vanilla item). `ItemName` has already normalised a bare
    // name to `minecraft:`, as `ResourceLocation.tryParse` does, so a namespace-less
    // `bread_dough` is vanilla's and does not resolve either.
    if crate::items::get(name.as_str()).is_none() {
        return Ok(None);
    }
    Ok(u32::try_from(quantity).ok().and_then(|count| Stack::new(name, count).ok()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::data::Refusal as DataRefusal;

    fn visitor() -> Visitor {
        Visitor::new(-3, "Alma")
    }

    /// A row of `crate::items` — the recruit cost has to name an item the port's
    /// registry knows, or it reads as `ItemStack.EMPTY` (`recruit_of`).
    const COST_ITEM: &str = "minecolonies:bread_dough";

    #[test]
    fn a_visitor_is_a_citizen_plus_a_seat_and_a_price() {
        let record = visitor();
        assert_eq!(record.id(), -3, "the manager's negative id, not a citizen's");
        assert_eq!(record.name(), "Alma");
        assert_eq!(record.seat(), None, "VisitorData.java:34 is BlockPos.ZERO");
        assert_eq!(record.recruit_cost(), None, "VisitorData.java:39 is EMPTY");
        assert_eq!(Visitor::of(Citizen::new(-4, "Cato")).id(), -4);
    }

    #[test]
    fn the_three_visitor_keys_round_trip_on_top_of_the_citizen_compound() {
        let mut record = visitor();
        record.sit_at([12, 70, -4]);
        record.set_recruit_cost(Some(
            Stack::new(ItemName::new("minecolonies:bread_dough").expect("a name"), 5)
                .expect("five"),
        ));
        record.citizen_mut().needs.saturation = 41.5;
        let saved = record.to_compound();
        let read = Visitor::from_compound(&saved).expect("its own compound");
        assert_eq!(read.seat(), Some([12, 70, -4]), "VisitorData.java:60");
        assert_eq!(read.recruit_cost().map(Stack::count), Some(5));
        assert_eq!(read.citizen().needs.saturation, 41.5, "the citizen half survives");
        assert_eq!(read.id(), -3, "and so does the sign");
        assert_eq!(read, record);
    }

    #[test]
    fn the_quantity_wins_over_the_count_because_java_rewrites_it() {
        // `Count` says one, `rcostqty` says five, and `:70-71` reads the qty last.
        let mut saved = visitor().to_compound();
        saved.insert(
            KEY_RECRUIT_COST.into(),
            Tag::compound([
                (KEY_ITEM, Tag::String(COST_ITEM.into())),
                (KEY_ITEM_COUNT, Tag::Byte(1)),
            ]),
        );
        saved.insert(KEY_RECRUIT_COUNT.into(), Tag::Int(5));
        let read = Visitor::from_compound(&saved).expect("a cost");
        assert_eq!(read.recruit_cost().map(Stack::count), Some(5), "VisitorData.java:70");

        // The other way round: a fine item and a zero quantity is no cost at all.
        saved.insert(KEY_RECRUIT_COUNT.into(), Tag::Int(0));
        assert_eq!(
            Visitor::from_compound(&saved).expect("no cost").recruit_cost(),
            None,
            "setCount(0) empties the stack"
        );
    }

    #[test]
    fn the_cost_is_resolved_in_the_item_registry_exactly_like_item_stack_of() {
        // `ItemStack.of` asks the item registry (`:74-79`): a row the table knows is a
        // cost, and a vanilla id is not — the port's table is the mod's own rows
        // (`MANQUANT.md` §13).
        let mut saved = visitor().to_compound();
        saved.insert(
            KEY_RECRUIT_COST.into(),
            Tag::compound([
                (KEY_ITEM, Tag::String(COST_ITEM.into())),
                (KEY_ITEM_COUNT, Tag::Byte(3)),
            ]),
        );
        saved.insert(KEY_RECRUIT_COUNT.into(), Tag::Int(3));
        let read = Visitor::from_compound(&saved).expect("a known row");
        assert_eq!(
            read.recruit_cost().map(|cost| cost.item().as_str()),
            Some(COST_ITEM)
        );
        assert!(crate::items::get(COST_ITEM).is_some(), "the row exists");
        assert!(
            crate::items::get("minecraft:bread").is_none(),
            "the table holds no vanilla item, so a bread cost reads as EMPTY too"
        );
    }

    #[test]
    fn an_absent_quantity_empties_the_cost_and_an_unknown_item_vanishes() {
        let mut saved = visitor().to_compound();
        saved.insert(
            KEY_RECRUIT_COST.into(),
            Tag::compound([(KEY_ITEM, Tag::String("minecraft:bread".into()))]),
        );
        saved.remove(&KEY_RECRUIT_COUNT.into());
        assert_eq!(
            Visitor::from_compound(&saved).expect("no qty").recruit_cost(),
            None,
            "getInt answers 0 for a missing key (:70)"
        );
        saved.insert(KEY_RECRUIT_COUNT.into(), Tag::Int(3));
        saved.insert(
            KEY_RECRUIT_COST.into(),
            Tag::compound([(KEY_ITEM, Tag::String("nodomain".into()))]),
        );
        assert_eq!(
            Visitor::from_compound(&saved).expect("an unknown item").recruit_cost(),
            None,
            "vanilla's AIR: the cost is gone, not refused"
        );
    }

    #[test]
    fn a_wrong_kind_on_a_visitor_key_is_named_and_not_read_as_an_empty_cost() {
        let mut saved = visitor().to_compound();
        saved.insert(KEY_RECRUIT_COST.into(), Tag::Int(3));
        assert_eq!(
            Visitor::from_compound(&saved),
            Err(Refusal::Field { key: KEY_RECRUIT_COST })
        );
        let mut saved = visitor().to_compound();
        saved.insert(seats::KEY_SITTING.into(), Tag::Int(3));
        assert_eq!(
            Visitor::from_compound(&saved),
            Err(Refusal::Field { key: seats::KEY_SITTING })
        );
    }

    #[test]
    fn a_count_of_the_wrong_kind_costs_nothing_because_line_70_rewrites_it() {
        // `ItemStack.of` reads `Count`, and `:70` overwrites the stack's count from
        // `rcostqty` right after: the byte decides nothing, so its kind must not
        // cost the record. (An earlier version refused here and lost a price Java
        // keeps.)
        let mut saved = visitor().to_compound();
        saved.insert(
            KEY_RECRUIT_COST.into(),
            Tag::compound([
                (KEY_ITEM, Tag::String(COST_ITEM.into())),
                (KEY_ITEM_COUNT, Tag::Int(2)),
            ]),
        );
        saved.insert(KEY_RECRUIT_COUNT.into(), Tag::Int(5));
        assert_eq!(
            Visitor::from_compound(&saved)
                .expect("VisitorData.java:70 wins over the byte")
                .recruit_cost()
                .map(Stack::count),
            Some(5)
        );
    }

    #[test]
    fn the_decorative_count_is_written_with_java_s_narrowing_cast() {
        assert_eq!(count_byte(4), 4);
        assert_eq!(count_byte(127), 127, "the game's own ceiling");
        assert_eq!(count_byte(200), -56, "(byte) 200: what Java would have written");
    }

    #[test]
    fn a_zero_or_positive_id_is_not_a_visitor() {
        let mut saved = visitor().to_compound();
        saved.insert(KEY_ID.into(), Tag::Int(4));
        assert_eq!(
            Visitor::from_compound(&saved),
            Err(Refusal::NotVisitor { id: 4 })
        );
        assert_eq!(Refusal::NotVisitor { id: 4 }.name(), "entity.refusal.not_a_visitor");
        // And a wrong kind on the id is a field refusal, not a zero.
        saved.insert(KEY_ID.into(), Tag::String("-3".into()));
        assert_eq!(
            Visitor::from_compound(&saved),
            Err(Refusal::Field { key: KEY_ID })
        );
    }

    #[test]
    fn the_two_saturation_actions_are_java_s_and_the_subtraction_is_not_here() {
        assert_eq!(Decay::Action.amount(), 0.06, "VisitorCitizen.java:271");
        assert_eq!(Decay::Continuous.amount(), 0.0006, ":284");
        assert_eq!(Decay::Action.dirty_ticks(), 400, ":272");
        assert_eq!(Decay::Continuous.dirty_ticks(), 2400, ":285");
        assert_eq!(Visitor::decay(Decay::Action), (0.06, 400));
    }

    #[test]
    fn the_team_is_the_colony_and_a_dead_visitor_is_one_that_is_not_alive() {
        let record = visitor();
        assert_eq!(record.team(4), 4, "getTeamId is the colony id (:631-635)");
        assert!(Visitor::is_dead(false));
        assert!(!Visitor::is_dead(true));
    }

    #[test]
    fn a_visitor_never_despawns_by_distance_and_the_citizen_rule_already_says_so() {
        // `setPersistenceRequired()` in the constructor (`:133`) and a visitor is an
        // `AbstractEntityCitizen`, so the rule is `entity::death`'s, not a second one.
        use crate::entity::death::{self, Removal};
        assert_eq!(
            death::removal_allowed(Removal::WorldDiscard),
            Err(DeathRefusal::Persistent)
        );
        assert_eq!(
            death::removal_allowed(Removal::ChunkUnloaded),
            Ok(Removal::ChunkUnloaded),
            "an unloaded chunk lets the entity go, the record stays"
        );
    }

    #[test]
    fn every_refusal_this_folder_adds_has_its_own_name_and_its_own_namespace() {
        let names = [
            Refusal::Record(DataRefusal::NoName).name(),
            Refusal::Field { key: KEY_ID }.name(),
            Refusal::NotVisitor { id: 4 }.name(),
            Refusal::Colony(DeathRefusal::NoColony { citizen: -1 }).name(),
            Refusal::NeverRegistered { visitor: -1 }.name(),
            Refusal::SeatTaken { at: [1, 2, 3] }.name(),
            Refusal::NoFreeSeat { seats: 2 }.name(),
            damage::Refusal::ByCitizen.name(),
            damage::Refusal::NotHurt.name(),
        ];
        assert_eq!(names.len(), 9, "one line per variant of the two enums");
        for (index, name) in names.iter().enumerate() {
            assert!(name.starts_with("entity.refusal."), "{name} is not an entity refusal");
            for other in &names[index + 1..] {
                assert_ne!(name, other, "{name} is claimed twice, so a log line lies");
            }
        }
    }
}
