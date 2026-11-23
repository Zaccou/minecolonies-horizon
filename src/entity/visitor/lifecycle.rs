//! When a visitor joins a colony, when it leaves, what its death writes, and where
//! it comes back.
//!
//! Java reference: `core/entity/visitor/VisitorColonyHandler.java:26-64` (the two
//! overrides), `core/entity/visitor/VisitorCitizen.java:535-560` (the two saved ids),
//! `:562-600` (`die`, `dropEquipment`), `core/colony/VisitorData.java:119-146` (the
//! respawn positions) against the parent
//! `core/entity/citizen/citizenhandlers/CitizenColonyHandler.java:81-122`.
//!
//! **The visitor's handler is the citizen's, minus two guards.** `VisitorColonyHandler`
//! overrides `registerWithColony` and `onCitizenRemoved`, and what it *drops* is the
//! rule:
//!
//! | Guard | Citizen (`CitizenColonyHandler`) | Visitor (`VisitorColonyHandler`) |
//! | --- | --- | --- |
//! | "too early, entity not in the level" | `:88-93` discards | **absent** |
//! | "colony still loading its world" | `:113-117` waits | **absent** |
//! | zero id | `:98-102` | `:36-40` |
//! | unknown colony | `:104-111` | `:42-49` |
//!
//! So a visitor registers into a colony whose world is not up yet, which the port
//! does not hide: [`admit`] takes one boolean, `colony_found`, and has no "wait"
//! answer at all. `crate::entity::death` keeps the citizen's three-answer version.
//!
//! **A death is bookkeeping, and a visitor's is smaller than a citizen's.** No
//! happiness modifier, no mourning, no grave: `die` removes the record, sets the
//! tavern's next-visit delay and sends one message to the managers (`:568-584`). The
//! two rules a reader must know are both about what *is not* written:
//!
//! 1. **Nothing happens on the client** — the whole block is under
//!    `if (!level.isClientSide())` (`:566`), so [`died`] answers `Ok(None)` there.
//! 2. **A visitor with no colony keeps its record**: the block is under
//!    `colony != null && getCitizenData() != null` (`:569`), and `removeCivilian` is
//!    inside it. Java leaves a record whose entity is gone, and the colony's tick
//!    respawns it (`manager_07::visitors::tick_plan`). [`died`] refuses by name.
//!
//! **The tavern delay is dead code in Java, and this port implements the rule the
//! line was meant to be.** `:572` reads
//! `getCitizenData().getHomeBuilding() instanceof TavernBuildingModule`, but
//! `getHomeBuilding()` is an `IBuilding` (`CitizenData.java:883`) and
//! `TavernBuildingModule` is a module: no building is ever one, so `setNoVisitorTime`
//! never runs. The same file does it correctly in `hurt` —
//! `home.hasModule(BuildingModules.TAVERN_VISITOR)` (`:168`) — and that is the test
//! [`died`] takes. Reproducing an untakeable branch would have made the delay
//! untestable and the divergence invisible.

use crate::entity::death::{Refusal as DeathRefusal, Why};
use crate::entity::visitor::{Refusal, Visitor};
use crate::network::common;
use mod_api::Compound;

/// `TAG_COLONY_ID` (`NbtTagConstants.java:61`), written by
/// `VisitorCitizen.addAdditionalSaveData` (`:540`).
pub const KEY_COLONY: &str = "colony";
/// `TAG_CITIZEN` (`:69`), written only when a record is attached (`:541-544`).
pub const KEY_VISITOR: &str = "citizen";

/// `setNoVisitorTime(level.getRandom().nextInt(5000) + 30000)` (`:575`): the delay is
/// thirty seconds in ticks, plus up to five more.
pub const NO_VISIT_BASE: i32 = 30_000;
/// `nextInt(5000)`: exclusive, so the draw is `0..=4999`.
pub const NO_VISIT_SPREAD: i32 = 5_000;
/// `MESSAGE_INFO_COLONY_VISITOR_DIED` (`TranslationConstants.java:767`).
pub const DEATH_KEY: &str = "com.minecolonies.coremod.gui.tavern.visitordeath";
/// `.withPriority(MessagePriority.DANGER)` (`:581`).
pub const DEATH_PRIORITY: &str = "DANGER";
/// `.forManagers()` (`:583`): the colony's managers, not every player.
pub const DEATH_TO_MANAGERS: bool = true;

/// The two integers the entity carries into a level and saves
/// (`VisitorCitizen.java:536-560`).
///
/// `visitor` is an `Option` because Java writes `citizen` only when the record is
/// attached (`:541-544`) and reads it only when the colony key was there (`:552-558`):
/// an entity that lost its record still knows its colony.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two ints Java saves, one of them optional
pub struct Ids {
    pub colony: i32,
    pub visitor: Option<i32>,
}

/// `addAdditionalSaveData` (`:536-545`): the colony, then the visitor id when there is
/// one.
pub fn ids_to_compound(ids: Ids) -> Compound {
    let mut data = Compound::from([(KEY_COLONY.into(), common::int(ids.colony))]);
    if let Some(visitor) = ids.visitor {
        data.insert(KEY_VISITOR.into(), common::int(visitor));
    }
    data
}

/// `readAdditionalSaveData` (`:547-560`), in Java's order: the colony first, the
/// visitor **only if the colony key was there**.
///
/// `Ok(None)` is Java's "the tag had no colony": nothing is read at all and the entity
/// keeps the ids it already had, which a reader that returned a zeroed pair would
/// lose. A wrong NBT kind is [`Refusal::Field`] instead of Java's `getInt` zero, the
/// same stance `entity::data` takes and for the same reason: a zero here means "not a
/// visitor" and discards the entity in silence.
pub fn ids_from_compound(data: &Compound) -> Result<Option<Ids>, Refusal> {
    if data.get(&KEY_COLONY.into()).is_none() {
        return Ok(None);
    }
    let colony = common::int_of(data, KEY_COLONY).map_err(|_| Refusal::Field { key: KEY_COLONY })?;
    let visitor = match data.get(&KEY_VISITOR.into()) {
        None => None,
        Some(_) => Some(
            common::int_of(data, KEY_VISITOR).map_err(|_| Refusal::Field { key: KEY_VISITOR })?,
        ),
    };
    Ok(Some(Ids { colony, visitor }))
}

/// What `registerWithColony` did (`VisitorColonyHandler.java:26-54`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three ends of the method, the discard reason is `Why`
pub enum Admission {
    /// Registered with the colony's visitor manager, first time (`:51-53`).
    Registered,
    /// Already registered: the method returns without touching anything
    /// (`:28-31`), which is what makes it safe to call from `aiStep` every tick
    /// (`VisitorCitizen.java:527`).
    AlreadyRegistered,
    /// The entity may not represent anybody; the caller removes it (`:38`, `:47`).
    Discarded(Why),
}

/// `VisitorColonyHandler.registerWithColony` (`:26-54`), in Java's order.
///
/// The reason it is a function of two booleans and not of the world: `registered` is
/// the handler's own field and `colony_found` is `IColonyManager.getColonyByWorld`
/// (`:42`). There is **no third answer** — the citizen handler's "wait until the
/// colony loads its world" (`CitizenColonyHandler.java:113-117`) is not overridden
/// here, so the visitor registers into a half-loaded colony, exactly like Java.
pub fn admit(ids: Ids, registered: bool, colony_found: bool) -> Admission {
    if registered {
        return Admission::AlreadyRegistered;
    }
    if ids.colony == 0 || ids.visitor.unwrap_or(0) == 0 {
        return Admission::Discarded(Why::ZeroId);
    }
    if !colony_found {
        return Admission::Discarded(Why::ColonyUnknown);
    }
    Admission::Registered
}

/// `VisitorColonyHandler.onCitizenRemoved` (`:56-64`): **where the visitor stood is
/// written into its record**, so the next spawn can start there
/// ([`respawn_positions`], `:134-138`).
///
/// **Two statements in Java, one here.** `:61` unregisters the entity from the
/// colony's visitor map — that is `manager_07::visitors::Visitors::unregister`, which
/// owns the roster and is the caller's to run. This function is `:62`, the position,
/// and it refuses by name rather than skipping like Java's `if`.
///
/// Java's guard is `getCitizenData() != null && registered && colony != null`. The
/// first is structural here — a [`Visitor`] *is* the record — so two remain, and both
/// are named refusals instead of a silent `return`.
pub fn release(
    visitor: &mut Visitor,
    registered: bool,
    in_colony: bool,
    at: [i32; 3],
) -> Result<[i32; 3], Refusal> {
    if !registered {
        return Err(Refusal::NeverRegistered { visitor: visitor.id() });
    }
    if !in_colony {
        return Err(Refusal::Colony(DeathRefusal::NoColony { citizen: visitor.id() }));
    }
    visitor.citizen_mut().last_position = at;
    Ok(at)
}

/// The line a visitor's death sends (`:578-583`): the key, the name of the dead, the
/// damage cause's message id and the place it died.
///
/// Java passes the four to `MessageUtils.format` and adds a priority and an audience;
/// the port has no message type that carries either (`manager_04` builds completion
/// lines and no other), so they travel as the two constants beside this struct rather
/// than being dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four arguments Java passes, plus the two it sets after
pub struct Notice {
    pub key: &'static str,
    /// The visitor's own name (`getCitizenData().getName()`).
    pub name: String,
    /// `cause.getMsgId()`: `"death.attack.mob"` and friends.
    pub cause: String,
    /// `BlockPosUtil.getString(blockPosition())`.
    pub at: [i32; 3],
    pub priority: &'static str,
    pub managers_only: bool,
}

/// What one visitor death writes, once the entity has already died.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two statements after `removeCivilian`
pub struct Vacated {
    /// The tavern's next-visit delay, when the visitor died in a tavern
    /// (`:572-576`). `None` is the branch Java takes for every other home.
    pub tavern_penalty: Option<i32>,
    /// The line sent to the colony's managers (`:578-583`).
    pub notice: Notice,
}

/// `VisitorCitizen.die` (`:562-586`), from the facts its caller has.
///
/// **Java's first statement is not here.** `:571` is
/// `colony.getVisitorManager().removeCivilian(getCitizenData())` — the record leaves
/// the roster and the entity is discarded — which is
/// `manager_07::visitors::Visitors::remove`, the roster's own module. [`died`] is the
/// two statements that follow it. A caller that forgets the removal leaves a record
/// whose entity is gone, and the colony's tick respawns a ghost
/// (`manager_07::visitors::tick_plan`).
///
/// `server` is `!level.isClientSide()`; `home_is_tavern` is
/// `home.hasModule(BuildingModules.TAVERN_VISITOR)` — the test `hurt` uses (`:168`),
/// not the `instanceof` that can never be true (this file's note); `roll` is
/// `level.getRandom().nextInt(5000)`, which a wasm mod cannot draw itself; `cause` is
/// the damage source's message id and `at` where the body fell.
///
/// `Ok(None)` on the client: Java's whole block is server-only, so a client death is
/// nothing at all. Everything else is refused, never silently skipped.
pub fn died(
    visitor: &Visitor,
    home_is_tavern: bool,
    roll: i32,
    cause: &str,
    at: [i32; 3],
    server: bool,
    in_colony: bool,
) -> Result<Option<Vacated>, Refusal> {
    if !server {
        return Ok(None);
    }
    if !in_colony {
        return Err(Refusal::Colony(DeathRefusal::NoColony { citizen: visitor.id() }));
    }
    Ok(Some(Vacated {
        tavern_penalty: home_is_tavern.then(|| no_visit_delay(roll)),
        notice: Notice {
            key: DEATH_KEY,
            name: visitor.name().to_owned(),
            cause: cause.to_owned(),
            at,
            priority: DEATH_PRIORITY,
            managers_only: DEATH_TO_MANAGERS,
        },
    }))
}

/// `nextInt(5000) + 30000` (`:575`). A roll outside `0..4999` is folded back: `nextInt`
/// cannot produce one, and a caller that hands in `-1` should get a delay, not a
/// number below the floor.
pub fn no_visit_delay(roll: i32) -> i32 {
    NO_VISIT_BASE + roll.rem_euclid(NO_VISIT_SPREAD)
}

/// Where a visitor may reappear, in Java's order: the last place it stood, then its
/// tavern (`VisitorData.updateEntityIfNecessary`, `:133-143`).
///
/// **The override is the rule, and a visitor really uses it.** `VisitorData`
/// overrides the parent's `CitizenData.updateEntityIfNecessary`, and the colony's tick
/// calls `data.updateEntityIfNecessary()` on the visitor map
/// (`VisitorManager.java:327-336`), so the visitor's version is the one that runs — no
/// travelling gate, no work building (a visitor has no job), and this position list.
/// The gate before it — entity alive in a loaded chunk, or detach and respawn — is
/// `manager_07::visitors::tick_plan`, which the override states the same way.
///
/// **Two details of `:134` that a naive port gets wrong.**
///
/// 1. `getLastPosition() != BlockPos.ZERO` compares **references**, and `!=` on
///    `BlockPos` is identity: `lastPosition` is initialised with
///    `new BlockPos(0, 0, 0)` (`CitizenData.java:206`), a different instance from the
///    `BlockPos.ZERO` constant, so this half of the condition can never be false. It
///    is dead, and dropping it changes nothing.
/// 2. The half that decides tests **`x` and `z` only** (`getX() != 0 && getZ() != 0`,
///    `:134`): a visitor last seen at `y = 0` is still respawned in that column, and
///    one recorded at `x = 0` is not respawned there whatever its `y`.
///
/// **An empty answer is not a failure.** Java hands the (possibly empty) list to
/// `spawnOrCreateCivilian(..., true)` (`:145`), and *that* method appends the town
/// hall (`VisitorManager.java:245-248`) — `manager_07::visitors::spawn`. So a visitor
/// whose tavern is gone (`CitizenData.onRemoveBuilding`, `:874-880`, clears the home)
/// falls back to the tower, and one with neither position falls back to it too.
pub fn respawn_positions(last: [i32; 3], home: Option<[i32; 3]>) -> Vec<[i32; 3]> {
    let mut positions = Vec::with_capacity(2);
    if last[0] != 0 && last[2] != 0 {
        positions.push(last);
    }
    if let Some(home) = home {
        positions.push(home);
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::Tag;

    const HALL: [i32; 3] = [100, 70, 100];

    fn ids() -> Ids {
        Ids { colony: 4, visitor: Some(-2) }
    }

    #[test]
    fn the_two_ints_are_saved_under_java_s_keys_and_the_visitor_only_with_a_record() {
        let saved = ids_to_compound(ids());
        assert_eq!(saved.get(&KEY_COLONY.into()), Some(&Tag::Int(4)), ":540");
        assert_eq!(saved.get(&KEY_VISITOR.into()), Some(&Tag::Int(-2)), ":543");
        let alone = ids_to_compound(Ids { colony: 4, visitor: None });
        assert_eq!(alone.len(), 1, ":541 writes nothing for an entity with no record");
        assert_eq!(ids_from_compound(&alone), Ok(Some(Ids { colony: 4, visitor: None })));
    }

    #[test]
    fn nothing_is_read_without_the_colony_key_and_the_entity_keeps_its_own_ids() {
        assert_eq!(ids_from_compound(&Compound::new()), Ok(None), ":552");
        assert_eq!(ids_from_compound(&ids_to_compound(ids())), Ok(Some(ids())));
    }

    #[test]
    fn a_wrong_kind_on_either_id_is_named_rather_than_read_as_zero() {
        let mut saved = ids_to_compound(ids());
        saved.insert(KEY_COLONY.into(), Tag::String("4".into()));
        assert_eq!(
            ids_from_compound(&saved),
            Err(Refusal::Field { key: KEY_COLONY })
        );
        let mut saved = ids_to_compound(ids());
        saved.insert(KEY_VISITOR.into(), Tag::String("-2".into()));
        assert_eq!(
            ids_from_compound(&saved),
            Err(Refusal::Field { key: KEY_VISITOR })
        );
    }

    #[test]
    fn already_registered_wins_over_every_id() {
        assert_eq!(
            admit(Ids { colony: 0, visitor: Some(0) }, true, false),
            Admission::AlreadyRegistered,
            ":28-31 returns before reading anything"
        );
    }

    #[test]
    fn a_zero_colony_or_a_zero_visitor_is_discarded_before_the_lookup() {
        assert_eq!(
            admit(Ids { colony: 0, visitor: Some(-2) }, false, true),
            Admission::Discarded(Why::ZeroId),
            ":36"
        );
        assert_eq!(
            admit(Ids { colony: 4, visitor: Some(0) }, false, true),
            Admission::Discarded(Why::ZeroId)
        );
        assert_eq!(
            admit(Ids { colony: 4, visitor: None }, false, true),
            Admission::Discarded(Why::ZeroId),
            "getCivilianID() answers 0 when no id was ever set (:36)"
        );
    }

    #[test]
    fn an_unknown_colony_is_discarded_and_a_found_one_registers_without_waiting() {
        assert_eq!(
            admit(ids(), false, false),
            Admission::Discarded(Why::ColonyUnknown),
            ":44-49"
        );
        assert_eq!(admit(ids(), false, true), Admission::Registered, ":51-53");
        // A positive id is not refused here: the manager's own `register` discards it
        // as an unknown visitor, which is where that rule lives.
        assert_eq!(
            admit(Ids { colony: 4, visitor: Some(7) }, false, true),
            Admission::Registered
        );
    }

    #[test]
    fn a_removal_unhooks_the_visitor_and_writes_where_it_stood() {
        let mut visitor = Visitor::new(-2, "Bram");
        assert_eq!(release(&mut visitor, true, true, HALL), Ok(HALL));
        assert_eq!(visitor.citizen().last_position, HALL, ":62");
    }

    #[test]
    fn a_removal_before_registration_or_without_a_colony_is_named() {
        let mut visitor = Visitor::new(-2, "Bram");
        assert_eq!(
            release(&mut visitor, false, true, HALL),
            Err(Refusal::NeverRegistered { visitor: -2 }),
            "VisitorColonyHandler.java:59 guards on `registered`"
        );
        assert_eq!(
            release(&mut visitor, true, false, HALL),
            Err(Refusal::Colony(DeathRefusal::NoColony { citizen: -2 })),
            "and on `colony != null`"
        );
        assert_eq!(visitor.citizen().last_position, [0, 0, 0], "a refusal writes nothing");
    }

    #[test]
    fn a_client_death_writes_nothing_at_all() {
        let visitor = Visitor::new(-2, "Bram");
        assert_eq!(
            died(&visitor, true, 10, "death.attack.mob", HALL, false, true),
            Ok(None),
            "VisitorCitizen.java:566"
        );
    }

    #[test]
    fn a_death_in_a_tavern_removes_the_record_arms_the_delay_and_tells_the_managers() {
        let visitor = Visitor::new(-2, "Bram");
        let vacated = died(&visitor, true, 4999, "death.attack.mob", HALL, true, true)
            .expect("a colony death")
            .expect("a server death");
        assert_eq!(
            vacated,
            Vacated {
                tavern_penalty: Some(34_999),
                notice: Notice {
                    key: DEATH_KEY,
                    name: "Bram".to_owned(),
                    cause: "death.attack.mob".to_owned(),
                    at: HALL,
                    priority: DEATH_PRIORITY,
                    managers_only: DEATH_TO_MANAGERS,
                },
            },
            "nothing else is written: no happiness modifier, no grave, no mourning"
        );
    }

    #[test]
    fn a_death_anywhere_else_sets_no_delay_but_still_speaks() {
        let visitor = Visitor::new(-2, "Bram");
        let vacated = died(&visitor, false, 0, "death.attack.starve", HALL, true, true)
            .expect("a colony death")
            .expect("a server death");
        assert_eq!(
            vacated.tavern_penalty, None,
            "the branch Java cannot reach, taken when the home is not a tavern"
        );
        assert_eq!(vacated.notice.key, DEATH_KEY, "the line goes out either way");
    }

    #[test]
    fn a_death_with_no_colony_keeps_the_record_and_is_named() {
        let visitor = Visitor::new(-2, "Bram");
        assert_eq!(
            died(&visitor, true, 0, "death.attack.mob", HALL, true, false),
            Err(Refusal::Colony(DeathRefusal::NoColony { citizen: -2 })),
            "VisitorCitizen.java:569 writes nothing, and the colony respawns a ghost"
        );
    }

    #[test]
    fn the_tavern_delay_is_thirty_to_thirty_five_thousand_ticks() {
        assert_eq!(no_visit_delay(0), 30_000, ":575, nextInt may answer 0");
        assert_eq!(no_visit_delay(4_999), 34_999);
        assert_eq!(no_visit_delay(-1), 34_999, "a roll outside the bound folds back");
        assert_eq!(no_visit_delay(NO_VISIT_SPREAD), 30_000);
    }

    #[test]
    fn a_visitor_respawns_where_it_stood_then_at_its_tavern() {
        let tavern = [200, 70, 200];
        assert_eq!(
            respawn_positions([12, 64, -4], Some(tavern)),
            vec![[12, 64, -4], tavern],
            "VisitorData.java:133-143, last position first, then the home"
        );
        // `y` is never compared: a column at y=0 still counts (`:134`).
        assert_eq!(
            respawn_positions([12, 0, -4], None),
            vec![[12, 0, -4]],
            ":134 tests getX() and getZ() only"
        );
        // An x or a z at zero drops the position even with a y set.
        assert_eq!(respawn_positions([0, 64, -4], Some(tavern)), vec![tavern]);
        assert_eq!(respawn_positions([12, 64, 0], Some(tavern)), vec![tavern]);
        // Never stood anywhere, no tavern: nothing to try, and the town hall is the
        // caller's fallback (`manager_07::visitors::spawn`).
        assert_eq!(respawn_positions([0, 0, 0], None), Vec::<[i32; 3]>::new());
    }
}
